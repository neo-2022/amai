# H2 Cross-Contract Review — POSSIBLY_ESCAPED Ordering and Same-Attempt Recovery

**Artifact:** AMAI-H2-R6-H2-89-POSSIBLY-ESCAPED-CROSS-CONTRACT-REVIEW  
**TaskCtl:** AMAI-20261126-0b97ca4d  
**Role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Created:** 2026-11-26  
**Status:** IMMUTABLE DESIGN-ONLY CROSS-CONTRACT REVIEW — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN  
**R17.1 disposition:** MODIFY / WITHHOLD remains unchanged  
**Gate 3:** NOT PASSED  
**Stage B:** NO-GO / NOT STARTED  
**Implementation / test / proof / model-check / benchmark / build / runtime / deployment authority:** NOT GRANTED  
**Stage C:** EXCLUDED

---

## 0. Executive disposition

This review examines one narrow discrepancy between the exact R6 draft and the exact H2/89 overlay:

- R6 §6.2 makes one DispatchAuthorizationCommit both consume the prepared one-use permits and establish the one-way POSSIBLY_ESCAPED fence. The physical send follows the commit receipt.
- H2/89 §§4.1–4.4 separate the common-log DispatchAuthorizationCommit, exact one-use consumption acknowledgements from every required issuer, a later POSSIBLY_ESCAPED fence, and then the physical send.

The disagreement is substantive, not merely naming. It changes (a) what the commit receipt alone proves, (b) whether every issuer's consumption is independently evidenced before physical send, (c) the exact event at which the state becomes POSSIBLY_ESCAPED, and (d) the recovery classification after a crash between commit and send.

The two sequences must not be silently merged. Neither ordering is adopted by this review. A data/SRE-safe interim rule is to fail closed: do not send until the exact ticket, complete owner set, all required prepared receipts, one durable currentness-checked commit, every required exact consumption acknowledgement (or an owner-proven equivalent produced by one shared atomic authority), and the exact one-way egress fence are established for the same attempt. After the fence, never retry or replace the attempt while its outcome is ambiguous. Settle only from exact terminal effect/no-escape evidence and the corresponding resource owners' own receipts.

H2 recommends that H0 integrate an explicit choice into a new immutable successor after H1 security review, H3 formal review and owner evidence. H2 does not decide security authority, formal linearizability or product adoption.

## 1. Scope, custody and method

### 1.1 Sole inputs and exact pins

Only the following two source artifacts were read:

| Source | Physical lines | Bytes | SHA-256 | Type / mode | Inode / device / nlink |
|---|---:|---:|---|---|---|
| architecture-renewal/87_GRAPH_CORE_MEMORY_WMA_FORMAL_SUCCESSOR_R6_DRAFT_20261125.md | 709 | 63,986 | 5c4708b43f39dbc8d8377de53f1ab0b0b1b6c8a301bebab143d0abfb93eece40 | regular / 0600 | 111019254 / 66306 / 1 |
| architecture-renewal/h2/89_R7_OWNER_SET_AND_CURRENTNESS_LOG_RESOURCE_CLOSURE_H2_20261126.md | 664 | 67,219 | 0a3bec24c9c9b851a2ad5370052b0dd812d20d1dbab04fe84a582acdee7398ba | regular / 0600 | 111056997 / 66306 / 1 |

Both files were checked against the exact TaskCtl pins before reading. Each was read in sequential, non-overlapping line ranges through empty EOF: R6 empty EOF at offset 710; H2/89 empty EOF at offset 665. Post-read SHA-256, line count, byte count, file type, mode, inode, device and link count exactly matched pre-read values.

The sole output is this file. It was confirmed absent before the write. No other output path is part of this task.

### 1.2 Explicit exclusions

No other source, peer report, H1/H3 artifact, R4 annex, quarantined candidate, incident artifact, Crosswalk R2 D2 lines 201–386 or derivative was read. No Chat2Agent source/runtime, product code, schema, SQL, DDL, database, fixture, proof runner, model checker, test, build, benchmark, VM, host, network, restore, deployment, service or indexing surface was used.

All schedules, tables and proposed checks below are DESIGN ONLY / NOT RUN. No owner, issuer, backend, service, physical boundary, unit, capacity, queue limit, retention period, clock threshold, retry count, SLO or numeric budget is selected or inferred.

## 2. Exact clause-by-clause comparison

### 2.1 Controlling source clauses

| Concern | R6 exact clause | H2/89 exact clause | H2 observation |
|---|---|---|---|
| Typed records and effect state | §6.1, lines 334–344 | §4.2, lines 249–263 | Both bind records to one immutable OperationBindingV1 digest and exact operation/attempt. H2/89 adds distinct typed records for per-issuer prepare, aggregate PREPARED_ALL, consumption ACK and escape-fence receipt. |
| Main sequence | §6.2, lines 346–353 | §§4.1 and 4.3, lines 219–247 and 265–278 | R6 combines commit, one-use consumption and escape fence. H2/89 stages commit, consumption acknowledgements and escape fence separately. |
| Shared serialization/currentness authority | §6.3, lines 355–371 | §§4.2–4.3 and §5, beginning line 314 | Both require a common durable order for currentness/revocation/deletion/quarantine and dispatch. H2/89 names AuthorityCurrentnessFenceLogV1 as a common critical-path resource and makes its owner, admission, capacity, retention and recovery obligations explicit. |
| Crash recovery | §6.4, lines 373–386 | §4.4, lines 279–298 | R6 has a single post-commit/pre-send cut. H2/89 splits that interval into commit-decision uncertainty, missing issuer consumption ACKs, all ACKs but no fence, and post-fence uncertainty. |
| Optional source-authority mutation | Implicit currentness/revocation ordering in §6.3 | §§4.1 and 4.5, lines 219–247 and 300–304 | H2/89 explicitly separates the optional mutation hold/apply/ack/release branch from the mandatory egress-attempt branch. The optional branch is not a substitute for any mandatory egress event. |
| Terminal evidence and cleanup | §§6.2 and 6.4, lines 353 and 382–386 | §§4.2–4.4, lines 260–261 and 273–298 | Both reject timeout/process exit/broker ACK absence as terminal no-send proof. Exact effect receipt and exact physical-egress no-escape receipt remain distinct from resource cleanup. |

### 2.2 R6 wording and sequence

R6 §6.1 identifies EgressIntentV1, PreparedPermitReceiptV1, EgressTicketV1, DispatchAuthorizationCommitV1 and EffectTerminalReceiptV1. The DispatchAuthorizationCommit record includes a monotonic fence sequence and possible-escape state (line 341). EffectState includes POSSIBLY_ESCAPED and COMMIT_UNKNOWN but no separate post-commit consumption-acknowledgement state (lines 344).

R6 §6.2 sets out six ordered steps (lines 348–353):

1. Persist the exact intent and idempotency identity.
2. Reserve disclosure/provider-capacity permits and obtain reservation receipts; reservation is expressly not consumption and not send permission.
3. Persist the ticket with every reservation receipt before permit consumption.
4. At the actual egress boundary, execute one DispatchAuthorizationCommit; on success it both consumes prepared permits and establishes the one-way possible-escape fence.
5. Invoke the physical send once, only after the commit receipt.
6. Settle only from exact terminal effect or no-escape evidence; ambiguity retains charges.

R6 §6.3 makes the serialization requirements stricter for separate authorities (lines 357–371): per-issuer PREPARED receipts, PREPARED_ALL only after every required preparation and complete owner set, revocation/deletion in the same monotonic log, and exactly one COMMIT or ABORT. It says COMMIT consumes the prepared one-use reservations and creates the irreversible POSSIBLY_ESCAPED fence. A missing issuer response or ambiguous commit gives RECONCILING/COMMIT_UNKNOWN and no send. If every participating issuer cannot consult and honor the shared log order, dispatch is rejected.

Thus, R6 does describe a multi-issuer prepare phase. The discrepancy is not the absence of preparation receipts. It is the absence of a separately represented post-COMMIT set of exact per-issuer consumption acknowledgements before the escape fence/send boundary.

### 2.3 H2/89 wording and sequence

H2/89 §4.1 distinguishes:
- an optional authority-change branch, needed only when a relevant source-authority mutation exists; and
- a mandatory egress-attempt branch for every external dispatch attempt (lines 221–247).

The mandatory event sequence is:

EGRESS_INTENT_PERSIST  
→ PER_ISSUER_PERMIT_PREPARE  
→ INDIVIDUAL_PREPARED_RECEIPTS  
→ EGRESS_TICKET_PERSIST  
→ PREPARED_ALL  
→ DispatchAuthorizationCommit  
→ EXACT_ONE_USE_CONSUMPTION_ACKNOWLEDGEMENTS  
→ POSSIBLY_ESCAPED_FENCE  
→ PHYSICAL_SEND  
→ EXACT_TERMINAL_EFFECT_RECEIPT.

H2/89 §4.2 assigns distinct identities to PreparedPermitReceiptV1, PreparedAllReceiptV1, DispatchAuthorizationCommitV1, PermitConsumptionAckV1, PossibleEscapeFenceReceiptV1 and EffectTerminalReceiptV1 (lines 251–263). In particular, a PermitConsumptionAckV1 binds the exact issuer/incarnation, permit/reservation, ticket/binding, commit authority/incarnation/sequence, consumed state and owner sequence. A generic broker or transport ACK is explicitly not this evidence.

H2/89 §4.3 requires each issuer either to treat the durable COMMIT sequence as its authoritative one-use consumption transition and return an idempotent exact ACK, or to write an exact consumption receipt keyed to that sequence. The dispatcher waits for every required ACK before physical send. It then appends/confirms the separate possible-escape fence immediately before the one permitted physical invocation (lines 271–277).

The H2/89 distinction is therefore:
- COMMIT is the durable authorization/one-use decision;
- issuer ACKs prove that each required issuer has honored that exact decision;
- POSSIBLY_ESCAPED is the later one-way egress boundary;
- physical send is the external action after that boundary.

The ACK is evidence of the committed one-use transition, not permission to create a second consumption event or to reuse the permit. If an issuer cannot honor or prove the exact commit, the attempt remains in reconciliation and must not send.

### 2.4 Exact unresolved divergence

The unresolved interval is:

**durable DispatchAuthorizationCommit → all exact issuer consumption acknowledgements → POSSIBLY_ESCAPED fence → physical send.**

R6 places the consumption decision and POSSIBLY_ESCAPED transition together in the commit. H2/89 places an explicit all-issuer acknowledgement barrier and a distinct later fence after commit.

This produces two observable differences:

1. **Proof obligation:** under R6, the commit receipt and shared serialization contract are the proof point for consumption plus escape fencing. Under H2/89, the system must additionally produce/reconstruct one exact consumption ACK for every required issuer before the escape fence/send.
2. **Crash-state boundary:** R6 §6.4 classifies a crash after DispatchAuthorizationCommit but before send as durable state POSSIBLY_ESCAPED, then COMMIT_UNKNOWN unless a no-escape receipt proves no invocation (line 382). H2/89 §4.4 classifies commit uncertainty and the post-COMMIT/pre-ACK interval as COMMIT_UNKNOWN / consumption reconciliation; it separately classifies all-ACK/pre-fence as COMMIT_UNKNOWN until the boundary is reconstructed; only after the fence does it use POSSIBLY_ESCAPED / COMMIT_UNKNOWN (lines 289–293).

The R6 state vocabulary already includes COMMIT_UNKNOWN, so the gap is not a missing label. It is the earlier durable placement of POSSIBLY_ESCAPED and the lack of a separately defined ACK-completion predicate between commit and physical send.

## 3. State semantics and identities that must not be substituted

| Object / state | What it proves | What it does not prove or replace |
|---|---|---|
| Durable intent | The exact requested effect, payload digest, recipient/route, security context, operation/attempt and idempotency identity have been durably named. | Does not reserve, consume, authorize or send anything. |
| Permit prepare request | A particular issuer was asked to reserve/hold a particular one-use permit for this exact attempt. | Is not an issuer receipt, consumption, final authorization or send permission. |
| PreparedPermitReceipt | One named issuer has held a named permit/reservation for the exact ticket/binding/scope and owner sequence. | Does not prove all required issuers prepared; does not prove consumption; does not authorize send. |
| PREPARED_ALL | The common log records that the complete owner set and every exact individual preparation receipt were validated for the ticket. | Does not itself consume one-use permits, pass final currentness, establish POSSIBLY_ESCAPED or authorize physical send. |
| Persisted ticket | A durable, immutable dispatch object links intent, payload digest, recipient/route, attempt, security context and the exact full reservation-receipt set. | Is not a permit, commit, possible-escape fence, provider invocation or effect receipt. |
| DispatchAuthorizationCommit | One exact ticket receives a one-time currentness-checked COMMIT or ABORT at the common authority/order point. Under the agreed contract it is the irrevocable one-use consumption decision. | Does not prove that asynchronous/separate issuers have acknowledged that decision unless the common transaction/log itself is authoritative for each issuer and supplies equivalent exact evidence. Under the staged model it is not yet permission to invoke physical send. |
| Per-issuer consumption ACK | One exact issuer has honored the exact commit authority/incarnation/sequence for the named permit/reservation and attempt. | Is not a generic broker/transport ACK, not a second permit, not a second COMMIT and not the possible-escape fence. A partial set is not a complete set. |
| POSSIBLY_ESCAPED fence | The original ticket crossed the one-way boundary at which an external effect may have escaped; subsequent recovery must treat the attempt as potentially sent. | Does not prove that physical send definitely occurred; does not authorize another send; cannot be reset by timeout, cancellation, revocation or resource release. |
| Physical SEND / egress invocation | The actual external invocation was attempted once for the exact ticket, recipient and route. | Is not proven by a fence, a broker ACK, a process exit, an intent, a commit or an operator statement. |
| Terminal effect receipt | The exact external effect outcome is evidenced for the original ticket/attempt/recipient/route by the actual authority. | Does not, by itself, release every DB/session/pin/queue/payload/log or other resource charge. |
| Cleanup / resource settlement | The exact owner has issued the terminal release/retain/consume receipt for its own resource allocation or charge. | Cannot declare an external effect unsent, clear another owner's charge, or substitute for the terminal effect receipt. |

Identity separation is mandatory:

- **Operation ID** identifies the semantic operation being performed. It may group attempts but does not identify a particular physical invocation.
- **Attempt ID** identifies one immutable execution attempt and is the recovery/reconciliation unit after its intent is persisted. Post-COMMIT or post-fence ambiguity must be reconciled against this same attempt; do not make a new attempt to escape uncertainty.
- **Intent ID** identifies the durable request object and its immutable payload/security/recipient context. It is not the attempt's permit or ticket.
- **Permit ID / reservation ID** identify one issuer-owned one-use resource/authorization reservation. Each issuer has its own identity, state and receipt.
- **Ticket ID** identifies the durable egress object that binds the intent to the complete reservation set, payload, recipient/route and attempt. It is not a fresh attempt and must not be regenerated to bypass a conflict or ambiguous result.
- **Commit sequence** identifies the one-time authorization/consumption decision in the common ordered authority.
- **Escape-fence sequence** identifies the separate one-way egress boundary if the staged H2/89 model is selected. It must refer to the exact commit and ticket.
- **Terminal receipt ID/sequence** identifies the external outcome for that original ticket/attempt. It is not a resource release receipt.

All records must preserve exact OperationBindingV1 digest, operation ID and attempt ID, plus the narrower ticket/permit/issuer identities. Same idempotency key and same immutable digest is replay of the same fact; same key with changed digest is CONFLICT. Neither operation ID nor ticket ID may be substituted for an attempt ID, and no receipt may be reused across attempts, recipients, routes, bindings, issuers or authority incarnations.

## 4. Same-attempt crash cuts and recovery obligations

The table below gives the H2 data/SRE interpretation. "Known" means durably reconstructible from the exact records named; missing evidence remains UNKNOWN, not a presumed negative.

| Crash cut | Known / unknown / irreversible | Same-attempt recovery and evidence required | Retry / resource / retention rule |
|---|---|---|---|
| Before intent persistence | No durable intent, ticket or permit reservation is known. There is no persisted attempt/effect obligation to reconcile. | A new operation may be created only after confirming the prior attempt identity was never durably allocated/persisted. | No permit charge exists from this attempt. Do not manufacture evidence for an unpersisted intent. |
| After intent, before any permit prepare | Intent, binding, payload and attempt identity are known; no permit has been prepared or consumed. | Resume the exact intent/attempt or cancel before COMMIT with a durable owner/state record. | No send. No consumed permit. Preserve the intent/attempt identity; do not create a replacement merely because the caller timed out. |
| During issuer preparation; some receipts missing/delayed | Known: exact requests and any returned receipts. Unknown: whether an issuer with no response completed a prepare or still holds a reservation. | Query/complete/compensate only exact outstanding reservation IDs against the same issuer/incarnation and attempt. Require an authenticated owner receipt for any release. | Keep every returned or potentially held reservation charged/pinned. Missing issuer is not N/A, no-grant or zero. No ticket omitting an issuer; no send. |
| All individual prepares exist, ticket not persisted | Prepared permit/reservation IDs and issuer set are known; no durable ticket yet. | Reconstruct/persist one ticket from the same intent and exact receipt vector, or cancel with exact owner release receipts before consumption/commit. | Do not consume a permit or send before the ticket is durable. Retain the prepared reservations until exact commit/release outcome. |
| Ticket persisted, PREPARED_ALL not appended | Ticket and its exact reservation vector are durable; aggregate owner-set verification/log event is missing or unknown. | Revalidate the exact OwnerSetWitness, each issuer receipt and currentness; append PREPARED_ALL once for the same ticket. | PREPARED_ALL cannot be inferred from receipt count or coordinator memory. No send and no omission/substitution of issuers. |
| PREPARED_ALL durable, before COMMIT | Complete preparation and owner-set aggregate are known; final currentness/authorization decision is not yet committed. | Recheck current head, policy, deletion, revocation and holds; append exactly one COMMIT or ABORT for the same ticket. | PREPARED_ALL is readiness only. A stale/unknown head means no COMMIT and no send. Retain reservations until exact owner disposition. |
| During/after COMMIT request; durable decision not independently confirmed | The request may have reached the common log; decision/sequence may be unknown. | Read/reconstruct the same log authority/incarnation, exact ticket/binding and decision identity. Retry only an idempotent lookup/replay with the same identity. | COMMIT_UNKNOWN; no new ticket/attempt/route/recipient. Keep permits and related charges held. |
| Durable COMMIT, one or more exact issuer consumption ACKs missing | The COMMIT is irrevocable; its sequence is the one-use decision. Which issuers have incorporated it may be unknown. | Obtain each missing PermitConsumptionAck keyed to the exact commit authority/incarnation/sequence, ticket, permit/reservation and binding. A shared atomic authority can substitute only if owner evidence proves the COMMIT itself is authoritative for every issuer and gives equivalent exact per-issuer evidence. | No physical send until the full required ACK set or proven equivalent exists. No permit can be reused or re-prepared under a new ticket. Retain reservations/charges and log evidence. |
| All consumption ACKs durable, POSSIBLY_ESCAPED fence not established | Commit and each issuer's consumption are known; whether the actual egress boundary can still prove that invocation has not begun may be unknown after a crash. | Reconstruct the exact boundary state for the same ticket. Append/confirm the fence only if the physical invocation is still prevented and the owner protocol proves that fact; otherwise classify conservatively as COMMIT_UNKNOWN / POSSIBLY_ESCAPED. | No replacement attempt. Keep the one-use decision and charges. Never infer no-send from a crash or missing process. |
| Fence appended, physical invocation not yet observably completed | The one-way fence is durable; the effect may have escaped even if the process crashed before a local send record. Actual invocation status may be unknown. | Query/reconstruct only the original ticket at the actual egress/effect authority. Accept no-escape only from an exact physical-boundary receipt proving that invocation did not occur. | POSSIBLY_ESCAPED / COMMIT_UNKNOWN. Do not clear/reset the fence, re-send, retarget or release charges. |
| Physical send invoked; response/callback/terminal receipt lost | Invocation may have caused the external effect; response outcome is unknown. | Reconcile the original ticket with the actual egress/effect authority. A late callback may settle only the original ticket/attempt with exact sequence and digest. | No retry/replacement/new recipient/new route while unresolved. Retain effect obligation, permit evidence, queue/outbox/payload and every dependent resource charge. |
| Terminal effect receipt delayed, duplicate or conflicting | A valid exact receipt may arrive late; a changed-digest receipt for the same immutable identity is conflict. | Validate recipient, route, ticket, attempt, effect digest, authority incarnation and monotonic receipt sequence. Same-key/same-digest is idempotent; same-key/different-digest is CONFLICT. | Conflict remains UNKNOWN/CONFLICT; never choose the convenient receipt. No cross-attempt or cross-resource receipt reuse. |
| Exact terminal effect/no-escape receipt established | The external outcome is known for the exact original ticket/attempt. | Settle only the matching effect obligations. Each permit/resource/log/pin/queue owner must separately return its own terminal consume/release/retain receipt. | Effect terminal does not imply all cleanup is finished. Retain resources whose own drain/settlement receipt remains missing. |
| Restart / PITR / restored older log head / old writer resumes | The restored chain may be internally valid but stale relative to later COMMIT, ACK, fence or effect events. Incarnation/current head and old-writer status may be unknown. | Reconstruct the current head and predecessor chain; enumerate all events and unresolved tickets after the restored cut; reconcile the same attempt; establish a new incarnation only with an owner-authorized fence that prevents the old incarnation from writing/serving. | No protected send/use from an older head. Do not reset sequence or accept stale receipts. Keep log segments, checkpoints, tickets, fences, pins, payloads and charges until their exact dependencies are terminal. |
| Late old-writer callback or receipt after takeover | A late record may refer to a real prior attempt but can be stale, duplicated or conflict with a newer incarnation/sequence. | Validate original ticket/attempt and issuer incarnation/sequence against the current verified chain; attach only to the same unresolved attempt if the owner protocol permits. | Never resurrect a cancelled/replaced operation, clear a newer fence or overwrite a later disposition. Preserve conflict evidence. |

### 4.1 Critical invariants across all cuts

1. **One attempt, one ticket, one possible physical invocation.** The same ticket/attempt is the only reconciliation target after COMMIT; no replacement ticket, recipient, route or attempt is used to escape ambiguity.
2. **Prepare is not consume.** A prepared receipt is a reservation/hold. It is not a consumption acknowledgement, authorization or send permission.
3. **Commit is not the escape fence under the staged model.** COMMIT is irrevocable one-use authorization; individual issuer acknowledgement and then the physical-boundary escape fence remain explicit gates.
4. **Fence is not proof of completed send.** It is a conservative one-way indication that send may have escaped. An exact boundary receipt is required to prove no invocation.
5. **No negative inference from silence.** Timeout, process exit, missing callback, missing broker ACK, empty queue, missing local row or author narrative never means no-send, no-consume, zero charge or rollback.
6. **Resource release is owner-specific.** Release a permit, DB slot, snapshot, reader pin, cache payload, serialized copy, queue item, outbox event, log segment or retained evidence only from that exact owner's terminal receipt.
7. **Currentness is checked at the shared linearization boundary.** A stale/incomparable log head, missing revocation/deletion event, authority reincarnation or old writer fences the path; a cached head or eventual read is not a substitute.
8. **Unknown means retain and reconcile.** It never means not sent, not consumed, not charged, reversible or safe to retry.

## 5. Candidate orderings and counterexamples

### 5.1 Candidate A — collapsed R6 COMMIT + consumption + escape fence

Candidate sequence:

INTENT  
→ all per-issuer PREPARED receipts  
→ durable ticket  
→ PREPARED_ALL  
→ one DispatchAuthorizationCommit that atomically rechecks currentness, commits/consumes the one-use set and establishes POSSIBLY_ESCAPED  
→ one physical send  
→ exact terminal receipt.

**Strength:** fewer externally visible stages and potentially one clean linearization point. It is data-safe only if the owner model proves either (a) every required issuer's permit state is within the same atomic authority transaction, or (b) the common ordered log COMMIT is itself the authoritative, synchronously enforceable consumption transition for every issuer, with exact evidence equivalent to all required issuer acknowledgements before the dispatcher can invoke send.

**Unresolved requirement:** the text must explain how the dispatch boundary knows that every separate issuer has honored the commit. Merely requiring issuers to honor a log sequence is not an independently observed acknowledgement set if the issuers are separate authorities and can be delayed, unavailable or on a stale incarnation. If this condition is not proven, collapsing the ACK interval into COMMIT can make send depend on an unverified assumption about remote one-use state.

### 5.2 Candidate B — staged H2/89 commit, per-issuer ACK set, escape fence

Candidate sequence:

INTENT  
→ each issuer PREPARES and returns its exact reservation receipt  
→ persist ticket with the complete receipt vector  
→ PREPARED_ALL against the complete owner set  
→ one common-log DispatchAuthorizationCommit  
→ each issuer returns an exact idempotent consumption ACK for that commit sequence  
→ after all ACKs, append/confirm the separate POSSIBLY_ESCAPED fence at the actual egress boundary  
→ one physical send  
→ exact terminal receipt.

**Strength:** exposes the distributed issuer acknowledgement interval and gives crash recovery a distinct state before the irreversible possible-escape boundary. The dispatcher has a verifiable set of per-issuer consumption facts before send.

**Cost and boundary:** COMMIT is already irrevocable; missing ACK does not permit permit reuse or an ABORT. It can leave the attempt and charges in durable reconciliation for an extended/unknown period. The fence is still one-way: once it is appended, the system must treat the exact attempt as possibly escaped, including a crash between append and observed physical invocation.

**Required owner proof:** each issuer must make its commit-sequence transition idempotent and monotonic. An ACK is an exact receipt of that transition, not a second consumption. If an issuer cannot honor/reconstruct the exact commit sequence, send is prohibited.

### 5.3 Counterexample matrix

| Failure mode | Unsafe ordering / assumption | Counterexample | Required invariant |
|---|---|---|---|
| Duplicate physical send | Timeout after invocation is treated as permission to create a new ticket/attempt. | Provider may have applied the first ticket while its response was lost; a replacement attempt applies the same effect again. | Reconcile only the original ticket/attempt until exact terminal evidence; never retry the effect on ambiguity. |
| Premature permit consumption | Permit is consumed during prepare or before the durable ticket contains every reservation receipt. | Crash after consumption but before ticket persistence loses the durable object needed to identify exactly which intent, recipient, route and payload consumed the permit. | Persist intent, exact prepare receipts and ticket before COMMIT/consumption. |
| Authorization without all one-use permits | PREPARED_ALL or a coordinator summary is treated as proof that all issuers consumed/acknowledged. | One issuer's receipt is delayed/missing or belongs to a stale incarnation; dispatcher sends while one required permit remains unconsumed or reusable. | Complete owner-set witness and every exact individual prepared receipt; then exact per-issuer consumption ACK set or proven single-authority equivalent. |
| Impossible rollback after escape | POSSIBLY_ESCAPED is cleared by cancellation, revocation, timeout, resource RELEASED or process exit. | The provider already received the request, but the coordinator marks NO_ESCAPE and permits a replacement attempt. | Fence is monotonic. Only an exact actual-egress-boundary no-escape receipt can prove no invocation; resource settlement cannot rewrite effect state. |
| Fence too early | Fence is placed at COMMIT before separate issuer ACK completion, or long before the actual boundary without a safe boundary protocol. | The attempt becomes irreversibly POSSIBLY_ESCAPED while an issuer may still not have honored consumption and no physical send is yet permitted. Recovery can no longer safely cancel based on local state; charges and effect obligation remain pinned although invocation may not have occurred. | Complete consumption proof before fence; fence immediately at the one-way egress boundary and tied to the exact ticket/attempt. |
| Fence too late | Fence is appended only after physical SEND or after the call may have begun. | Crash after the provider invocation but before fence append leaves a possibly applied effect with no fence; recovery may infer no-send and duplicate it. | Fence must be durably enforced before the physical invocation; no path may call send without it. |
| Commit/fence collapsed without issuer equivalence | Commit receipt is assumed to prove remote permit consumption although separate issuers do not transact through that same authority. | Shared log commits, but one issuer has not applied or cannot reconstruct the commit sequence; a stale permit state could be reused or falsely reported consumed. | Either one actual atomic owner transaction or exact issuer ACKs/equivalent owner-backed proofs before send; otherwise no send. |

### 5.4 Conditional H2 recommendation

For a system with separate permit issuers, H2 recommends Candidate B as the more explicit data/SRE-safe design pending H1/H3 and owner review:

- keep DispatchAuthorizationCommit as the sole irrevocable currentness/one-use decision;
- require exact per-issuer idempotent consumption acknowledgements keyed to that commit sequence;
- do not permit physical send while any required acknowledgement is missing or incomparable;
- establish a separate, monotonic POSSIBLY_ESCAPED fence only after the full ACK set, at the actual egress boundary, immediately before the one physical invocation;
- treat a crash after COMMIT but before ACK/fence as COMMIT_UNKNOWN / reconciliation (no send); treat a crash after fence as POSSIBLY_ESCAPED / COMMIT_UNKNOWN (no retry);
- keep the original attempt, ticket, permits, queue/payload copies, effect obligation and relevant log history pinned until their exact owners return terminal evidence.

This is conditional, not a final normative selection. Candidate A may be equivalent only if owners prove one atomic authority transaction or demonstrate that the common COMMIT sequence is immediately authoritative and synchronously enforceable by every participating issuer, with evidence equivalent to the entire ACK set before send. That equivalence cannot be inferred from a signed aggregate record or generic broker ACK.

If neither candidate's required authority/issuer/egress evidence can be supplied, the affected dispatch path remains unavailable/fail-closed. Do not invent a third permissive path.

## 6. Finite owner-unknown evidence required for closure

No values or owners are supplied by either source for the live system. Before a successor can select/close an ordering, the following evidence is required:

| Evidence class | Minimum exact evidence | Owner/status now |
|---|---|---|
| Owner universe | Authoritative owner registry root/snapshot, query/scope, complete non-forked pages/cursors, terminal end-of-universe receipt, classifications and independent reconstruction for every applicable permit/resource owner. | OWNER_UNKNOWN / NOT_CREATED |
| Permit preparation | For every issuer: authority/incarnation, permit and reservation IDs, scope/recipient, binding/ticket/attempt digests, expiry/revocation revision, owner sequence and PREPARED receipt. | OWNER_UNKNOWN / NOT_CREATED |
| Commit authority | One appointed DispatchAuthorizationCommit/AuthorityCurrentnessFenceLog owner, incarnation, unique sequence, previous digest, expected/current head, exact ticket/binding/owner-set digests, COMMIT/ABORT receipt and durability contract. | OWNER_UNKNOWN / NOT_CREATED |
| Consumption acknowledgement | For every required issuer: exact PermitConsumptionAck bound to the same commit authority/incarnation/sequence, permit/reservation, ticket, binding, consumed state and monotonic owner sequence; alternatively, proof that one shared atomic authority is the issuer's authoritative ledger and emits equivalent per-issuer evidence synchronously. | OWNER_UNKNOWN / NOT_CREATED |
| Currentness and mutation ordering | Complete revision vector/current head, revocation/expiry/deletion/quarantine events, optional authority-change hold state, exact ordering and stale/incomparable-head rejection. | OWNER_UNKNOWN / NOT_CREATED |
| Escape fence | Exact fence authority/incarnation/sequence, prior commit reference, ticket/attempt/recipient/route, egress-boundary identity, append receipt, uniqueness/monotonicity and proof the physical boundary enforces the fence. | OWNER_UNKNOWN / NOT_CREATED |
| Physical send | Actual egress invocation identity and a durable record that the send was invoked at most once for the exact ticket/route. | OWNER_UNKNOWN / NOT_CREATED |
| Terminal effect/no-escape | Exact terminal effect receipt or actual-boundary no-escape receipt, ticket/attempt/recipient/route/effect digest, authority/incarnation and monotonic sequence. | OWNER_UNKNOWN / NOT_CREATED |
| Retry/idempotency | Immutable identity domains for operation, attempt, intent, ticket, permit, reservation, commit and effect; same-key/same-digest replay and same-key/different-digest conflict behavior at every issuer and boundary. | OWNER_UNKNOWN / NOT_CREATED |
| Resource/admission | Owner map for permit reservations, dispatcher, queues, payload copies, DB/session/snapshot/pins, log append/head/replication/archive work, units, physical boundaries, admission and backpressure. | OWNER_UNKNOWN / NOT_CREATED |
| Retention and cleanup | Dependency map from each log record/receipt to unresolved attempts, tickets, fences, pins, queues, payload copies and legal/operational obligations; exact owner terminal receipts before release/compaction. | OWNER_UNKNOWN / NOT_CREATED |
| Restart/PITR/old writer | Current head/chain reconstruction, checkpoint and archive proof, sequence/incarnation continuity, fencing proof for old writers and inventory of post-cut commits/ACKs/fences/effects. | OWNER_UNKNOWN / NOT_CREATED |
| Independent verification | Immutable input package, exact digests, verifier identity/version, independently reconstructed ordering and all crash-cut/negative cases. | NOT_CREATED; no verifier run |

### 6.1 Resource and SRE implications

1. **No permit is free while unresolved.** A prepared reservation remains held/charged through partial prepare, ticket persistence and pre-commit reconciliation. A durable COMMIT cannot be silently undone because a later ACK is delayed. Until the issuer proves its terminal state, reserve/consumption obligations stay accounted.
2. **No cross-class settlement.** A terminal effect receipt does not automatically release a DB snapshot, reader pin, cache payload, WMA activation, serialized response, queued payload, outbox record, tombstone, dispatch log segment or backup copy. Conversely, releasing one of those resources does not prove the effect was not sent.
3. **Log is a metered critical-path resource.** The common currentness/dispatch log has its own append, head-read, replication, buffer, queue, checkpoint, archive, replay and restore costs. Its status as an authority does not make storage/work free or permit unrelated owners to absorb its charges.
4. **Admission precedes dependent use.** If the common head cannot be checked, log capacity/durability is unknown, or the declared admission queue is exhausted, no protected commit/send may bypass it. Reject/hold before dependent action; preserve already accepted obligations.
5. **Retention follows unresolved dependency.** Keep the exact commit/ACK/fence chain, ticket, owner receipts and referenced payload/effect evidence until every dependent obligation is terminal under its own owner. Age or a guessed TTL is not a release proof.
6. **Recovery retains old-writer protection.** A restored old head must not serve or dispatch while currentness is unknown. Reconstruct the post-cut history and fence the old incarnation before publishing a recovered head. A sequence reset cannot make old receipts appear current.
7. **No invented limits.** Queue sizes, retention durations, resource units, retry bounds, wait bounds, replication levels and SLOs remain owner-controlled. This review supplies no numeric recommendations.

These requirements align with R6 §5.4 (resource settlement is not effect settlement) and H2/89 §§2.2 and 5.1–5.7. H2/89 identifies the currentness log as a real critical-path resource, while explicitly leaving owner, topology, units, capacity, retention and failure semantics OWNER_UNKNOWN / NOT_SUPPLIED.

## 7. Disposition matrix and required successor work

| Topic | What the exact sources agree on | Unresolved divergence / safe interim state | Required follow-up |
|---|---|---|---|
| Immutable binding and attempt | All records bind to the same OperationBindingV1 digest and exact operation/attempt. | Preserve one attempt/ticket as the sole recovery target after COMMIT ambiguity. | H1 validates identity/security binding and non-substitution; H3 validates formal state/identity invariants. |
| Permit preparation | Each required issuer must prepare/hold an exact one-use reservation; preparation is not consumption or send permission. | Missing receipt means incomplete owner set/reconciliation, not N/A or zero. | Owner-backed complete issuer universe and exact prepare receipts. |
| Ticket durability | Persist the ticket with the exact reservation-receipt vector before any one-use consumption. | Never consume before the ticket is durable. | Successor must bind full OwnerSetWitness and exact receipt vector to ticket. |
| PREPARED_ALL | A complete owner-set and prepared-receipt aggregate is required before COMMIT. | PREPARED_ALL is not COMMIT or send permission. | H3 checks the complete transition relation; owner evidence reconstructs every issuer. |
| DispatchAuthorizationCommit | One currentness-checked COMMIT/ABORT in a shared monotonic log, at most once per exact ticket. | It is unclear whether COMMIT itself is authoritative consumption for every issuer or whether separate post-COMMIT ACKs are mandatory. | H0 chooses a precise authority model after H1/H3 and issuer-owner evidence. |
| One-use consumption | Both designs require one-use permits to be consumed and not reused. | R6 bundles consumption with COMMIT; H2/89 adds exact per-issuer acknowledgements after COMMIT. | Define ACK as evidence of the already committed transition, not a second consume; or prove the shared-transaction equivalent. |
| POSSIBLY_ESCAPED | The fence is one-way; unknown outcome cannot become no-send by timeout or local process state. | R6 creates it in COMMIT; H2/89 creates it after all issuer ACKs, immediately before physical SEND. | H0/H3 must choose and prove exact fence placement and its relation to the egress invocation. |
| Physical send | One send only for the exact ticket, recipient and route; no replacement while outcome is unresolved. | The dispatcher must be unable to invoke send without exact commit/consumption/fence evidence. | Owner evidence for actual egress boundary and enforcement/receipt semantics. |
| Terminal result | Exact terminal effect or actual-boundary no-escape receipt only. | A broker/transport ACK, process exit or timeout cannot settle the effect. | Appoint effect/no-escape owners and independent verifier. |
| Resource settlement | Resource charges and effect state are separate; owner-specific terminal evidence is required. | A released permit/charge cannot reset POSSIBLY_ESCAPED or release unrelated copies/queues/pins/log segments. | H2 owner/resource register, lifecycle crosswalk, retention and recovery proof. |
| Optional authority mutation | A relevant hold must block affected dispatch until fully released. | It is separate from the mandatory per-attempt egress chain; absence needs explicit current-head check/N/A proof. | Keep both branches explicit in the successor. |

### 7.1 Safe fail-closed state until an integrated successor decides

- Before durable COMMIT: no physical send; retain prepared reservations until exact owner release or commit resolution.
- After COMMIT but before complete issuer acknowledgements: COMMIT_UNKNOWN / consumption reconciliation; no send; no permit reuse; retain all relevant charges and log evidence.
- After all ACKs but before the fence: no send. Append/confirm the fence only if the physical boundary can prove the invocation is still prevented; otherwise retain COMMIT_UNKNOWN / POSSIBLY_ESCAPED and do not retry.
- After the fence: POSSIBLY_ESCAPED, regardless of whether a local send response exists. Query only the original ticket/attempt.
- After physical invocation with no terminal receipt: POSSIBLY_ESCAPED / COMMIT_UNKNOWN; retain effect, queue, payload and resource obligations.
- Only an exact terminal effect/no-escape receipt can settle effect state; every resource class still requires its own owner terminal receipt before release.

### 7.2 H1, H3 and H0 follow-up boundaries

**H1 security/privacy:** review that principal, tenant/scope, policy, deletion, recipient/route, permit authority, issuer incarnation, revocation and one-use semantics are current at the chosen serialization point; establish that no alternate path, stale authority or issuer ACK can authorize protected disclosure/send. H2 does not determine security permission or issuer ownership.

**H3 formal:** define the canonical state/event domain and one linearization relation for COMMIT, issuer consumption, fence and physical invocation; prove no duplicate send, no permit reuse, no impossible rollback, no old-writer resurrection and deterministic recovery for every crash cut, including delayed/conflicting receipts and incomparable sequences. H2 does not claim a formal proof.

**H0 integration:** decide whether the live owner topology is (a) one atomic authority transaction or (b) separate issuers requiring the explicit ACK stage. Record the selected event sequence, identities, durable receipts, currentness head, fence semantics, recovery table and fail-closed default in a new immutable successor. Reconcile R6 §6.2/§6.3 with H2/89 §§4.1–4.6 by exact clause/hash; do not edit either source in place.

## 8. Findings, maturity and no-go boundary preserved

This report creates no new severity finding and does not renumber or close any finding.

- H3 F04 remains OPEN; all H3 F01–F11 remain in H3's independent ledger.
- H2-R7-P2-01 remains OPEN; H2/89 is a documentary proposal, not accepted or technically verified.
- H2-R8R3-01..05 remain separate OPEN carry-forward findings; no duplicate severity counting.
- All owner appointments, issuer identities, authority incarnations, physical egress boundaries, currentness-log deployment, capacity, dimensions, units, queue behavior, retention and failure semantics remain OWNER_UNKNOWN / NOT_SUPPLIED / NOT_CREATED.
- All schedules and crash cuts here are DESIGN ONLY / NOT RUN. No tests, formal proofs, model checks, benchmark, runtime or resource measurements were executed.
- R6 and H2/89 remain unchanged and retain their original immutable fingerprints.
- This report is not technical acceptance, security sign-off, formal sign-off, normative adoption, finding closure, D4 freeze, Gate 3 passage, Stage B readiness or Stage C authority.

**Final H2 disposition:** exact cross-contract discrepancy documented; conditional data/SRE-safe ordering recommended for owner/H1/H3 review; all findings OPEN; all verification vectors NOT RUN; UNKNOWN remains fail-closed.


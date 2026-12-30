# H3 R5 Formal Correctness Amendment Proposal — Graph Core + Memory/WMA

**Artifact ID:** AMAI-H3-R5-FORMAL-AMENDMENT-PROPOSAL-20261124  
**TaskCtl:** AMAI-20261124-6fbee06a  
**Parent:** AMAI-20261111-8091f46a  
**Role:** H3 — formal correctness, state-machine contracts, scalar oracle and test architecture  
**Date:** 2026-11-24  
**Class:** design-only normative amendment proposal; based exclusively on the two exact H3 R4 artifacts below  
**Recommendation:** MODIFY / WITHHOLD NORMATIVE FREEZE  
**Findings:** P0=0 / P1=6 / P2=5 / P3=0; F01–F11 all OPEN  
**Schedules:** H3-R4-A31 through H3-R4-A41 — DESIGN ONLY / NOT RUN  
**Implementation / test / fixture / proof / model-check / benchmark / runtime:** NOT RUN  
**Gate 3:** NOT PASSED  
**Stage B:** NOT STARTED / NO-GO  
**Target:** NOT QUALIFIED  
**Stage C:** EXCLUDED

---

## 1. Purpose, custody and evidence boundary

This proposal translates exactly the eleven findings in the completed H3 R4 formal review and accepted H3 closure/evidence matrix into proposed normative R5 contract language and evidence requirements. It is not a new R4 audit, cross-role review, implementation authorization, proof, test result or acceptance. H0 retains sole authority for the project's final technical disposition.

### 1.1 Sole input 1 — H3 R4 formal review

- Path: `architecture-renewal/h3/83_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R4_H3_FORMAL_REVIEW_20261123.md`
- SHA-256: `cd69aa078ea27270cd7f56a37b54b028dbb26ec84f4a1a78dcdf7c1b46f9a16d`
- 397 physical lines; 41,730 bytes; regular/0600; inode 113118877; device 66306; nlink 2.

### 1.2 Sole input 2 — H3 accepted closure/evidence matrix

- Path: `architecture-renewal/h3/84_R4_FORMAL_FINDINGS_CLOSURE_EVIDENCE_MATRIX_H3_20261124.md`
- SHA-256: `1ce5da8a2786b19a8b62f00ae5bd945b80887d3f39b10bf1b7ad401871c807c0`
- 1,347 physical lines; 68,594 bytes; regular/0600; inode 111020166; device 66306; nlink 1.

Both inputs were acquired through one official atomic READ-lease operation. Each was read sequentially from line 1 to its last line. The report returned empty EOF at offset 398; the matrix returned empty EOF at offset 1,348. Six-field PRE/POST vectors matched exactly (SHA, lines, bytes, type, mode, inode/device/link metadata). Both READ leases were released and independent exact-path lock census returned no lock for either input before this output was created. The output path was verified absent before creation.

### 1.3 Exclusions

No integrated R4 draft; no H1/H2 report, matrix or R5 proposal; no H0 synthesis; no R3; no source/code/schema/DDL/SQL/database/test/fixture/proof/benchmark/build/runtime/service/network/host/VM/restore/deployment/indexing artifact was read or used.

Crosswalk R2 D2 physical lines 201–386 and all derivatives remain excluded. No other project file is authorized as an input or output by this task.

### 1.4 Evidence vocabulary

| Class | Meaning | Does not establish |
|---|---|---|
| CONTRACT | Normative field/state/guard/transition/identity/receipt definition | Implementation conformance |
| OWNER EVIDENCE | Durable record from the authority that owns the asserted state/effect | Independent completeness or correctness |
| INDEPENDENT VERIFICATION | Separate reconstruction and recomputation of owner evidence/predicate | H0 acceptance by itself |
| EXECUTION EVIDENCE | Result from a later explicitly authorized, pinned, isolated run | Not produced here |
| UNKNOWN | Not supplied by the sole inputs or not independently evidenced | Must never be treated as PASS or zero |

An absent contract rule cannot be repaired by a signature or evidence record. Conversely, a contract proposal is not an executed test. Owners, issuers, units, limits, thresholds, clocks, numeric budgets and physical boundaries remain UNKNOWN unless the two sole inputs explicitly specify them. This proposal does not invent those facts.

### 1.5 Finding ledger preserved

| ID | Severity | Subject | State |
|---|---:|---|---|
| F01 | P1 | OperationBindingV1 canonical codec | OPEN |
| F02 | P1 | Authority-candidate completeness witness | OPEN |
| F03 | P1 | Coordinator mixed-settlement terminal algebra | OPEN |
| F04 | P1 | Permit/capacity/EgressTicket/EffectState crash composition | OPEN |
| F05 | P1 | Cache validation-to-use linearization | OPEN |
| F06 | P1 | Total restore and rollback transitions | OPEN |
| F07 | P2 | Taint lattice and join algebra | OPEN |
| F08 | P2 | Parent/child resource conservation | OPEN |
| F09 | P2 | WMA Top-K / CompletionProof frontier | OPEN |
| F10 | P2 | Fairness/liveness cohort | OPEN |
| F11 | P2 | Scalar oracle and traceability | OPEN |

No finding is added, removed, merged, split, renumbered, downgraded or closed. No cross-role severity tally is calculated.

## 2. Common normative R5 requirements

These proposed rules apply to all findings.

1. **Exact identity/version binding.** Every binding, snapshot, receipt, pin, allocation, restore attempt, proof and oracle event identifies the exact operation/object, attempt, generation, owner, recipient and schema version relevant to it. Reuse across a different identity is rejected unless explicitly specified.
2. **Canonical digest.** A digest requires a canonical byte preimage, domain separation, codec/schema version and explicit inclusion/exclusion rules. A bare hash is insufficient.
3. **No inferred success.** Timeout, missing response, process exit, socket close, dequeue, transport ACK or coordinator summary does not substitute for an owner receipt or protected-use commit.
4. **Replay/conflict.** Same-key/same-digest duplicate receipt is idempotent. Same-key/different-digest receipt is a conflict; it cannot overwrite accepted state.
5. **Total transitions.** Each declared state/event pair is a guarded legal transition, explicit rejection, or conservative UNKNOWN/RECONCILING transition. An omitted edge is not implementation discretion; it fails closed.
6. **Authoritative owner.** Each fact has one declared source-of-truth owner. Coordinator aggregation does not invent owner state from cache, elapsed time, partial enumeration or assertion.
7. **Independent reconstruction.** A verifier reconstructs candidate sets, owner vectors, frontiers and ledgers from authoritative evidence rather than trusting the author's summary.
8. **Exact revision.** Evidence/disposition applies only to the exact successor hash under review; it does not transfer to a later hash.
9. **Conservative status.** Partial, unknown, stale, conflicting or noncanonical evidence cannot promote to a more permissive state. Unknown remains UNKNOWN / NO-GO.

## 3. F01 — P1 — OperationBindingV1 canonical codec

**H3 anchors:** review §3 F01, §4 F01, §5 item 1, H3-R4-I01, A31.  
**R4 anchors recorded in the review:** §§4.1–4.2, lines 152–187; R4-01–R4-03.

### 3.1 Gap retained

R4 names immutable operation binding, typed presence states, fixed field IDs, canonical collections and domain-separated digest. It does not instantiate enough of the field registry and byte grammar for independent implementations to produce and accept exactly one encoding.

### 3.2 Proposed normative contract

> OperationBindingV1 MUST have one canonical typed representation. Every field MUST be validated against an immutable versioned field registry. Missing required fields, duplicate field IDs, invalid tags, overflow, unknown critical fields, noncanonical ordering, ambiguous absent/null/default values and trailing bytes MUST be rejected.
>
> The registry MUST assign every identity-bearing member a stable field ID/name, wire type, requiredness/presence rule, criticality, value domain, canonical encoding, comparator and version applicability. Field IDs MUST NOT be inferred from struct layout or input order.
>
> Optional values MUST use explicit VALUE / NOT_APPLICABLE / UNKNOWN discriminants. Each variant MUST define payload shape and reason-code registry. Absent, null, empty, zero and default remain distinct unless the registry explicitly defines equivalence.
>
> Variable-length fields MUST have one framing/length encoding. Integers MUST define signedness, width, range and overflow rejection. Text identifiers MUST define byte encoding and normalization. Every collection MUST define deterministic ordering and duplicate treatment.
>
> The digest MUST bind the schema/codec version and the full canonical identity-bearing field sequence under a domain-separated preimage. Nested digests and fields MUST have explicit include/exclude rules. Every grant, permit, effect, ticket and receipt MUST bind to the exact canonical digest and version.

### 3.3 Typed field descriptors

| Type | Required members | Contract role |
|---|---|---|
| OperationBindingSchemaV1 | schema_version, codec_version, field_registry_id/digest, digest_domain | Pins grammar |
| OperationBindingFieldDescriptorV1 | assigned_field_id, stable_name, wire_type, requiredness, criticality, presence_union, value_domain, sort_rule, normalization_rule, version_range | Describes each field |
| OperationBindingFieldValueV1 | assigned_field_id, presence_tag, value_payload or reason_code, schema_version | One typed value |
| OperationBindingCanonicalBytesV1 | schema_version, registry_digest, ordered_entries, canonical_bytes_digest | Canonical representation |
| OperationBindingValidationResultV1 | binding_digest, validation_version, decision, rejection_reason | Accept/reject result |

Actual field IDs, enum members, widths/ranges, text normalization, comparators and digest preimage membership are UNKNOWN until assigned in the authoritative schema registry. Their absence blocks normative freeze.

### 3.4 State/transition and linearization

| State | Event/guard | Next state | Effect |
|---|---|---|---|
| UNPARSED | bytes received | PARSING | Resolve declared version only |
| PARSING | registry/version valid | VALIDATING | Parse without defaults/coercion |
| PARSING | registry/version unknown | REJECTED_UNKNOWN_VERSION | No digest accepted |
| VALIDATING | every descriptor satisfied | CANONICALIZING | Canonical order/framing |
| VALIDATING | duplicate/missing/overflow/invalid tag | REJECTED_INVALID | No downstream use |
| CANONICALIZING | bytes unique and canonical | DIGESTING | Compute domain digest |
| DIGESTING | preimage complete | ACCEPT_CANONICAL | Publish immutable binding |
| DIGESTING | preimage ambiguity | REJECTED_NONCANONICAL | Fail closed |
| ACCEPT_CANONICAL | exact digest/version attached to attempt | BOUND_TO_ATTEMPT | Bind once |
| BOUND_TO_ATTEMPT | changed identity/digest | REJECTED_BINDING_MISMATCH | No replay as old attempt |

**Linearization point:** successful validation + canonical byte/digest commit. A parsed in-memory structure is not yet an authoritative binding.

### 3.5 Invariants and schedule

**H3-R4-I01:** one logical binding has exactly one canonical byte encoding and digest; ambiguous/noncanonical encodings are rejected.

Subproperties: determinism; all identity fields included; schema version domain-separated; no host-specific coercion; changed binding cannot replay the prior attempt.

**H3-R4-A31 (DESIGN ONLY / NOT RUN):** reorder logically equivalent maps/arrays; mutate field IDs, tags, string encoding, lengths, absent/null/empty, duplicates, overflow and trailing bytes. Valid equivalent values must produce identical bytes/digest; malformed forms must be rejected.

### 3.6 Scalar oracle, evidence and closure

Oracle outputs: ACCEPT_CANONICAL, REJECT_INVALID, REJECT_NONCANONICAL, REJECT_UNKNOWN_CRITICAL_VERSION, REJECT_BINDING_MISMATCH. It checks canonical round-trip, determinism, identity completeness and negative encodings.

Owner evidence: approved field registry, enum/reason codes, width/ranges, normalization/comparator, digest preimage and immutable vectors. Independent verifier: independently reconstruct registry/preimage, recompute positive vectors and reject every malformed vector.

- **Mandatory contract:** registry, byte grammar, union tags, ranges, comparator, digest and rejection semantics.
- **Evidence-only:** approved registry artifact, vectors, independent recomputation.
- **Closure predicate:** all required descriptors specified; every positive/negative vector independently agrees; H0 accepts exact successor/evidence.
- **NO-GO:** missing registry information → REJECT/UNKNOWN, never permissive fallback.

## 4. F02 — P1 — Authority-candidate completeness witness

**H3 anchors:** review §3 F02, §4 F02, §5 item 2, H3-R4-I02, A32.  
**R4 anchors recorded in the review:** §§4.3–4.4, lines 189–211.

### 4.1 Gap retained

A digest of candidates already observed does not prove that the candidate universe is complete. An upstream omission can disappear from both the list and its UNKNOWN classification.

### 4.2 Proposed normative contract

> Authority candidate completeness MUST be established against an authoritative immutable enumeration root. A coordinator MUST NOT infer completeness from a local array, successful endpoint response, mutable list, cache or digest of candidates it happened to receive.
>
> A completeness witness MUST bind the operation attempt to one registry identity/incarnation and one monotonic snapshot epoch/revision. It MUST include a snapshot-consistent page/cursor chain, authenticated page linkage, explicit end-of-universe proof, complete candidate-universe commitment, per-candidate APPLICABLE / NOT_APPLICABLE / UNKNOWN classification, applicability-rule version, explicit exclusion reasons and exact witness digest.
>
> The final page MUST prove that no further page exists under that same snapshot. Missing, duplicate or forked pages, inconsistent epochs, absent terminal proof, stale roots or candidate-set mutation invalidate the witness.
>
> The witness MUST be independently verifiable from the authoritative root and enumeration evidence. A receipt from the same component that constructed the list is not proof that the source universe was exhausted.
>
> A registry change that can affect the candidate universe invalidates the prior witness unless a separately specified monotonic delta proof closes the change. No grant, commit or serving decision may rely on incomplete, stale, conflicting or unverifiable completeness evidence.

### 4.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| AuthorityRegistryRootV1 | registry_identity, incarnation, root_version, epoch, root_digest | Immutable enumeration root |
| AuthorityRegistrySnapshotV1 | root_ref, snapshot_id, epoch, snapshot_digest, attempt_ref | Snapshot binding |
| AuthorityCandidatePageV1 | snapshot_ref, page_id/cursor, predecessor_ref, successor_cursor, page_digest, entries | One page |
| AuthorityCandidateEntryV1 | candidate_identity, applicability, rule_version, exclusion_reason, binding_digest | Classification |
| AuthorityEnumerationCompletionV1 | snapshot_ref, final_page_ref, end_of_universe_proof, page_chain_digest, complete_candidate_digest, count_if_defined | Enumeration closure |
| AuthorityCandidateCompletenessWitnessV1 | root_ref, snapshot_ref, completion_ref, candidate_digest, issuer_ref, verifier_ref, witness_digest, attempt_ref | Composite proof |
| AuthorityWitnessValidationV1 | witness_ref, checked_epoch, decision, invalidation_reason | Verifier result |

Actual registry authority, epoch semantics, candidate identity domain, page/cursor protocol, terminal proof mechanism, issuer and verifier remain UNKNOWN until assigned by the relevant authority. This proposal invents none.

### 4.4 State/transition table

| State | Event/guard | Next state | Required effect |
|---|---|---|---|
| NO_SNAPSHOT | authoritative root available | SNAPSHOT_PINNED | Bind root/epoch/attempt |
| SNAPSHOT_PINNED | first page matches snapshot | ENUMERATING | Start page chain |
| ENUMERATING | valid next page linked | ENUMERATING | Append candidates |
| ENUMERATING | valid terminal proof | ENUMERATION_CLOSED | Freeze page chain |
| ENUMERATING | missing/forked/duplicate page | INCOMPLETE | No grant |
| ENUMERATION_CLOSED | every candidate classified | CLASSIFIED | Freeze exclusions/rules |
| CLASSIFIED | independent reconstruction succeeds | WITNESS_VALID | Allow exact-epoch use |
| CLASSIFIED | root/chain cannot be reconstructed | WITNESS_UNKNOWN | Fail closed |
| WITNESS_VALID | relevant registry epoch changes | STALE | Invalidate dependent decisions |
| WITNESS_VALID | exact attempt consumes witness | WITNESS_CONSUMED | Bind use to digest |
| INCOMPLETE / STALE / UNKNOWN | grant or commit requested | REJECTED | No grant/commit |

**Linearization point:** authoritative root, full cursor/page chain, end proof and candidate classifications are pinned to one immutable snapshot and independently validated. The coordinator's local list is not this point.

### 4.5 Invariant, schedule and oracle

**H3-R4-I02:** authority candidate completeness is independently verifiable against a monotonic authoritative enumeration root and end-of-universe proof.

Subproperties: root/epoch binding; nonforked complete page chain; terminal proof; explicit classification for every candidate; anti-rollback; independent reconstruction.

**H3-R4-A32 (DESIGN ONLY / NOT RUN):** omit a middle page while keeping a local digest well-formed; duplicate/fork a cursor; remove the terminal proof; omit a candidate; replay an older epoch; mutate the universe between validation and grant. Expected result: reject incomplete/stale witness, no grant.

Oracle outputs: COMPLETE_VALID, INCOMPLETE, FORKED, STALE, UNKNOWN or INVALID. Assert every authoritative candidate is present once, terminal proof closes the universe, and relevant epoch drift invalidates the witness.

### 4.6 Evidence and closure

**Owner evidence:** authoritative root/incarnation, snapshot/epoch, all pages/cursors, terminal proof, complete candidate set/classifications, applicability-rule version and authenticated receipts.

**Independent verification:** reconstruct chain and set from root; recompute digest/count where defined; verify exclusions and currentness at downstream use. Replaying the coordinator's candidate array is insufficient.

- **Mandatory contract:** root/snapshot, page chain, end proof, classifications, anti-rollback, invalidation and verifier procedure.
- **Evidence-only:** actual registry/page receipts and independent reconstruction.
- **Closure:** independent proof of full universe and currentness for exact attempt, then H0 decision.
- **NO-GO:** incomplete/stale/unknown witness → UNKNOWN / NO GRANT.

---

## 5. F03 — P1 — Coordinator mixed-settlement terminal algebra

**H3 anchors:** review §3 F03, §4 F03, §5 item 3, H3-R4-I03, A33.  
**R4 anchors recorded in the review:** §§6.2–6.4, lines 289–341; R4-04–R4-06.

### 5.1 Gap retained

Owner-local outcomes include GRANTED, CONSUMED, RETAINED, RELEASED, DENIED_NO_GRANT, UNKNOWN and QUARANTINED. The coordinator does not define its terminal representation for every complete mixed vector.

### 5.2 Proposed normative contract

> The coordinator MUST preserve the full per-owner settlement vector and derive terminal status deterministically from that vector. It MUST NOT collapse a mixed CONSUMED / RETAINED / RELEASED result into a scalar that loses owner, claim, allocation, unit or quantity.
>
> Each owner receipt MUST bind the exact attempt, authority, claim/reservation, allocation, unit/quantity, state and immutable receipt digest. A vector is complete only when every required owner has one authenticated, nonconflicting result.
>
> R5 MUST distinguish at least: all released; denied with proven absence of grants; consumed; retained; mixed-but-fully-settled; unresolved/unknown; and conflicting/quarantined. Mixed consumed/retained/released outcomes are a valid mixed-settled result, never DENIED_NO_GRANTS.
>
> Same-key/same-digest replay is idempotent. Same-key/different-digest receipt is a conflict and cannot overwrite prior state. Late receipts reconcile against the same attempt. RECONCILING exits only when the complete owner vector is consistent and independently checkable. Compensation cannot erase an obligation or turn a possible grant into DENIED_NO_GRANTS without owner proof.

### 5.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| OwnerSettlementKeyV1 | attempt_ref, authority_identity, claim_identity, allocation_identity | Exact owner key |
| OwnerSettlementReceiptV1 | key_ref, owner_state, quantity, unit_ref, receipt_version, digest | Immutable outcome |
| CoordinatorSettlementVectorEntryV1 | key_ref, accepted_receipt_ref, digest, settlement_state | One entry |
| CoordinatorSettlementVectorV1 | attempt_ref, required_owner_set_ref, entries, completeness_ref, vector_digest | Complete/partial vector |
| CoordinatorTerminalClassV1 | terminal_class, vector_digest, unresolved_keys, conflict_refs | Aggregate |
| SettlementReconciliationRecordV1 | attempt_ref, prior_vector_digest, late_receipt_ref, decision, new_vector_digest | Late/replay handling |

Actual owner identities, units and quantities remain UNKNOWN unless supplied by the authority.

### 5.4 State/transition table

| Coordinator state | Event/guard | Next state | Required effect |
|---|---|---|---|
| PARTIAL_GRANTED | exact owner grant | PARTIAL_GRANTED / RECONCILING | Append owner result |
| DENIED_WITH_POSSIBLE_GRANTS | possible grant exists | COMPENSATING | Cannot declare no grants |
| COMPENSATING | owner release/consume/retain receipt | RECONCILING | Update that owner only |
| RECONCILING | same-digest replay | RECONCILING or unchanged terminal | Idempotent |
| RECONCILING | same key, changed digest | CONFLICT / QUARANTINED | Freeze aggregate |
| RECONCILING | required owner missing/unknown | RECONCILING | No terminal |
| RECONCILING | complete all-release vector | TERMINAL_RELEASED | Preserve vector |
| RECONCILING | complete proven no-grant vector | DENIED_NO_GRANTS | Preserve proof |
| RECONCILING | complete consumed vector | TERMINAL_CONSUMED | Preserve quantities |
| RECONCILING | complete retained vector | TERMINAL_RETAINED | Preserve quantities |
| RECONCILING | complete mixed vector | TERMINAL_MIXED_SETTLED | Preserve every owner entry |
| UNKNOWN / CONFLICT | new attempt requested | REJECTED | No new attempt |

**Linearization point:** complete required owner set plus one nonconflicting terminal receipt per owner, committed as immutable vector and aggregate class.

### 5.5 Invariant, schedule and oracle

**H3-R4-I03:** every coordinator terminal result is a deterministic function of the complete owner settlement vector; mixed outcomes are never collapsed.

Subproperties: one result per owner/claim/attempt; complete owner set; mixed preservation; conflict safety; duplicate idempotence; no unsafe terminal.

**H3-R4-A33 (DESIGN ONLY / NOT RUN):** permute RELEASED + CONSUMED + RETAINED results; delayed grant after denial; duplicate and changed receipts; compensation before delayed receipt. Expected: immutable correct vector or RECONCILING/UNKNOWN; never double release/consume or false DENIED_NO_GRANTS.

Oracle: deterministic aggregate function, complete-set predicate, per-owner quantity accounting, replay/conflict handling and explicit terminal class.

### 5.6 Evidence and closure

**Owner evidence:** per-owner state/receipt, exact attempt/key/allocation, quantity/unit, consume/release/retain/deny proof and late compensation result.

**Independent verification:** reconstruct required owner set, validate each receipt, recompute vector and aggregate class, replay duplicates/conflicts.

- **Mandatory contract:** vector key, complete-owner predicate, aggregate mapping, mixed semantics and late/replay/conflict guards.
- **Evidence-only:** actual owner receipts and independent reconstruction.
- **Closure:** every complete vector has one deterministic terminal class; partial/conflicting vectors remain nonterminal; H0 accepts.
- **NO-GO:** partial/unknown vector → RECONCILING / no new attempt / no unsafe release.

---

## 6. F04 — P1 — Permit/capacity/EgressTicket/EffectState crash composition

**H3 anchors:** review §3 F04, §4 F04, §5 item 4, H3-R4-I04, A34.  
**R4 anchors recorded in the review:** §§6.5–6.7, lines 342–408; R4-A08; R4-03, R4-07–R4-09.

### 6.1 Gap retained

Separate records are named, but the full product-state/recovery table at each durable-write/crash boundary is absent, especially after one-use permit consumption and before durable ticket.

### 6.2 Proposed normative contract

> A recipient effect MUST be authorized by one same-attempt composite guard across disclosure permit, provider capacity, EffectState, durable submit intent and EgressTicket. Exact attempt, recipient, payload digest and idempotency key MUST agree across all records.
>
> Durable EgressTicket and required submit-intent/possible-escape record MUST commit before dispatch. Where records are owned by separate authorities, R5 MUST enumerate each intermediate product state and the authoritative recovery query/receipt.
>
> Timeout, missing ACK, process death or socket reset after a possible external-effect boundary is POSSIBLY_ESCAPED/UNKNOWN until exact same-attempt owner evidence resolves it. Absence of a local ticket is not proof of NO_SUBMIT if dispatch could have crossed an unrecorded boundary.
>
> Permit/capacity MUST NOT be released and a new attempt/key MUST NOT be issued while a possible escape, consumed permit, unknown owner state or conflict remains.
>
> FENCED_PENDING_RECONCILIATION MUST be a first-class state with explicit ingress/exit guards and must retain all unresolved charges, permits, effects and receipt obligations.

### 6.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| RecipientEffectAttemptV1 | operation_binding_digest, attempt_identity, recipient, payload_digest, idempotency_key | Composite attempt |
| DisclosurePermitStateV1 | permit_identity, attempt_ref, one_use_state, owner_receipt_ref | Disclosure authority |
| CapacityPermitStateV1 | permit_identity, allocation_identity, quantity, unit_ref, state, owner_receipt_ref | Capacity |
| EffectStateV1 | attempt_ref, recipient, effect_state, possible_escape_state, transition_receipt | Per-recipient effect |
| EgressSubmitIntentV1 | attempt_ref, payload_digest, recipient, durable_intent_state, digest | Submit intent |
| EgressTicketV1 | attempt_ref, recipient, payload_digest, idempotency_key, ticket_digest, durable_commit_receipt | Durable ticket |
| SinkEffectReceiptV1 | attempt_ref, sink_identity, outcome, effect_digest, owner_receipt_digest | Sink result |
| CompositeEgressCommitV1 | attempt_ref, permit_ref, capacity_ref, effect_ref, intent_ref, ticket_ref, guard_digest | Same-attempt guard |
| EgressReconciliationRecordV1 | attempt_ref, observed_cut, possible_escape_class, owner_queries, resolution_receipts | Recovery |

Owner/issuer, provider units, expiry, clock source, physical capacity boundary and limits remain UNKNOWN unless supplied.

### 6.4 Composite-state/crash table

| Phase | Permit | Capacity | Egress/effect | Crash result and guard |
|---|---|---|---|---|
| C0 no reservation | no consume | no reservation | no intent/ticket | Same attempt may start |
| C1 reserved | reserved | GRANTED | not submitted | Continue same attempt |
| C2 consume requested | request pending | request pending or GRANTED | no ticket | Reconcile; no dispatch |
| C3 one owner consumed | CONSUMED/UNKNOWN | GRANTED/requested/UNKNOWN | no ticket | FENCED_PENDING_RECONCILIATION |
| C4 both owners committed | CONSUMED | CONSUMED | no durable intent/ticket | Persist intent/ticket; no dispatch |
| C5 intent durable | CONSUMED | CONSUMED | intent durable, ticket absent | Reconcile ticket; dispatch closed |
| C6 ticket durable | CONSUMED | CONSUMED | intent + ticket durable | Dispatch only after composite guard |
| C7 possible escape | retained/consumed | retained/consumed | dispatch may have escaped; sink unresolved | Fence; no new attempt/release |
| C8 sink terminal | exact owner result | exact owner result | matching sink receipt | Close exact attempt if all guards pass |
| C9 conflict/unknown | conflicting/unknown | conflicting/unknown | ambiguous receipt | QUARANTINED / no release |

R5 must state actual commit order, atomicity and authoritative recovery query for each cut; this proposal does not assume transactions span independent owners.

**Linearization point:** same-attempt composite guard validates and commits disclosure permit, provider-capacity state, EffectState, submit intent and durable EgressTicket before dispatch.

### 6.5 Invariant, schedule and oracle

**H3-R4-I04:** egress cannot open until the exact composite guard passes; every crash boundary has same-attempt reconciliation.

**H3-R4-A34 (DESIGN ONLY / NOT RUN):** crash after every separate reservation/consume/intent/ticket durable write, then restart with delayed/duplicate/conflicting receipts. Expected: same-attempt reconciliation; no dispatch before ticket/intent; no release or new key while possible escape unresolved.

Oracle models product state, exact identity tuple, possible escape, durable cuts, owner receipts and dispatch guard. It asserts every cut maps to a safe state and unknown escape never becomes NO_SUBMIT by timeout.

### 6.6 Evidence and closure

**Owner evidence:** permit state, capacity charge, EffectState, intent, ticket, dispatch boundary and sink/NO_SUBMIT receipts all bound to same attempt.

**Independent verification:** reconstruct durable order across owners; verify identities; establish ticket/intent precede dispatch; check every cut and reject timeout-as-NO_SUBMIT.

- **Mandatory contract:** composite schema, durable order, cut table, escape semantics, same-attempt recovery and no-release/no-new-attempt guards.
- **Evidence-only:** owner receipts, transaction/durability evidence, chronology and independent reconstruction.
- **Closure:** total cross-machine crash table and independently verified no-send/no-release guard.
- **NO-GO:** unresolved cut → FENCED_PENDING_RECONCILIATION / POSSIBLY_ESCAPED / NO RELEASE / NO NEW ATTEMPT.

## 7. F05 — P1 — Cache hit validation-to-use linearization

**H3 anchors:** review §3 F05, §4 F05, §5 item 5, H3-R4-I05, A35.  
**R4 anchors recorded in the review:** §7.6, lines 446–462; R4-13, R4-17 and R4-A16.

### 7.1 Gap retained

A hit may validate a currentness token and then use the cached value after deletion, ACL or generation invalidation wins. Fill/publication serialization does not automatically serialize the validation-to-use interval.

### 7.2 Proposed normative contract

> Every protected cache hit MUST acquire one linearized currentness-use right that remains valid through protected consumption. An initial token equality check is not sufficient authorization for later expansion, score, count, hydration or observable output.
>
> The proposed R5 form is an immutable owner-issued `CacheHitUsePinV1` bound to exact cache key, entry digest, generation/currentness token, ACL/policy/deletion frontier, consumer operation, attempt and protected-use scope. The pin linearizes the hit before invalidation and remains visible to drain/reclamation accounting until released.
>
> The cache authority MUST order pin acquisition and invalidation. If invalidation linearizes first, pin acquisition fails. If pin acquisition linearizes first, the hit may complete only within the exact pinned scope. Invalidation/drain MUST wait for or fence that pin before reclaiming or claiming no protected consumer remains.
>
> Expiry, revocation, scope loss or generation change before protected consumption rejects the use. A compare-and-use commit is an acceptable alternative only if it provides the same atomic ordering at final use and defines its own linearization/evidence.

### 7.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| CacheHitUseKeyV1 | cache_key_digest, entry_digest, attempt_ref, consumer_scope_digest | Exact use |
| CacheHitCurrentnessTokenV1 | generation_token, ACL_frontier, policy_frontier, deletion_high_water, source_version_refs | Currentness |
| CacheHitUsePinV1 | use_key_ref, token_ref, owner_ref, pin_state, scope_digest, acquisition_receipt, validity_condition | Pinned right |
| CacheInvalidationRecordV1 | invalidation_identity, affected_scope, next_token, linearization_receipt | Invalidation |
| CacheHitUseCompletionV1 | pin_ref, protected_use_digest, completion_receipt, release_receipt | Completion |
| CacheHitUseDecisionV1 | use_key_ref, decision, reason, observed_token, invalidation_order | Oracle result |

Actual token component registry, issuer, owner, clock, expiry rule and physical pin boundary remain UNKNOWN where not specified by the source inputs.

### 7.4 State/transition table and linearization

| State/event | Guard | Next state/effect |
|---|---|---|
| LOOKUP → VALIDATING | entry/key match | Read exact token/scope |
| VALIDATING → PIN_REQUESTED | all currentness/admission checks pass | Request exact pin |
| VALIDATING → HIT_REJECTED | mismatch/unknown/stale | No protected use |
| PIN_REQUESTED + invalidation first | invalidation linearized first | HIT_REJECTED |
| PIN_REQUESTED + pin first | exact token still current | PINNED_FOR_USE |
| PINNED_FOR_USE → IN_USE | scope/attempt exact, pin valid | Protected use begins |
| IN_USE → USE_COMPLETED | pin valid through use | Record completion |
| USE_COMPLETED → PIN_RELEASED | matching release receipt | Remove outstanding pin |
| Invalidation after pin | pin already won | DRAINING_OR_WAITING; account for pin |
| Any pin + expiry/revocation/scope loss before use | validity no longer holds | reject/fence |
| Any state + conflicting receipt | identity/digest mismatch | QUARANTINED |

**Linearization point:** serialized acquisition of `CacheHitUsePinV1` against the currentness token. The pin covers the full protected-use interval.

### 7.5 Invariant, schedule and oracle

**H3-R4-I05:** cache-hit token validation remains valid through protected consumption by a linearized pin or equivalent compare-and-use guard.

Subproperties: exact binding; invalidation ordering; earlier pin accounted through use; post-loss use rejected; every live pin contributes to drain/reclaim.

**H3-R4-A35 (DESIGN ONLY / NOT RUN):** pause after token validation but before use; linearize deletion/ACL/generation invalidation; resume. Expected: reject, unless an exact pre-invalidation pin remains valid through use.

Oracle models hit/use/invalidation order, pin lifecycle and drain count. It must show only two legal outcomes: invalidation wins → reject; pin wins → complete under exact scope. There is no stale-serve third path.

**Owner evidence:** currentness token/frontiers, pin receipt, invalidation receipt, protected-use completion, release receipt and drain accounting.  
**Independent verification:** reconstruct event order and token; prove the pin remained valid through actual protected use; reproduce invalidation-first rejection.

- **Mandatory contract:** pin/compare-and-use protocol, scope, ordering, expiry, drain accounting.
- **Evidence-only:** real pin/invalidation/use/release records and independent race reconstruction.
- **Closure:** exact linearization plus both race outcomes independently verified.
- **NO-GO:** no valid pin/guard → HIT_REJECTED / NO PROTECTED USE.

---

## 8. F06 — P1 — Total restore and rollback transitions

**H3 anchors:** review §3 F06, §4 F06, §5 item 6, H3-R4-I06, A36.  
**R4 anchors recorded in the review:** §§10.3–10.4, lines 552–578; R4-19–R4-20 and A25–A26.

### 8.1 Gap retained

R4 lists restore/non-serving states without a complete state/event/guard table, failure ingress, partial publication behavior or explicit composition with quiesce reconciliation.

### 8.2 Proposed normative contract

> The restore/rollback machine MUST be total over every declared state and event. Each state MUST have serving/non-serving classification, permitted ingress/egress, guards, owner receipts and UNKNOWN behavior.
>
> The state enum alone does not create legal transitions. Every validation failure, timeout, stale frontier, missing receipt, partial replay/publication, outstanding pin/charge/effect, cancellation, crash/restart and late receipt MUST map to an explicit guarded transition or rejection.
>
> Every failure before the sole serving publication point MUST remain non-serving. ROLLED_BACK, INCOMPLETE, UNKNOWN, QUARANTINED_NON_SERVING and ABANDONED_NON_SERVING MUST never serve and MUST NOT erase pins, charges, receipts, copies or effects. Retry remains the same attempt unless an owner-authorized terminal proof permits a new attempt.
>
> SERVING is reachable only through one guarded publication commit after inventory, replay, currentness, owner receipts, generation identity and pin/charge/effect accounting are complete for that exact attempt.
>
> Restore DRAIN_RECONCILING MUST either be a typed instance of quiesce reconciliation or a separately defined machine with explicit composition and shared receipt/ownership rules.

### 8.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| RestoreAttemptV1 | restore_identity, attempt_identity, source_generation, target_generation, snapshot_ref, contract_version | Attempt |
| RestoreStateV1 | attempt_ref, state, serving_classification, state_version | Current phase |
| RestoreTransitionEventV1 | attempt_ref, event_type, event_identity, source_frontier, receipt_refs | Trigger |
| RestoreTransitionGuardV1 | required_receipts, inventory, replay, generation, pin_charge_effect, currentness predicates | Guard |
| RestorePhaseReceiptV1 | attempt_ref, phase, owner_ref, result, durable_digest | Phase evidence |
| RestorePublicationCommitV1 | attempt_ref, target_generation, guard_digest, receipt_bundle, commit_receipt | Sole serving commit |
| RestoreRollbackReceiptV1 | attempt_ref, rollback_state, retained_obligations, owner_receipts | Rollback |
| RestoreReconciliationLinkV1 | restore_attempt_ref, quiesce_attempt_ref, composition_version, shared_receipts | Machine composition |

Unknown phase owners, generations, physical publication boundary, high-water source and numeric limits remain UNKNOWN.

### 8.4 Required state/transition table

| State | Classification | Permitted outcome |
|---|---|---|
| PREPARING | NON_SERVING | Pin inputs; move to FENCING or RESTORE_BLOCKED/UNKNOWN |
| FENCING | NON_SERVING | Only verified fence → INVENTORY_VALIDATING; incomplete fence → FENCE_UNKNOWN/RESTORE_BLOCKED |
| INVENTORY_VALIDATING | NON_SERVING | Complete inventory → REPLAYING; missing/unknown → INCOMPLETE/UNKNOWN/QUARANTINED |
| REPLAYING | NON_SERVING | Complete replay frontier → VALIDATING; crash/partial → DRAIN_RECONCILING/RESTORE_BLOCKED |
| VALIDATING | NON_SERVING | All guards true → PUBLISHING; mismatch → RESTORE_BLOCKED/UNKNOWN |
| PUBLISHING | NON_SERVING until commit | Single publication commit → RESTORED_FENCED; ambiguous partial commit → UNKNOWN/QUARANTINED |
| RESTORED_FENCED | NON_SERVING | Post-publication proofs pass → SERVING; unknown → RESTORE_BLOCKED |
| SERVING | SERVING | Only defined serving lifecycle transitions |
| RESTORE_BLOCKED | NON_SERVING | Same-attempt retry, DRAIN_RECONCILING, rollback, incomplete, unknown, quarantine or abandon with guards |
| DRAIN_RECONCILING | NON_SERVING | All obligations/census reconciled → guarded next phase; otherwise remain/quarantine |
| ROLLBACK_REQUESTED | NON_SERVING | Owner-backed completion → ROLLED_BACK; partial/unknown → UNKNOWN/quarantine |
| ROLLED_BACK | NON_SERVING | No serving edge; obligations remain auditable |
| INCOMPLETE | NON_SERVING | Explicit same-attempt repair or owner-authorized terminal decision |
| UNKNOWN | NON_SERVING | Exact owner reconciliation or quarantine/abandon |
| QUARANTINED_NON_SERVING | NON_SERVING | Hold all obligations; no serving/release without separate owner proof |
| ABANDONED_NON_SERVING | NON_SERVING | No serving edge; retain audit/obligation records |

For every state/event pair, R5 must define source, destination, event, guard, owner receipt, generation/frontier/pin/charge vector, durability and late-receipt behavior. Unspecified edge = rejection.

**Linearization point:** the single guarded target-side publication commit; RESTORED_FENCED is not SERVING.

### 8.5 Invariant, schedule and oracle

**H3-R4-I06:** every restore state/failure has explicit serving or non-serving guard; rollback/abandon never erases obligations.

Subproperties: totality; phase-failure non-serving result; one serving gate; obligation conservation; same-attempt recovery; late receipts cannot skip reconciliation.

**H3-R4-A36 (DESIGN ONLY / NOT RUN):** inject failure/delayed receipts at every phase PREPARING through PUBLISHING; test partial publication, copy result, outstanding pin/charge, cancellation, crash/restart and rollback conflict. Expected: named non-serving outcome unless the sole publication guard succeeds.

Oracle requires full transition table, fault cuts, receipt matching, serving classification, pin/charge/effect conservation, quiesce composition and mutation coverage.

**Owner evidence:** snapshot, generation, inventory, replay/copy frontier, high-water/currentness, pins/charges/effects, fence, publication, rollback/quarantine receipts.  
**Independent verification:** reconstruct inventory/replay/currentness, enumerate failures, prove no obligation drops and sole serving guard.

- **Mandatory contract:** total state/event/guard table, failure and late-receipt rules, serving classification and machine composition.
- **Evidence-only:** actual snapshot/inventory/replay/owner/publication/rollback records and independent validation.
- **Closure:** all phase failures non-serving; only guarded publication serves.
- **NO-GO:** partial/unknown restore → NON_SERVING.

---

## 9. F07 — P2 — Taint lattice and join algebra

**H3 anchors:** review §3 F07, §4 F07, §5 item 7, H3-R4-I07, A37.  
**R4 anchors recorded in the review:** §5.1, lines 230–245; R4-10.

### 9.1 Proposed normative contract

> Each taint axis MUST declare a versioned finite domain and explicit partial order. The join of two values MUST be the unique least upper bound when one exists. If no unique least upper bound exists, return the declared conflict result; do not select a less restrictive value by implementation preference.
>
> The multi-input join MUST define determinism and whether it is associative, commutative and idempotent. Unknown values/version, missing provenance and incompatible tenant/scope/transform inputs MUST yield the explicitly defined fail-closed result. No unknown/conflict may be silently coerced into an ordinary permissive label.
>
> The product of all declared axes MUST have deterministic composition and canonical serialization.

Actual enum values and ordering are not supplied by the H3 inputs and must not be invented.

### 9.2 Typed schema proposal

| Type | Required fields |
|---|---|
| TaintAxisRegistryV1 | axis_id, schema_version, supported_values, order_relation, registry_digest |
| TaintJoinEntryV1 | axis_id, left_value, right_value, result_or_conflict |
| TaintLabelV1 | registry_version, axis_values, provenance_refs, tenant_scope_ref, transform_version |
| TaintJoinResultV1 | input_digests, result_or_unknown_or_conflict, result_digest |
| TaintJoinVerificationV1 | join_version, input_set_digest, recomputed_result, verifier_ref |

### 9.3 Algebra and transition

For each axis domain (D_i) with declared partial order (preceq_i), define (a sqcup_i b) as its unique least upper bound. If none exists, return JOIN_CONFLICT. Unknown schema/provenance returns JOIN_UNKNOWN unless the contract explicitly defines a stricter result. Compose the four-axis product componentwise only if registry, tenant, scope and transform compatibility hold.

| State/event | Guard | Result |
|---|---|---|
| UNVALIDATED + supported value/provenance | registry version valid | VALIDATED |
| UNVALIDATED + unknown/missing | cannot interpret axis | JOIN_UNKNOWN |
| VALIDATED + compatible pair | unique LUB on every axis | JOINED |
| VALIDATED + no unique LUB | incomparable/conflicting | JOIN_CONFLICT |
| VALIDATED + tenant/scope/transform mismatch | compatibility rule rejects | JOIN_CONFLICT/JOIN_UNKNOWN |
| JOINED + more values | same join version | deterministic fold |
| unknown version appears | unsupported | JOIN_UNKNOWN |
| conflict/unknown serialized permissively | prohibited | REJECTED |

**Linearization point:** all inputs validated under one registry version and deterministic product join committed.

### 9.4 Invariant, schedule and closure

**H3-R4-I07:** taint join is deterministic/closed; UNKNOWN/CONFLICT cannot produce a less restrictive output.

**H3-R4-A37 (DESIGN ONLY / NOT RUN):** pairwise/multi-axis combinations in varied orders, unknown versions, missing provenance, tenant/scope conflict and transform mismatch. Expected: identical deterministic result or identical fail-closed result.

Oracle: finite versioned domains, partial-order/LUB checks, product fold, permutation invariance and canonical vectors.

**Owner evidence:** approved domains/order/join/compatibility rules.  
**Independent verification:** independently rebuild pairwise joins, LUB uniqueness and permutation results; prove unknown/conflict never weakens.

- **Mandatory contract:** domain, order, join, unknown/conflict, product and serialization rules.
- **Evidence-only:** approved registries and complete independent vectors.
- **Closure:** every supported pair/version independently recomputable.
- **NO-GO:** unknown/incompatible → JOIN_UNKNOWN/JOIN_CONFLICT; no permissive serialization.

## 10. F08 — P2 — Parent/child resource conservation

**H3 anchors:** review §3 F08, §4 F08, §5 item 8, H3-R4-I08, A38.  
**R4 anchors recorded in the review:** §§11.1–11.2, lines 579–600; R4-15–R4-18.

### 10.1 Gap retained

The exclusive-child-plus-residual equation does not separately model unique shared/COW allocations or all transitional charge states. Capacity partition and charge obligations must be separate ledgers.

### 10.2 Proposed normative contract

> At each declared accounting boundary, parent capacity MUST be partitioned into disjoint allocation identities: exclusive live child allocations, unique shared/COW allocation identities and parent residual capacity. Each allocation identity MUST appear exactly once in the partition. Multiple child references to one shared allocation do not multiply its quantity.
>
> The proposed capacity identity is:
>
> `Q_parent = Q_exclusive_children + Q_unique_shared_allocations + Q_parent_residual`
>
> This is a capacity partition for one declared unit/boundary, not the lifecycle-charge equation.
>
> Outstanding charge obligations MUST be tracked in a separate lifecycle ledger. Each allocation identity has exactly one current lifecycle state (using the approved vocabulary, including RESERVED, COMMITTED, CONSUMED, RETAINED, RELEASE_PENDING and RELEASED). Capacity partition and lifecycle records MUST reconcile by stable allocation identity. Split, merge, reserve, commit, consume, retain and release MUST preserve conservation.
>
> A shared allocation is releasable only after the final authorized reference/owner receipt proves closure. Missing, duplicate, conflicting or unit-incompatible evidence quarantines the allocation; it does not permit decrement or release.

### 10.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| AllocationIdentityV1 | allocation_id, physical_boundary_ref, resource_kind, unit_ref | Stable allocation |
| AllocationOwnershipV1 | allocation_id, parent_ref, child_refs, allocation_class | Exclusive/shared/residual |
| ParentCapacityPartitionV1 | parent_ref, ledger_epoch, exclusive_set, shared_set, residual_quantity, unit_ref, digest | Capacity partition |
| ChargeLifecycleRecordV1 | allocation_id, lifecycle_state, quantity, unit_ref, owner_receipt_ref, state_version | Obligation ledger |
| SharedAllocationReferenceV1 | allocation_id, child_ref, reference_identity, reference_state | Child reference |
| AllocationTransitionReceiptV1 | allocation_id, transition, prior_state, next_state, quantity_delta, owner_receipt_digest | State transition |
| ParentChildConservationCheckV1 | parent_ref, partition_ref, lifecycle_ref, independently_computed_quantity, result | Reconciliation |

Actual resource kinds, boundaries, units, owner, quantities and limits remain UNKNOWN.

### 10.4 State/transition table

| Event | Preconditions | Capacity partition | Lifecycle ledger | Guard |
|---|---|---|---|---|
| RESERVE | new allocation identity | allocate from residual as defined | RESERVED | exact unit/boundary; unique ID |
| COMMIT | owner reservation receipt | no duplicate movement | COMMITTED | exact allocation/receipt |
| CONSUME | owner consume receipt | retain capacity accounting | CONSUMED | consume is not implicit release |
| RETAIN | owner retain receipt | keep allocated | RETAINED | explicit owner evidence |
| RELEASE_REQUEST | release candidate | no decrement yet | RELEASE_PENDING | final reference proof needed |
| RELEASE_COMMIT | final owner/reference receipt | return quantity exactly once | RELEASED | no live references |
| SPLIT | parent partition pinned | create children; preserve sum | partition lifecycle explicitly | disjoint IDs |
| MERGE | children reconciled | merge without duplicate identity | reconcile obligations | all child evidence |
| ADD_SHARED_REFERENCE | shared ID exists | do not add physical quantity | add reference only | count shared ID once |
| REMOVE_SHARED_REFERENCE | close receipt valid | retain while other refs exist | remove one reference | release only on final close |
| CONFLICT/UNKNOWN | mismatch or missing evidence | freeze | QUARANTINED/UNKNOWN | no decrement/release |

**Linearization point:** authoritative owner receipt commits the allocation identity's state/version/quantity. A partition is reconciled only for one consistent ledger epoch.

### 10.5 Invariant, schedule and oracle

**H3-R4-I08:** each physical allocation identity is counted exactly once across exclusive, shared, residual and transitional charge states.

Subproperties: disjoint partition; shared uniqueness; one lifecycle state per identity/epoch; split/merge conservation; no premature release; unit/boundary compatibility.

**H3-R4-A38 (DESIGN ONLY / NOT RUN):** split one parent into exclusive/shared COW children; close out of order; replay a close; deliver delayed final-release receipt. Expected: parent equation holds after every event, shared allocation counted once and retained until final authorized close.

Oracle: typed allocation graph, unit/boundary, disjoint partition, lifecycle ledger, split/merge/refcount, conservation after every transition, negative/overflow/unit mismatch and receipt replay/conflict.

**Owner evidence:** stable allocation IDs, parent/child relationship, per-boundary quantity/unit, lifecycle receipts and final shared-close receipt.  
**Independent verification:** rebuild disjoint allocation set, recompute quantity equality, count shared IDs once, prove final-reference guard.

- **Mandatory contract:** partition identity, lifecycle ledger, shared-reference semantics, transition equations, units and release guards.
- **Evidence-only:** owner allocation/quantity receipts and independent reconciliation.
- **Closure:** every identity accounted exactly once in both ledgers across all transitions.
- **NO-GO:** imbalance or UNKNOWN → QUARANTINE / NO RELEASE.

---

## 11. F09 — P2 — WMA Top-K frontier and CompletionProof

**H3 anchors:** review §3 F09, §4 F09, §5 item 9, H3-R4-I09, A39.  
**R4 anchors recorded in the review:** §§8.4–8.5, lines 498–528; R4-21, A23–A24.

### 11.1 Gap retained

R4 requires a closed competitive frontier and CompletionProof but does not specify operator/profile upper bounds, arithmetic/tie rules or a verifier that can independently recompute completion.

### 11.2 Proposed normative contract

> A WMA Top-K result MUST be COMPLETE only when every unvisited eligible candidate is proven unable to outrank the Kth retained candidate under the exact versioned scoring and tie-breaking contract.
>
> Every approved traversal/operator/profile MUST define a conservative admissible upper-bound function for each unvisited frontier. A bound MUST be valid for all candidates represented by that frontier under the same operator/schema/profile version. Missing, stale, unverified or incompatible bound is UNKNOWN and cannot close the frontier.
>
> Ranking MUST define deterministic arithmetic, overflow and total tie-breaking. Deduplication MUST preserve independent source-lineage identities and required support/debit obligations. Best-path strength is not a substitute for source-lineage completeness.
>
> CompletionProofV1 MUST bind the eligible candidate universe, scoring/operator/profile version, frontier state, unvisited-bound evidence, selected Top-K result, tie frontier, lineage/support records and required debit/owner evidence. An independent verifier MUST recompute frontier closure.
>
> For zero results, COMPLETE requires proof that the full eligible universe was considered or conservatively bounded below the completion condition. Empty response or early stop is not proof.
>
> UNKNOWN bound, incomplete universe, unresolved tie, arithmetic overflow, incomplete lineage or missing debit evidence MUST leave the result PARTIAL/UNKNOWN, never COMPLETE.

### 11.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| WmaCandidateIdentityV1 | candidate_id, source_lineage_refs, eligibility_ref | Candidate |
| WmaScoringProfileV1 | profile_id/version, operator_versions, score_domain, tie_rule_ref, arithmetic_rule_ref | Ranking contract |
| WmaFrontierNodeV1 | frontier_id, operator_version, unvisited_set_ref, upper_bound, bound_proof_ref | Unvisited frontier |
| WmaTopKResultV1 | profile_ref, candidate_set_ref, selected_candidates, kth_score, tie_frontier_ref, lineage_refs | Result |
| WmaCompletionProofV1 | result_ref, universe_ref, frontier_refs, bound_proofs, lineage_support_refs, debit_receipts, digest | Completion witness |
| WmaCompletionVerificationV1 | proof_ref, recomputed_frontier_status, verifier_ref, decision | Independent result |

Score units, profile values, operator list, thresholds, rounding and arithmetic domain remain UNKNOWN unless approved. No numeric value is assigned here.

### 11.4 State/transition table

| State | Condition | Result |
|---|---|---|
| DISCOVERING | eligible universe/frontier still expanding | PARTIAL |
| SCORING | score valid for pinned profile | continue |
| FRONTIER_OPEN | any bound may reach/exceed Kth candidate | PARTIAL |
| FRONTIER_UNKNOWN | required bound/profile/universe unknown or stale | UNKNOWN/PARTIAL |
| LINEAGE_INCOMPLETE | lineage/debit obligations unresolved | PARTIAL |
| FRONTIER_CLOSED | every unvisited bound is below Kth under total order, or tie rule proves it cannot outrank | proceed to proof |
| COMPLETION_PROOF_BUILT | all proof components pinned | verification required |
| COMPLETE | independent verifier confirms all predicates | COMPLETE |
| REJECTED | digest/profile/bound/lineage mismatch | reject |

A bound equal to Kth score remains open unless the total tie order proves no candidate in that frontier can outrank the retained boundary.

**Linearization point:** CompletionProof bound to one immutable universe/profile/frontier and independently verified.

### 11.5 Invariant, schedule and oracle

**H3-R4-I09:** COMPLETE Top-K requires a conservative operator-specific upper-bound proof closing the entire competitive frontier and lineage/debit obligations.

Subproperties: conservative versioned bounds; deterministic ties/arithmetic; unvisited candidates cannot outrank; dedup preserves lineage; UNKNOWN never COMPLETE; zero-result proof covers entire eligible universe.

**H3-R4-A39 (DESIGN ONLY / NOT RUN):** leave an unvisited branch whose bound equals/exceeds Kth score; include tie, overflow, dedup and incomplete lineage. Expected: PARTIAL/UNKNOWN until frontier and lineage obligations close.

Oracle: candidate universe, operator/profile bound, tie comparator, overflow behavior, frontier closure, zero-result rule and CompletionProof verifier.

**Owner evidence:** approved profile/operators, candidate universe, frontier, bound derivation, tie rules, lineage/debit receipts.  
**Independent verification:** reconstruct universe/frontier; recompute bounds/ranking/ties; verify lineage/debits and proof digest.

- **Mandatory contract:** universe, conservative bound, tie/overflow, lineage/dedup, CompletionProof and COMPLETE rule.
- **Evidence-only:** actual frontier/bounds/lineage/owner receipts and independent recomputation.
- **Closure:** full predicate independently reproducible.
- **NO-GO:** unknown/competitive frontier → PARTIAL/UNKNOWN / NEVER COMPLETE.

---

## 12. F10 — P2 — Fairness/liveness cohort and useful progress

**H3 anchors:** review §3 F10, §4 F10, §5 item 10, H3-R4-I10, A40.  
**R4 anchors recorded in the review:** §11.4 lines 601–608; §13 lines 735–747; R4-23.

### 12.1 Gap retained

R4 names eligibility, aging, starvation, priority inversion, nested fanout, retry/cancellation accounting and useful progress, but does not define a reproducible eligible cohort, age clock, denominator or progress event. Dequeue and transport ACK are not useful progress.

### 12.2 Proposed normative contract

> Any fairness/liveness claim MUST name the eligible-request cohort, cohort snapshot/version, age-start event and clock, useful-service-progress event, denominator, observation window and load/availability assumptions. Independent observers over the same pinned event ledger MUST derive the same cohort and result.
>
> A request enters the cohort only at the declared eligibility linearization event. Ineligible or prerequisite-blocked work cannot be silently included/excluded after observing the outcome.
>
> Dequeue, enqueue, transport ACK or worker acceptance MUST NOT count as useful progress unless the contract proves that the event includes the declared bounded service unit. Progress MUST bind to request/operation identity and an owner-backed completed work unit.
>
> Age clock MUST identify its monotonic source and exact start/pause/resume/termination events. Retry, cancellation, deferral, rejection and nested child/fanout work MUST have deterministic cohort and denominator treatment.
>
> Starvation and priority-inversion predicates MUST use the same versioned cohort and progress ledger. Liveness remains conditional on explicit load and availability assumptions. Unapproved numeric SLOs/thresholds remain UNKNOWN.

### 12.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| FairnessCohortDefinitionV1 | cohort_version, eligibility_event/predicate, included/excluded classes, parent_child_rule | Membership |
| FairnessCohortSnapshotV1 | definition_ref, snapshot_frontier, request_ids, digest | Immutable cohort |
| FairnessAgeRecordV1 | request_id, age_start_event, clock_source, age_state, pause_resume_events | Wait clock |
| UsefulServiceProgressV1 | request_id, operation_ref, event_type, bounded_work_identity, owner_receipt_ref | Useful progress |
| FairnessAccountingRecordV1 | request_id, retry/cancel/defer/reject status, denominator_effect, cohort_ref | Accounting |
| FairnessEvaluationV1 | cohort_ref, window, starvation_predicate_version, result, assumptions_ref | Evaluation |

Actual owner, clock, units, windows, weights, limits and targets remain UNKNOWN pending owner decision.

### 12.4 Event/state table

| Event | Cohort/age effect | Progress effect |
|---|---|---|
| REQUEST_SUBMITTED | no cohort membership unless eligible | none |
| ELIGIBILITY_COMMITTED | add to versioned cohort; start age per rule | none |
| DEQUEUE/DISPATCH | retain membership | not useful progress |
| TRANSPORT_ACK/WORKER_ACCEPTED | retain per policy | not useful progress by itself |
| USEFUL_BOUNDED_WORK_COMMITTED | update progress | count only under pinned rule |
| RETRY | apply declared retry rule | no progress unless work completed |
| DEFER/PAUSE | apply exact age/cohort rule | none |
| CANCEL/REJECT | apply denominator/terminal policy | not progress |
| COMPLETE | terminalize per rule | terminal result |
| STARVATION_CHECK | evaluate same cohort/window | use only committed progress |

**Linearization:** eligibility at the authoritative cohort admission event; useful progress at the owner-backed commit of the defined bounded work unit.

### 12.5 Invariant, schedule and oracle

**H3-R4-I10:** fairness claims are computed from a versioned eligible cohort and owner-defined service-progress/starvation predicates.

Subproperties: reproducible membership; unambiguous age clock; ACK/dequeue not progress; deterministic retry/cancel/defer accounting; explicit liveness assumptions.

**H3-R4-A40 (DESIGN ONLY / NOT RUN):** sustain high-priority arrivals while a lower-priority request remains continuously eligible; vary retries, cancels, deferrals, queueing and child fanout. Expected: starvation detected by versioned denominator; ACK/dequeue cannot count as useful work.

Oracle: cohort membership, age-event model, useful-progress events, accounting and starvation predicates.

**Owner evidence:** approved policy, eligibility/progress schema, clock source, observation window/targets if any, request event ledger.  
**Independent verification:** rebuild cohort/age/progress, recalculate denominator, prove ACK/dequeue-only trace does not pass.

- **Mandatory contract:** cohort, eligibility, clock, progress event, accounting, starvation and assumptions.
- **Evidence-only:** actual event ledger and independent metric calculation.
- **Closure:** independent reproduction under owner-approved assumptions.
- **NO-GO:** no liveness/fairness claim until measurable contract exists.

## 13. F11 — P2 — Scalar oracle and finding-to-evidence traceability

**H3 anchors:** review §3 F11, §4 F11, §5 item 11, H3-R4-I11, A41.  
**R4 anchors recorded in the review:** §§12.1–12.5, lines 609–740; §14 item 19.

### 13.1 Gap retained

R4 supplies a state-vector/invariant/schedule outline but not a complete typed state/event model, deterministic transition/guard semantics, durable fault cut points, receipt rules or assertion-bearing finding traceability.

### 13.2 Proposed normative contract

> The formal correctness oracle MUST be an independently specified transition system over a typed state schema and command/event alphabet. It MUST define initial state, preconditions, transition function, guard evaluation order, durable-write boundaries, fault/replay model, owner receipt acceptance, terminal predicates and expected result for every schedule.
>
> Every finding MUST have a traceability path:
>
> `Finding → typed field/state edge/guard → invariant → schedule and event sequence → expected result → owner evidence → independent verifier → pass predicate`.
>
> A schedule MUST assert the exact invariant it claims to cover. A schedule name, scenario paragraph or state list without an assertion is not coverage. Every edge used by a closure predicate is represented in the oracle or explicitly assigned an external mandatory evidence source.
>
> Faults MUST be injectable before/after each declared durable-write cut. Deterministic events have one defined transition. Nondeterministic events MUST enumerate allowed branches and demonstrate safety across all branches.
>
> DESIGN_ONLY, IMPLEMENTED, EXECUTED and VERIFIED are separate states. Design-only schedules MUST NOT be counted as test coverage or proof evidence.

### 13.3 Typed schema proposal

| Type | Required fields | Purpose |
|---|---|---|
| ScalarOracleSchemaV1 | oracle_version, state_schema_version, event_schema_version, transition_registry_digest | Pins model |
| ScalarInitialStateV1 | typed_state_fields, owner_refs, generation_refs, receipt_frontier, preconditions | Initial state |
| ScalarCommandEventV1 | event_id, event_type, typed_payload, attempt_ref, causal_order | Event alphabet |
| ScalarTransitionRuleV1 | source_state, event_type, guard_id/order, target_state, state_effects, receipt_effects | Transition |
| ScalarFaultCutV1 | durable_boundary_id, before/after, crash_effect, recovery_events | Crash point |
| ScalarInvariantAssertionV1 | invariant_id, state_predicate, transition_predicate, failure_result | Assertion |
| FindingTraceabilityEdgeV1 | finding_id, field/edge_ref, invariant_id, schedule_id, expected_result, owner_evidence_ref, verifier_predicate_ref | Mapping |
| ScalarScheduleV1 | schedule_id, fixture_version/digest, initial_state_ref, ordered_events, fault_cuts, expected_trace/result | Scenario |
| ScalarOracleResultV1 | schedule_ref, oracle_version, state_trace, assertion_results, run_status, exit_status | Run result |
| EvidenceStatusV1 | DESIGN_ONLY / IMPLEMENTED / EXECUTED / VERIFIED | Evidence maturity |

No executable oracle or fixtures are created by this task. Actual registry IDs, event semantics, fault model and fixture seeds remain contract decisions; none are invented here.

### 13.4 State/transition table

| Phase | Required definition | Result |
|---|---|---|
| MODEL_PINNED | exact schema/event/transition registry | Oracle may initialize |
| INITIALIZED | typed state and preconditions valid | Initial state fixed |
| EVENT_RECEIVED | event identity/payload valid | Evaluate guards |
| GUARDS_EVALUATED | fixed declared order | one legal transition, rejection or enumerated branch |
| TRANSITION_COMMITTED | state effects deterministic | Record new state/causal edge |
| DURABLE_CUT | crash before/after named boundary | Declared recovery state |
| RESTARTED | replay/recovery events applied | No unrecorded mutation |
| RECEIPT_ACCEPTED | exact owner receipt identity/digest valid | Matching state only |
| ASSERTED | invariant predicates evaluated | PASS/FAIL/UNKNOWN per assertion |
| VERIFIED | independent reconstruction completed | VERIFIED evidence status only after independent result |

**Linearization point:** a model transition commits after its guards are evaluated in the declared order. Durable-write before/after cut points are explicit events; no unsequenced event is a valid transition.

### 13.5 Invariant, schedule and oracle

**H3-R4-I11:** every finding has exact invariant, schedule, command sequence, expected state and independent pass predicate in the traceability map.

Subproperties: mapping completeness; assertion-bearing schedules; total transition/guard coverage; every durable cut defined; DESIGN_ONLY distinct from execution; independent reproduction.

**H3-R4-A41 (DESIGN ONLY / NOT RUN):** remove/weaken one transition guard or remove an owner receipt while leaving invariant labels/schedule names. Expected: mapping identifies the exact finding/invariant/schedule/assertion edge and the oracle predicts the violated state/result.

### 13.6 Oracle requirements

- typed state and event schema;
- initial-state/precondition format;
- deterministic transition/guard order;
- explicit nondeterministic branch set where applicable;
- exact durable crash cuts;
- receipt acceptance/replay/conflict rules;
- expected intermediate/terminal states;
- assertion for every invariant;
- F01–F11 traceability;
- fixture version/hash/seed specification for later authorized runs;
- separate evidence maturity states.

**Owner evidence:** approved state/event/guard registry, owner receipt definitions, durable boundary list, contract/fixture versions and terminal predicates.

**Independent verification:** independently reconstruct model, audit every finding-to-assertion edge, mutate a guard/receipt and prove that coverage identifies the missing edge. Design-only schedules must never appear as executed coverage.

- **Mandatory contract:** typed model, initial state, transition/guard/fault semantics, receipt rules, assertions, traceability and evidence status semantics.
- **Evidence-only:** fixture hashes, executed commands/toolchain/exit status, actual result trace and independent verifier output.
- **Closure:** complete mapping and independent reproduction; later execution only under separate authorization.
- **NO-GO:** missing edge/receipt/guard → OPEN / NO EXECUTABLE-ORACLE CLAIM.

---

## 14. Integrated F01–F11 closure registry

| Finding | Severity | Required contract delta | Invariant | Preserved schedule | Current state |
|---|---:|---|---|---|---|
| F01 | P1 | Canonical codec registry, bytes, tags, sort and digest | H3-R4-I01 | A31 | OPEN |
| F02 | P1 | Authoritative root, complete enumeration and witness | H3-R4-I02 | A32 | OPEN |
| F03 | P1 | Complete owner vector and mixed terminal mapping | H3-R4-I03 | A33 | OPEN |
| F04 | P1 | Composite egress and crash-cut machine | H3-R4-I04 | A34 | OPEN |
| F05 | P1 | Pinned hit/compare-and-use linearization | H3-R4-I05 | A35 | OPEN |
| F06 | P1 | Total restore/rollback transitions and sole serving gate | H3-R4-I06 | A36 | OPEN |
| F07 | P2 | Per-axis partial order/join/product algebra | H3-R4-I07 | A37 | OPEN |
| F08 | P2 | Disjoint capacity partition and lifecycle ledger | H3-R4-I08 | A38 | OPEN |
| F09 | P2 | Conservative Top-K bounds/frontier/CompletionProof | H3-R4-I09 | A39 | OPEN |
| F10 | P2 | Versioned eligibility/progress/fairness cohort | H3-R4-I10 | A40 | OPEN |
| F11 | P2 | Typed scalar model and assertion-bearing traceability | H3-R4-I11 | A41 | OPEN |

### 14.1 Cross-finding dependencies that must not be collapsed

- F01/F02: canonical attempt identity does not prove candidate-universe completeness.
- F01/F03/F04: same-attempt binding does not prove settlement-vector completeness or durable egress ordering.
- F04/F08: possible escape and owner retention must reconcile with allocation conservation.
- F05/F06: cache hit pin and restore generation/pin lifetimes require explicit separate ownership/use predicates.
- F06/F08: rollback cannot erase outstanding charge or pin obligations.
- F07/F09: ranking cannot bypass taint/provenance restrictions.
- F09/F11: a schedule name is not proof of upper-bound correctness.
- F10/F11: a fairness label is not evidence of useful service progress.
- F03/F11 and F04/F11: every aggregate/cut must map to an assertion-bearing schedule and expected result.

No H1/H2 conclusions are used or incorporated here.

## 15. Mandatory contract changes vs evidence-only requirements

| Finding | Mandatory contract | Evidence-only |
|---|---|---|
| F01 | Field registry, wire grammar, tags, ranges, sort, digest and rejection | Approved registry, vectors and independent byte recomputation |
| F02 | Immutable root/epoch, page chain/end proof, classifications and invalidation | Registry pages/receipts and independent universe reconstruction |
| F03 | Owner vector, complete-set predicate, aggregate/mixed terminal, replay/conflict/late rules | Owner receipts, attempt ledger and independent vector |
| F04 | Composite permit/capacity/effect/intent/ticket states, cut table and guards | Owner records, ticket/dispatch chronology and sink receipts |
| F05 | Pin/compare-and-use, invalidation order, protected-use lifetime/drain | Tokens, pin/invalidation/use/release records and independent race |
| F06 | Total state/event/guard table, serving classification, publication fence and composition | Inventory/replay/owner/publication/rollback receipts |
| F07 | Axis domains/orders/joins and conflict/unknown algebra | Approved registries and independent join vectors |
| F08 | Partition, lifecycle ledger, shared refs, transitions and units | Allocation/quantity receipts and independent reconciliation |
| F09 | Candidate universe, bounds, tie/overflow, lineage and completion predicate | Profile/frontier/lineage receipts and independent recomputation |
| F10 | Eligibility, age, useful progress, denominator and starvation rules | Request event ledger, approved targets and independent metric |
| F11 | Typed model/events, guard/fault semantics, assertions and traceability | Fixture hashes, actual execution records and independent verifier |

Evidence cannot repair an absent normative rule. A normative rule does not prove implementation conformance. Both columns are required before closure.

## 16. Global scalar-oracle requirements

This is a required future contract outline, not a runnable implementation or authorization to create fixtures now.

The oracle MUST define:
- typed state schema and initial preconditions;
- command/event alphabet and causal order;
- deterministic transition/guard order or enumerated nondeterministic branches;
- durable-write before/after crash cuts;
- owner receipt validation, replay and conflict behavior;
- exact invariants and assertion predicates;
- one traceability edge for each finding/schedule/expected result;
- distinct DESIGN_ONLY / IMPLEMENTED / EXECUTED / VERIFIED status.

Every F01–F11 mapping must bind: finding → field/edge/guard → invariant → schedule/event sequence → expected result → owner evidence → independent verifier → pass predicate. A missing guard or receipt must break a traceability edge and cause failure/UNKNOWN, not remain apparently covered by a label.

No event list in this proposal asserts that a production API exists or authorizes its execution.

## 17. Preserved schedule inventory

All eleven schedule IDs are retained exactly and remain DESIGN ONLY / NOT RUN.

| Schedule | Finding | Core adversarial order | Expected result |
|---|---|---|---|
| H3-R4-A31 | F01 | reorder equivalent encodings; mutate IDs/tags/lengths/duplicates/overflow | identical valid bytes; reject malformed |
| H3-R4-A32 | F02 | truncate/fork pages or stale registry snapshot | reject completeness |
| H3-R4-A33 | F03 | mix owner terminal results, late/duplicate/conflicting receipt | immutable vector or RECONCILING |
| H3-R4-A34 | F04 | crash after each permit/capacity/intent/ticket write | same-attempt reconcile; no unsafe send/release |
| H3-R4-A35 | F05 | validate cache hit; invalidate before use; resume | reject or prove prior exact pin |
| H3-R4-A36 | F06 | fail/late receipt in each restore phase | non-serving failure; one serving fence |
| H3-R4-A37 | F07 | joins in varied order with unknown/conflict | deterministic fail-closed result |
| H3-R4-A38 | F08 | split/merge shared/exclusive allocation; out-of-order close | exact conservation; no premature release |
| H3-R4-A39 | F09 | unvisited bound equals/exceeds Kth score | no COMPLETE before frontier closed |
| H3-R4-A40 | F10 | sustained high-priority traffic and eligible lower-priority request | starvation predicate detects no progress |
| H3-R4-A41 | F11 | remove guard/receipt while labels remain | exact traceability edge reports missing assertion |

No additional schedule is created by this task.

## 18. Closure protocol and NO-GO conditions

A later exact-revision closure packet must include:
1. immutable successor hash/version and clause anchors;
2. normative contract delta for the finding;
3. typed invariant/guard/transition predicates;
4. reachability and late/duplicate/conflict behavior;
5. counterexample schedule and expected result;
6. scalar oracle version and assertions;
7. owner evidence;
8. independent verifier evidence;
9. exact traceability;
10. residual unknowns and conservative fallback.

Findings remain OPEN / MODIFY / WITHHOLD if:
- any state has missing transitions/guards;
- any field, comparator, unit, threshold or owner identity is implicit;
- completeness is self-asserted by the component whose input set is under review;
- receipt is missing, stale, conflicting or unbound to attempt;
- crash boundary has no recovery state;
- cache validation is not protected through use;
- restore can serve with unresolved inventory/replay/charge/effect;
- unknown/conflicting taint becomes permissive;
- allocation is counted twice or omitted;
- WMA COMPLETE has an unknown/competitive frontier;
- liveness is claimed without cohort/progress predicate;
- oracle omits an edge/schedule assertion;
- verifier relies solely on author summary;
- evidence belongs to a different source hash.

---

## 19. Final disposition and non-claims

- This proposal is derived solely from the two exact H3 input artifacts in §1.
- It covers exactly F01–F11; no finding is added or removed.
- P0=0 / P1=6 / P2=5 / P3=0 are preserved; all findings remain OPEN.
- Recommendation remains MODIFY / WITHHOLD NORMATIVE FREEZE.
- H3-R4-A31 through H3-R4-A41 remain DESIGN ONLY / NOT RUN.
- No integrated R4 draft, H1/H2 report/matrix/R5 proposal, H0 synthesis or Crosswalk R2 D2 material was read.
- No code, schema, DDL/SQL, database, test, fixture, model-check, proof, build, benchmark, runtime, host/VM, network, restore, deployment, service or indexing action was performed.
- No owner/security signoff, technical closure, architecture adoption, normative freeze, implementation authority or Gate 3 pass is claimed.
- Gate 3 remains NOT PASSED; Stage B remains NOT STARTED / NO-GO; target remains NOT QUALIFIED; Stage C remains EXCLUDED.
- Owners, issuers, units, limits, clocks, numeric budgets and physical boundaries not supplied by the sole inputs remain UNKNOWN.
- H0 retains sole authority for final technical disposition.

**H3 recommendation:** use these F01–F11 clauses as the formal-correctness proposal input to H0's later R5 synthesis. Do not close any finding on the basis of this proposal alone.





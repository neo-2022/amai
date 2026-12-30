# Graph Core + Memory/WMA — R8 Formal Correction Delta (Proposal)

**Artifact:** `AMAI-GRAPH-MEMORY-WMA-R8-FORMAL-CORRECTION-DELTA`  
**Date:** 2026-12-16  
**Parent task:** `AMAI-20261111-8091f46a`  
**Base artifact:** `89_GRAPH_CORE_MEMORY_WMA_RESOURCE_ATTRIBUTION_SUCCESSOR_R8_DRAFT_20261216.md`  
**Base SHA-256:** `9ca9a7dc60a4dabad77abd070e104a78fbf585f25dcc6c8579fe3fe734ea7b6b`  
**Evidence class:** H0 synthesis of H3 formal, H1 security and H2 SRE supplied-text challenges  
**Status:** `PROPOSED ADDITIVE CLARIFICATION / NOT ACCEPTED / NOT ADOPTED / NOT FROZEN`

> This is a separate immutable proposal in an isolated managed worktree. It does not modify or replace the canonical R8 base file. The base R8 remains at the canonical product path and retains its exact hash above. This delta is not a source audit, not a test result, not a public state/API proposal and not an implementation GO.

## 1. Why this delta exists

H3 reviewed only H0's summary of R8, not the exact artifact. H1 also reviewed only the R8 summary. Both identified security-critical boundaries that need stronger wording before the draft is suitable for exact-artifact review. This delta consolidates those clarifications so the specialist team can challenge them together.

The H3 formal challenges are messages `3830aedc-ff9b-4ef8-b5d6-6e3ba1bd674b` and `e514fa84-f6fe-40fe-b893-f5b1d15c5637` (supplied-text reviews, not independent path/hash verification or sign-off). H1 security challenges are messages `44d9b738-824f-43ca-8398-d8abe9c2adf4`, `7593e56c-e74c-4a28-95af-3c194862bae7` and `faf1d787-3e05-4f0e-b877-a42716061e61` (supplied-text reviews only). H2 SRE challenge is message `6940e7e7-e3cd-4015-b46d-e85f43770968` (supplied-text review only). None of the three specialists opened or independently hashed the named proposal path for these reviews. H0 has acknowledged each as Stage-A advisory input.

## 2. F1 configuration revision must not erase live allocation obligations

F1 configuration/admission state and the physical R allocation-ticket inventory are distinct authorities.

The zero-configuration operation may atomically:
- publish the empty F1 configuration/admission registry for future covered allocations;
- deny new allocations covered by that zero configuration; and
- advance the checked F1 configuration revision so every older positive candidate is fenced at final compare/commit.

The meaning of `ledger_records` must be explicit before implementation. Setting `ledger_records = 0` is safe only when this field counts F1 configuration/admission records. It must not delete or reset:
- committed physical R tickets;
- resident or pinned allocation incarnations;
- ChargedSegment owners;
- Q current/refund attribution;
- release/refund obligations; or
- unresolved in-flight positive reservations.

Any older positive reservation token must fail its final configuration-revision fence or be reconciled using its own exact idempotency identity. An unresolved token cannot simply disappear when the configuration registry is emptied. Zero-config publication and positive-candidate final commit must serialize in the same authoritative F1 configuration-revision domain; neither may rely on a stale read followed by a separate unfenced publication. The revision/epoch used to fence a positive token must be non-wrapping and non-reused while any token, allocation, cleanup or refund can still refer to it; returning the configured numeric amount to an earlier value must not revive an old token. Each token is bound to the exact proposed amount, configuration revision and existing logical operation/idempotency identity. The exact source and encoding of that identity remain UNKNOWN pending source review.

The F1 commit/reconciliation contract must also specify what happens when the positive reservation, zero-config publication, and later positive configuration are separated by process crash or lost response. Recovery queries the same existing logical operation/idempotency identity and exact token/revision; it must not mint a replacement token or infer rollback from a missing response. A committed positive reservation stays represented in its R authority even if a later F1 zero configuration denies new admission. A stale/losing positive token is reconciled or cancelled exactly once; a cancellation requires proof that no downstream R reservation/allocation obligation was acquired.

If the actual implementation's `ledger_records` counts active physical tickets rather than F1 configuration records, setting it to zero while tickets remain outstanding is unsafe. The zero-config operation must then be rejected/deferred or preserve those records in the separate R authority. Whether the concrete field has this meaning is UNKNOWN until exact source/schema review. The wait/abort policy for in-flight positive reservations is also OWNER_POLICY/UNKNOWN; whichever policy is chosen must preserve and reconcile every token exactly once.

## 3. F2 shared logical budget and R failure classification

F2 `L` is a checked estimate, not a reservation. If `L` is used as a hard admission limit, its checked calculation must be a conservative upper bound for every logical structure it claims to count, not a best-effort estimate that can understate actual counted contents. The metering contract must define its unit and the exact inventory covered (records, indexes, tombstones, sealed headers, branch-DAG nodes and any metadata the cap claims to include). The upper bound must be calculated from one immutable candidate/base view with checked arithmetic; the verification inventory must be independently constructed rather than reuse the estimator's helper or cached intermediate. `L` is logical overlay accounting, not an estimate of resident bytes, RSS, cgroup occupancy or physical R. If such an upper bound cannot be established from the representation and accounting rules, hard-limit enforcement is not proven and remains UNKNOWN until the estimator is corrected or its semantics are narrowed. Two candidates on different branches may both pass preflight against the same current shared overlay-budget revision. This is safe only if final publication uses a single atomic overlay-wide compare-and-publish operation that checks:
- the exact shared overlay-budget revision/state; and
- the exact target branch parent/revision.

A branch-local revision alone cannot protect a shared overlay cap. The losing candidate is stale and must not auto-rebase.

Two different failures must not be conflated:

1. **R denial before allocation:** L preflight passed, but the physical R reservation was denied before allocation. No payload was allocated or published; the old overlay remains unchanged; return a physical-resource failure, not `DeltaOverlayBytesExceeded`.
2. **L CAS / branch-parent loss after R reservation:** physical R was reserved, then the candidate lost the final overlay-wide CAS or branch-parent check. This is a stale/concurrent-publication conflict, not an R denial. Destroy only that losing private candidate outside protected locks and reconcile its exact R ticket. The candidate must retain an authoritative cleanup/lifetime owner guard for the entire out-of-lock unwind, so another thread cannot retire/reuse its descriptor, allocation incarnation or ticket while cleanup still references it. Drop/free/refund occurs after protected locks are released, but only under this retained cleanup guard and the same operation identity. If allocation never began and affirmative evidence proves no alias/residency, cancel the unused reservation idempotently; otherwise confirm physical free before refund.

“Not published” is not proof of “never allocated”.

## 4. Allocation ticket, retirement and reader visibility

For each unique physical allocation incarnation (a=(allocation identity, incarnation)), there is exactly one global physical ticket (T_a). Concurrent creation/retry must be fenced so two requests cannot mint two authoritative tickets for the same incarnation. The allocation identity/incarnation must be issued or fenced by the existing trusted allocation authority; a caller-supplied label, reused address, raw Arc pointer or generation number alone does not establish a unique incarnation. The discriminator must not be recycled while any ticket, pin, delayed cleanup, refund or unknown outcome can still refer to it; address/identifier reuse after free must not create ABA. Metadata/Arc/generation clones that share the same exact backing retain the same ticket. A true materialized COW/copy creates a new incarnation and reserves a new ticket before residency. Tickets are never reused across incarnations.

Pin acquisition and `LIVE -> RELEASING/RETIRING` must share one authoritative linearization order:
- if a new pin wins first, retirement observes it and the allocation remains charged;
- if retirement wins first, new pins/attachments are denied;
- detach, local refcount, generation replacement or `Arc::strong_count` alone never proves global pin-zero.

### 4.1 Pending-promotion reader contract

After overlay-head CAS, a candidate may be structurally reachable while its ChargedSegment is `PUBLISHED_PENDING_PROMOTION`. The reader contract must be explicit.

**Conservative proposal:** a reader must not dereference, return or otherwise expose payload while the segment is `PUBLISHED_PENDING_PROMOTION`. It treats the segment as not-yet-usable and retries/defers until the post-lock, non-allocating promotion to `LIVE` is complete. Under this rule, reader-visible payload availability linearizes at the `LIVE` promotion, not merely at pointer replacement.

A publication/lifetime pin must be acquired **before or atomically with** the successful overlay-head CAS. A pin increment performed only after the CAS is too late: retirement/reclamation could win after the descriptor becomes structurally reachable but before the pin exists. If the head CAS loses, the unpublished candidate's pin is released only through its exact fenced candidate-abort path. If the CAS wins, the same pin is transferred/retained continuously through the post-lock promotion to `LIVE` or authoritative recovery/retirement of the same ticket and allocation incarnation. It is released only after promotion completes or after the recovery path proves the candidate is no longer reachable and its reader/descriptor guards have drained.

A crash after head CAS but before promotion must not leave a reachable, unowned pending segment: preserve the ticket and pre-acquired pin/owner record, keep readers from dereferencing it, and reconcile or roll it forward/back using the same operation identity.

The control descriptor must itself have a safe lifetime and atomic publication protocol. Readers may inspect a stable descriptor/state using the required acquire ordering, but must not dereference payload until `LIVE` is published with release ordering after payload initialization and the required accounting state. The descriptor cannot be reclaimed while any reader may hold it; its lifetime fence is separate from permission to use the payload. The implementation must provide a race-free descriptor guard acquisition/reclamation protocol: a reader either acquires a lifetime guard while the descriptor is still protected or fails/retries without dereferencing reclaimed memory. An acquire load of the state followed by a late pin is not sufficient. The concrete guard mechanism must be selected from the existing owner-approved lifecycle/R7 authority and source evidence; this delta does not invent an epoch, hazard-pointer, refcount or public descriptor state.

If promotion fails or the process crashes after head CAS, recovery must either complete the non-allocating promotion from authoritative state or move the candidate through an explicitly fenced non-readable retirement/recovery path. The head CAS is not silently described as rolled back; any compensating head change requires its own current-head publication fence. An unknown recovery outcome retains the ticket, publication pin and descriptor protection.

An alternative in which readers may use a pending-promotion object would require a separately proved contract for fully initialized immutable payload, guaranteed lifetime pin, reader semantics, crash recovery and absence of further allocation. This delta does not assume that alternative. Either route must preserve existing authorization/scope checks; pending promotion never creates a new read authority.

## 5. Physical free proof and R outcome-unknown

`FREED_PENDING_REFUND` may be entered only after authoritative evidence confirms physical destruction of the complete payload allocation incarnation.

The following do **not** prove physical free by themselves:
- a Drop/deallocation attempt;
- disappearance of a logical record;
- generation replacement;
- local reference-count change; or
- an intended cleanup action whose result is unknown.

If free is not confirmed, the corresponding amount remains in `R_outcome_unknown`; it is not classified as freed and is not reusable. If an allocation is only partially released, its still-live and unknown physical portions remain charged and must not be mislabeled as fully freed. Any affirmative free evidence must bind to the exact allocation incarnation, ticket, freed amount/component and existing free/refund operation identity; it cannot be replayed against a later incarnation. The receipt must prove release at the exact resource boundary measured by R (for example, return to an owner-approved allocator/pool versus OS page reclamation); these events are not interchangeable. Do not claim RSS/cgroup reduction unless that is the R contract's measured boundary. The exact free evidence/receipt source and crash-recovery inventory are UNKNOWN until tied to an existing owner-approved R7/resource authority. If payload and control block are distinct physical allocations within the owner-approved R boundary, each component must be independently accounted and released; freeing the payload does not prove that a separately charged control block is gone.

After confirmed free:
- resident bytes for the freed payload are zero;
- `R_phys` for that allocation incarnation is zero;
- its single ticket may remain held in pending refund settlement; and
- `Q_refund` may remain pending under the owner-selected liability release boundary.

A refund failure or lost acknowledgement is reconciled against the same ticket, allocation incarnation and refund operation identity. It never creates a second refund.

## 6. Five-measure conservation without double counting

Keep these dimensions separate:
1. resident payload bytes;
2. physical occupancy `R_phys`;
3. governor ticket/settlement hold `R_hold`;
4. tenant attribution `Q_current / Q_refund`; and
5. owner-authorized reusable admission `R_reusable`.

The proposed R admission partition is per ticket and amount. Here `R_unavailable` means **admission capacity held/excluded from reuse** in the owner-selected R resource unit; it is not resident bytes, actual physical occupancy or `R_phys`:

`R_unavailable = R_live_occupancy + R_pre_reserved_not_resident + R_freed_pending_refund + R_outcome_unknown`.

These buckets are mutually exclusive. Every ticket amount is in exactly one bucket at any time. `R_hold` describes the settlement state of the same ticket; it is not a second amount to add alongside `R_freed_pending_refund`. `Q_current/Q_refund` is beneficiary attribution, not an extra physical-R amount. The resident/physical observation, admission-held amount, settlement state and Q liability must never be summed together as though they shared one unit. Their exact units and conversions remain owner-defined.

After confirmed free, one amount moves from live occupancy to pending refund:
- `R_phys = 0` for the freed payload;
- resident payload bytes = 0;
- the ticket remains in exactly one `R_freed_pending_refund` bucket while settlement is pending.

If free is unknown, the amount remains in `R_outcome_unknown`, not `R_freed_pending_refund`. Partial free must partition exact amounts without omission or double counting. R7-compatible owner receipt semantics must determine when `R_reusable` actually increases; physical free alone does not grant speculative headroom.

The exact R units, admission ceiling, pending-refund reuse boundary and Q headroom release boundary remain OWNER_POLICY/UNKNOWN. No formula in this delta chooses those values.

### 6.1 Internal ChargedSegment-to-admission-bucket mapping (proposal)

The following is an internal accounting map, not a new public lifecycle or R7 state vocabulary. It applies per exact physical allocation component and amount in the owner-approved R coverage boundary. If one logical payload and one control block are distinct physical allocations, each component has its own exact allocation incarnation/ticket identity; if the existing R7 authority represents them under one ticket, the ticket must retain an exact component inventory and partial-release amounts. No component is omitted or counted twice.

| Internal ChargedSegment / outcome | Reader payload use | Physical observation | Exactly one admission-held bucket for each covered amount | Exit/reuse condition |
|---|---|---|---|---|
| `RESERVED_UNPUBLISHED`, allocation not yet begun | Not visible | Resident bytes = 0; `R_phys = 0` | `R_pre_reserved_not_resident` | Exact unused reservation may be cancelled idempotently only with affirmative proof allocation/aliasing/residency never began. |
| `RESERVED_UNPUBLISHED`, allocation may have begun but result is uncertain | Not visible | Physical occupancy unknown | `R_outcome_unknown` | Reconcile same incarnation/ticket/operation; no cancellation or reuse on timeout/missing response. |
| `PUBLISHED_PENDING_PROMOTION` | Not dereferenceable/returnable; descriptor may be inspected only under its independent lifetime guard | Candidate payload is allocated/resident if it has reached this state | `R_live_occupancy` | Retain ticket and pre-acquired publication pin until `LIVE` promotion or authoritative non-readable recovery/retirement plus free proof. |
| `LIVE` | Permitted only under existing reader/scope authorization | Payload/component physically live | `R_live_occupancy` | Pin/retirement fence first; logical detach alone does not move the amount. |
| `RELEASING` / `RETIRING`, free not confirmed | New pins denied if retirement wins; existing readers/pins drain under existing lifetime authority | Still resident or not yet proved gone | `R_live_occupancy` for known-live amount; `R_outcome_unknown` for uncertain amount | Complete authoritative pin/reference drain and exact physical-free evidence for each component. |
| `FREED_PENDING_REFUND` | Not resident/usable | Confirmed physical free for the exact component; `R_phys = 0` for that component | `R_freed_pending_refund` | Same-ticket refund/settlement receipt from existing R7 authority; admission reuse only if that receipt/policy authorizes it. |
| `REFUNDED` / owner-settled terminal | Not resident/usable | Physical free already proved | No `R_unavailable` amount only after the existing R7 owner receipt establishes the corresponding capacity is reusable; otherwise preserve the owner-defined hold | No new capacity is inferred from this label alone; exact mapping to R7 terminal evidence is required. |
| Any phase with ambiguous commit/free/refund/recovery result | Not visible unless prior committed LIVE state remains independently current | Do not infer residency or free from missing response | `R_outcome_unknown` for the affected amount, replacing rather than supplementing its prior bucket | Query/reconcile the same operation/incarnation/ticket/receipt identity; do not mint or refund a second time. |

For partial release of a covered amount `A`, split the exact amount into `A_live + A_freed_pending_refund + A_outcome_unknown = A`; every subamount appears in exactly one bucket. The partition is maintained separately for each physical component and is reconstructed after restart from the existing owner-approved R7 evidence. `R_hold` is a settlement description of the same ticket/bucket, not another additive amount. `Q_current/Q_refund` is not part of this R sum.

This mapping is deliberately conditional: the actual R7 fields, receipt boundary and terminal state mapping have not been opened/verified in this review. If the existing R7 authority cannot represent one of these internal distinctions or supply the required evidence, the design must remain unadopted; do not create a parallel public state to fill the gap.

## 7. Q_t merge/split conservation and security boundary

Q remains a beneficiary-liability projection, not an ACL or tenant issuer. `B` must come from trusted existing authority; a caller cannot self-assign B or choose shared/system/escrow as a free fallback. Changes to `S` actor, credentials, aliases, role `H`, session `U` or project `P` do not independently mint/reset beneficiary identity.

For merge:
- aliases resolving to the same liability slice for the same allocation incarnation are canonicalized and deduplicated;
- independently evidenced, genuinely distinct beneficiary slices may be combined only under the owner-authorized merge rule; and
- one physical allocation incarnation retains exactly one global ticket.

For split:
- the full parent share is never cloned into every child;
- if a future owner-selected policy uses a proportional vector and compatible units, require checked deterministic arithmetic and `sum(child shares) + bounded escrow = parent share` exactly;
- residual/rounding assignment must be deterministic and owner-authorized; and
- where provenance or weights are unresolved, retain the unresolved portion in bounded escrow rather than silently assigning it or releasing it.

Every merge/split Q transition must capture the exact current beneficiary-mapping epoch `E` and Q-vector version `V`, then commit the whole resulting vector atomically only if both still match. Sequential independent checks are insufficient. Both `E` and `V` must be monotonic/non-reused while any operation, retry, refund, deferred settlement or recovery record can refer to their prior values. A rollback restores content through a new version; it must not restore an old E/V number. A stale `E` or `V` loses without partially moving shares. Retries/replay reconcile under the same existing R6 `OperationBindingV1` logical operation identity/generation and its established idempotency semantics; a retry cannot add or release a slice twice. No new public schema or identity field is introduced here.

The exact meaning/units of Q, owner-transfer authority, canonical beneficiary mapping, shared/system pool policy and escrow ceiling remain OWNER_POLICY/UNKNOWN. Q never grants access; existing R6/GTEA authorization remains authoritative.

## 8. R7 compatibility guard

R8 internal refinements must not introduce a parallel public `OwnerDisposition`, `CapacityAllocationState`, resource-dimension or identity authority. Internal F1/F2/ChargedSegment/Q details must bind to existing R6/R7 authorities.

No field-level mapping or exact transition compatibility with R7 is claimed from section headings or a summary. Before adoption, a reviewer must directly inspect the exact R7 schema/transition definitions and produce an explicit mapping from internal evidence/transitions to the existing owner/capacity state vocabulary. If this mapping cannot be proven, retain the R8 refinements as internal draft requirements and do not invent public states.

## 8.1 Cross-domain commit and recovery trace (internal requirement)

F1 configuration, F2 logical publication, physical R ticketing, ChargedSegment lifetime and Q attribution are distinct authority domains. This proposal does **not** assume they share one database transaction or one linearization point. Per-domain idempotency alone is insufficient if a crash can leave an orphaned ticket, a structurally published descriptor without recoverable ownership, or a Q vector advanced independently of its triggering allocation/release.

Before adoption, the implementation must map the following evidence to existing R6/R7 operation bindings, owner records, receipts and current-head revisions. The table is a reconciliation contract, not a new public state machine or a mandate for a new schema.

| Boundary | Required precondition / irreversible event | Evidence that makes the event authoritative | Recovery after timeout, crash or lost response |
|---|---|---|---|
| F1 positive reservation / zero-config publication | Exact current non-reused F1 revision; positive token bound to amount and existing logical operation identity | Existing F1 owner record/receipt plus revision-fenced commit result | Read the same token/revision/operation. Do not mint a replacement token. If zero won, stale positive commit cannot revive; reconcile any earlier R obligation. |
| F2 candidate preparation | One immutable base/overlay-budget revision and exact branch parent captured; checked conservative L upper bound | Candidate's pinned base identity and independently verified inventory/estimate | Discard/rebuild only as a new candidate after proving the old candidate has no R allocation/pin obligation. Never auto-rebase a stale candidate. |
| Physical R reservation | Unique non-reusable allocation incarnation and one ticket T_a reserved before allocation/residency | Existing R7-compatible ticket/reservation receipt bound to incarnation, amount/component and operation identity | Query that same incarnation/ticket. Unknown reservation stays held/unknown; never mint a second ticket because the first response was lost. |
| Payload allocation / candidate ownership | Candidate is private; all covered physical components have exact identities/amounts; cleanup owner exists | Existing allocation inventory/owner evidence for the exact incarnation and components | If allocation may have begun, keep the amount unavailable and reconcile the same owner/ticket. “Not published” or missing local result is not proof allocation never began. |
| Q attribution when applicable | Trusted B mapping and exact current E/V captured under existing R6 binding | Existing authoritative Q-vector/mapping receipt or proven same-transaction commit | Read the same OperationBinding identity and exact E/V. Do not replay a share transfer or release a slice twice. If Q authority is separate, no LIVE reader exposure until required Q commit is authoritatively known. |
| Publication preparation | Publication/descriptor lifetime pin acquired **before or atomically with** the head CAS; R ticket and required Q authority are current | Existing pin/owner record plus exact candidate identity and publication attempt evidence | A pre-CAS loss releases only the losing candidate's pin/owner through its fenced abort path. An ambiguous CAS is resolved by reading the same head and operation identity, not by resubmitting a new logical operation. |
| Overlay-head compare-and-publish | One atomic fence checks shared L revision, exact branch parent/revision and current head; no sequential check gap | The authoritative new head containing the same candidate/operation identity, or an authoritative stale-CAS result | If head outcome is unknown, inspect that exact head and operation. Same candidate present means continue its promotion/recovery; absent means reconcile its own ticket/cleanup. Do not create a replacement candidate/ticket until outcome is known. |
| PENDING → LIVE promotion | Payload initialized, R ticket and required Q evidence current, publication pin/descriptor guard retained | Release-published LIVE state and the existing owner/lifecycle evidence | Reader cannot use payload before LIVE. After crash, recover the same reachable descriptor under the retained pin; either complete the non-allocating promotion or use a separately fenced non-readable retirement path. |
| Retirement / physical free | Retirement wins against new pins; all existing reader/descriptor and allocation pins drain | Existing R7-compatible free evidence for every covered component at the exact R resource boundary | Unknown or partial free remains in the corresponding live/unknown amounts. Drop attempt or local refcount change cannot settle the ticket. |
| Refund / reusable admission | Complete free evidence and exact owner-selected R7 settlement/reuse preconditions | Same-ticket, same-incarnation, same-operation refund/settlement receipt | Reconcile the same receipt/idempotency identity. Duplicate ACK is a no-op; lost ACK is unknown, not a second credit. Q_refund has its own E/V/OperationBinding fence. |

If all authorities share one transaction, the implementation may prove these required bindings inside that transaction. If they are separate stores/services, the design must show the already-authorized durable receipts and idempotent recovery protocol that correlate their outcomes. In that case the reader-visible promotion barrier remains closed until every required authority outcome is known. An ambiguous commit, unavailable authority or missing receipt leaves the object non-readable and the corresponding R/Q obligations represented; no timeout converts UNKNOWN into failure, free, rollback or reusable capacity.

A compensating action (including head removal, Q reversal, reservation cancellation or refund) is a new fenced transition under the same logical operation/recovery lineage and current authority revisions. It cannot erase history or restore an old revision/epoch value. The exact durable mechanism and existing evidence fields remain UNKNOWN until exact R6/R7 schema/source review; no cross-domain atomicity, exactly-once effect or recovery capability is claimed by this proposal.

## 9. Minimum proposed schedules — existing O32/O38 only

All schedules below are proposals and **NOT RUN**. They introduce no new public oracle IDs.

### O32
- F1 zero-config races a positive reservation/commit, followed by a later positive configuration with the same numeric amount: stale token cannot ABA-commit; committed R tickets and Q/refund obligations remain represented; retries reconcile once under the original operation identity.
- Two branches pass L preflight against one shared budget revision: exactly one atomic overlay-wide compare-and-publish operation checks both the shared L revision and target branch parent/revision and wins; the loser does not auto-rebase. The two comparisons are not performed as sequential independent checks. Independently compare the checked L result with the canonical inventory of every counted logical structure to prove it is not an underestimate.
- Concurrent creation/retry for one allocation incarnation cannot mint duplicate (T_a); metadata clone shares, true COW gets a new ticket; reused address/label/Arc pointer/generation after free cannot impersonate the prior incarnation.
- Attach/pin races retirement and last-unpin/free: exactly one linearization outcome; no new pin crosses retirement.
- Publication pin vs head CAS: race pre-acquisition/atomic transfer of the publication pin against retirement and competing head publication. Assert that a candidate cannot become structurally reachable unless its pin/owner record is already held; a losing CAS releases only its own candidate guard through fenced cleanup.
- Descriptor guard vs reclamation: race a reader loading/guarding the descriptor against last-reader release and retirement. Assert the reader either obtains the existing-authority lifetime guard before reclamation or fails/retries without dereferencing descriptor memory; state inspection itself must not use a reclaimed pointer.
- Reader-vs-promotion: barrier the overlay-head CAS, `PUBLISHED_PENDING_PROMOTION`, the `LIVE` release/acquire publication and concurrent retirement. Assert that readers cannot dereference/return pending payload, cannot report a false logical absence or mixed revision, cannot access an uninitialized descriptor, and cannot outlive the pre-acquired publication/descriptor lifecycle pin; inject promotion failure and crash-after-CAS recovery.
- Cross-domain crash/replay: inject lost response/crash after each F1 token, R reservation, payload allocation, Q E/V commit, overlay-head CAS, LIVE promotion, physical free and refund receipt boundary. Restart reconciliation must find the same operation identity/incarnation/ticket/head/Q vector and neither mint, publish, reverse nor refund a second time.
- Crash/failure at reserve, overlay CAS, pending promotion, Drop, physical free, state persistence and refund receipt: same identities reconcile without duplicate charge/refund.
- Merge alias-dedup versus distinct-slice addition; stale/non-reused E/V write loses atomically; rollback uses a new version; the full resulting vector commits once under the same logical operation identity; replay does not add liability twice or partially move a slice.
- Split with checked integer weights, deterministic residual and bounded escrow: children plus escrow equal parent exactly; no child gets a cloned full vector; stale E/V and replay have the same all-or-nothing behavior; prior E/V cannot be revived after rollback or restore.
- Combined F2/Q/R COW path: L-pass/R-deny is physical denial without old-overlay mutation; later L-CAS loss is a stale conflict and its exact R ticket is reconciled.
- Physical free delayed/ambiguous: amount remains outcome-unknown/unavailable; no refund/reuse until authoritative evidence.
- Partial physical release: for one ticket amount `A`, partition exact subamounts into `A_live + A_freed_pending_refund + A_outcome_unknown = A`; each subamount occurs in exactly one bucket. Retries/recovery preserve this equality and never count `R_hold` as a second additive amount. Separately allocated payload/control-block components are not silently omitted or counted twice.
- Barrier schedule: place deterministic barriers after L preflight, after R reserve, after payload allocation, after Q E/V read but before its atomic CAS, after publication-pin acquisition but before head CAS, after overlay-head CAS, before LIVE promotion, during descriptor guard acquisition/reclaim, after physical free but before refund receipt, and during recovery. At each barrier assert operation identity, ticket/incarnation, pin/descriptor lifetime, head revision, Q E/V and mutually-exclusive per-component admission-held R-bucket conservation.

### O38
- **Fixed-admission exact-content plane:** hold admitted source set/cut fixed and vary hidden foreign content/topology; compare exact response/content/structure surface required by existing O38.
- **Admission/resource side-effect plane:** hold requester/beneficiary/scope/data fixed; vary hidden foreign R/pin/pending-refund/shared-pool pressure and allow admission result to vary. Check that visible outputs do not become an oracle for foreign identity, tenant count/topology, allocation map, exact occupancy or pin state.

The O38 review must record the complete caller-visible surface: admission category, external status/error class and subcode, error text/detail, Retry-After, response shape, receipt/cursor/witness metadata, diagnostic labels, retry cadence and timing. Exact cause distinctions (R denial versus L-CAS loss) may remain internal; any external coarsening is OWNER_POLICY, not assumed by this proposal. Admission-result variation in the second paired-world plane is itself a coarse capacity side channel and must be assessed as an observable, not described as zero leakage. An O38 result can characterize this channel, but cannot by itself decide that the observed outcome granularity is acceptable. Before any privacy acceptance claim, the product owner must explicitly select the permitted admission outcome classes and metadata/timing surface; until then the result is diagnostic only. Permitted observable classes, suppression, timing treatment and any statistical leakage budget remain owner policy. No constant-time, DP/epsilon, zero-leakage or fairness guarantee is claimed.

## 10. Review disposition and evidence limits

This delta incorporates supplied-text challenges from H3 (formal), H1 (security/privacy) and H2 (SRE/resource/recovery). These reviews did not open or independently hash the proposal path; the path/hash/line/byte metadata are H0-verified only. H0 has not applied these clarifications to canonical R8; this delta is a proposal, not proof of a modified base artifact.

The original R8 base, R5/R6/R7 parents and frozen DOD R2 / typed Graph R8 / Report R3 / permitted Crosswalk R2 sources remain unchanged. Crosswalk R2 D2 lines 201–386 remain unread/quarantined.

No source, schema, DB, build, solver, tests, VM, host or runtime operation is authorized or claimed. Gate 3 remains NO-GO; Stage B is not started/accepted; POC-1 remains STOP/NOT QUALIFIED; Stage C remains excluded.

**Disposition:** `PROPOSED ADDITIVE CORRECTION / DESIGN ONLY / TESTS NOT RUN / NOT ADOPTED`.

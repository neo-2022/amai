# H2 Resource / Consistency / SRE Review — Integrated Successor R5

**TaskCtl:** `AMAI-20261125-33deb61f`  
**Parent:** `AMAI-20261111-8091f46a`  
**Role:** H2 — data consistency, concurrency, resource accounting, performance, SRE and recovery  
**Review date:** 2026-11-27  
**Review class:** exact-hash, read-only documentary review of the sole integrated R5 input  
**Technical disposition:** **MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN**  
**Findings carried:** **P0=0 / P1=4 OPEN / P2=5 OPEN / P3=1 ADVISORY / OPEN FOR MEASUREMENT PLANNING**

---

## 1. Executive decision

The integrated R5 draft is materially stronger than a high-level architecture summary: it separates authority and resource domains, states a parent-capacity conservation identity, keeps lifecycle settlement distinct from physical capacity partition, requires DB/resource admission before DB-consuming work, gives target-side generation publication a compare-and-publish boundary, and makes retained/unknown obligations survive timeout, cancellation, quarantine and process loss. It also incorporates important H1 security/privacy clarifications and H3 formal-correctness concepts without presenting them as completed verification.

**H2 recommendation: MODIFY / WITHHOLD.** The R5 normative core is a credible candidate for the next integrated revision, but the H2 resource/SRE contract is not yet complete enough for normative freeze. Four P1 and five P2 H2 findings remain OPEN; the advisory measurement finding remains open. Two classes of work must stay separate:

1. **Contract completion:** make several resource/effect/fence/permit transitions and accounting types explicit in the normative core. Some detailed H2 proposal material is present only in Appendix B, while §8 explicitly limits the appendices to verbatim provenance that does not add authority or re-author normative clauses.
2. **Owner and independent evidence:** actual authorities, topology, units, boundaries, measurements, receipt issuers, drain inventories, fairness policy and verifier outputs remain OWNER_UNKNOWN / UNKNOWN / NOT_MEASURED. Textual inclusion cannot substitute for those records.

No implementation conformance is inferred. No test, proof, model-check, build, benchmark, DB, SQL, runtime, host, VM, network, restore, deployment, service or indexing action was performed. Every H1/H2/H3 finding remains open. H1's report-quality PASS is a documentary-integrity decision only; it is not technical acceptance of R5. Gate 3 remains NOT PASSED; Stage B remains NO-GO / NOT STARTED; the target remains NOT QUALIFIED; Stage C remains EXCLUDED.

## 2. Exact input, custody and read integrity

### 2.1 Sole input

| Field | PRE / TaskCtl pin |
|---|---|
| Exact path | `architecture-renewal/86_GRAPH_CORE_MEMORY_WMA_INTEGRATED_SUCCESSOR_R5_DRAFT_20261125.md` |
| Canonical project root | `/home/art/agent-memory-index` |
| SHA-256 | `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a` |
| Physical lines | 4,060 |
| Bytes | 383,215 |
| File type / mode | regular file / 0600 |
| Device / inode / links | 66306 / 111055841 / 1 |

PRE was collected before content review in the canonical root established by the current project Bootstrap. It matched the immutable TaskCtl source pin exactly.

### 2.2 Read sequence and POST

The sole input was read in contiguous, ordered 200-line ranges, from line 1 through line 4,060, without reading any other source file. The final range ended at line 4,060. A separate read at offset 4,061 returned an empty result, confirming empty EOF.

POST matched PRE exactly:

- SHA-256: `3d0497badb9d19bbe450ae402944cc77d194c190bf49e0d381c241fb42ecbb8a`
- physical lines: 4,060;
- bytes: 383,215;
- type/mode: regular / 0600;
- device/inode/link count: 66306 / 111055841 / 1.

No source drift was observed. The official READ lease was held for the source during the review. The input and output lease-release / ZERO_LOCK results are recorded in the final submission evidence after report readback.

### 2.3 Scope and exclusions

The primary H2 responsibility was limited to R5 §§3.1–3.3, 4.5–4.7, 4.9–4.11, 5.2, 5.4 and 6–8. The other sections and verbatim appendices were read only as context inside the one permitted R5 artifact. No external appendix source, R4 base, H1/H2/H3 source report, owner docket, code, schema, SQL, database, test, fixture, runner, proof, benchmark, build, runtime, host, VM, network, restore, deployment, service or indexing artifact was opened or used.

Crosswalk R2 D2 physical lines 201–386, and every derivative of that blocked range, were not read or used.

The workbench checkout at `/home/art/amai-workbench` does not contain this relative R5 path; the exact TaskCtl-pinned file was found in the canonical Bootstrap root above. No alternate copy or mirror was used.

## 3. Integrated resource/SRE contract assessment

### 3.1 Authority domains and admission ordering

**R5 anchors:** §§3.1–3.3, 4.5; especially §§4.5 paragraphs 1–5 and the stated DB lock/resource-admission sequence.

R5 correctly keeps PostgreSQL canonical for persisted graph/memory/task/evidence state, ExecCtl as sole task/control/lease/restore authority, Qdrant as candidate-generation only, and in-memory/derived graph projections distinct from canonical state. It also keeps WMA process-wide reservation, cache residency, process/cgroup RSS, project-wide DB/read-pressure, tenant entitlement, builder/generation fencing and individual shared bottlenecks as separate accounting/authority domains.

The GTEA / PPG / DBG split is directionally sound: tenant entitlement/service share, per-process/cgroup hard governor, and shared DB/read-pressure governor are not interchangeable. R5 correctly requires a linked sub-permit at each real shared bottleneck's actual resource-spend point and states that an API admission or policy ledger alone is not cross-process/host enforcement evidence.

The DB admission rule is also materially improved: bounded capacity is reserved before entering the DB lock/snapshot phase, then locks follow one declared total order; alternatively governor rows must participate in that same total order. R5 prohibits holding row/scope locks while waiting unboundedly for capacity and prohibits long-lived RR/MVCC snapshots across CPU-heavy compaction/hydration.

**Residual:** R5 correctly says that when builder/fence admission and DB/resource admission belong to separate authorities they must not be called atomic. However, the normative core still leaves the actual owner/authority map, exact acquire/renew/compensate states, transaction boundary and recovery barrier as future owner-defined content. The owner evidence is explicitly UNKNOWN. The separate R3/R8 H2 pre-audit in Appendix F identifies this as H2-R8R3-01 and requires a concrete authority/linearization map before any atomicity or cross-host builder-admission claim. The core text is a strong rule, not evidence that a single authority currently owns both records.

**Disposition:** P1-04 and H2 pre-audit P1-01 remain OPEN pending exact owner map, actual authority topology and independent failure/recovery evidence.

### 3.2 Capacity partition, lifecycle settlement and parent/child conservation

**R5 anchors:** §4.6.

R5 makes an important distinction between a physical capacity partition and the separate lifecycle-charge ledger. For one declared boundary and unit, it gives:

`Q_parent = Q_exclusive_children + Q_unique_shared_allocations + Q_parent_residual`

Shared/COW identities are counted once regardless of how many child references point to them. Split, merge, reserve, commit, consume, retain and release are required to preserve conservation. Separately, retained classes have individual owners, dimensions, acquire/transfer/release events, terminal receipts, verifiers and retention/replay horizons.

The rule that pins, DB sessions/snapshots/pool slots, builder reservations, active/retired generations, cache entries, WMA transient activation, hydrated payloads, serialized/queued copies, dispatch attempts, outbox events and tombstones cannot be settled by another resource's receipt is a substantial improvement. UNKNOWN and RETAINED remain charged. A pin release is not payload/queue/recipient terminality; broker ACK is not an application receipt. Coordinator terminal status is derived from the complete owner settlement vector, and mixed RELEASED/CONSUMED/RETAINED outcomes are not converted to DENIED_NO_GRANTS.

**Residual:** the normative core does not fully instantiate the H2 proposal's typed WorkBudgetVector / claim-slice lifecycle machinery: exact dimension/authority/unit/epoch binding; per-parent and per-child reservation, actual debit, residual and terminal disposition; split/merge/replay states; and a complete aggregate terminal algebra for all-granted, proven-no-grant, consumed, retained, mixed, conflicting and unknown vectors. These details are in Appendix B's proposal material, not all in the normative core. R5 §8 says the verbatim appendices are provenance only and do not add authority or convert source text into normative clauses. Appendix C also contains more formal settlement-state detail, but it is likewise a source snapshot, not independent proof or adoption.

**Disposition:** H2 P1-03 and P2-02 remain OPEN until the integrated contract explicitly defines the typed per-dimension lifecycle vector and total terminal-state mapping, and owners provide claim-slice receipts and independent conservation reconstruction.

### 3.3 Immutable publication, replay and recovery

**R5 anchors:** §4.7.

R5 correctly requires immutable derived generations built from a coherent canonical cut, resource reservation before expensive work, contiguous event-prefix and complete commit-group validation, and one target-side compare-and-publish that checks exact generation, DB/scope incarnation, schema/registry, reservation, owner and fence identity. Pre-checks are advisory. A stale builder cannot publish or release a successor's reservation.

Outbox/projection consumers are required to be idempotent per authority/partition and advance only contiguous complete commit groups. Unknown schema, malformed or unclassifiable events, conflicting identity/payload and incomplete cross-partition groups are prefix-blocking and quarantined; quarantine cannot advance the cursor. Restart discards volatile cursor/generation state, obtains a fresh coherent canonical cut and replays strictly after that cut. Old-generation terminal outcomes cannot suppress replay into a new generation.

**Assessment:** the normative design is internally coherent and conservative. It does not provide execution evidence, actual owner/partition topology or a verified cross-host compare-and-publish authority. These stay UNKNOWN and must not be promoted to deployed conformance.

### 3.4 Cache-use, egress and terminal-effect composition

**R5 anchors:** §4.8, with supporting boundaries in §§4.5–4.7 and §4.9.

R5 integrates two important protections:
- Protected cache hit validation is serialized against invalidation through a CacheHitUsePin or equivalent compare-and-use guard, bound to exact cache key/entry digest, generation/currentness token, ACL/policy/deletion frontier, consumer operation, attempt and scope. If invalidation wins, reject; if the exact pin wins, use only within that pinned scope and account consumption/release.
- Egress is a separate lifecycle: persist exact EgressIntent; consume one-use disclosure/provider-capacity permits; persist exact EgressTicket and possible-escape state before dispatch; immediately before provider/network send, revalidate current principal, scope incarnation, consumer/purpose, recipient/route, source/parent lineage, PolicyRevision, visibility, deletion frontier, permit revocation/expiry/one-use state; atomically order the final authorization against revoke/delete/quarantine and the possible-escape fence.

If a possible escape has occurred but exact terminal owner evidence is missing, R5 preserves COMMIT_UNKNOWN/POSSIBLY_ESCAPED and forbids release/replacement attempt. This incorporates the H1 cross-review's required canonical security-context binding, final disclosure/recipient boundary, non-substitution of resource/fence state for ACL, and observer privacy.

**Residual:** §4.8 does not provide a complete explicit cross-authority crash-cut/product-state table from one-use permit consumption through durable ticket creation, possible-escape fencing, send, late callback and terminal effect/charge settlement. In particular, it does not normatively spell out a same-attempt durable intermediate state equivalent to PERMIT_CONSUMED_TICKET_PENDING when permit consumption and ticket persistence are separate authorities, nor the owner reconciliation query and exact idempotency/compensation behavior at each such cut. An intent and final ticket/send ordering are necessary but should be supplemented with the explicit intermediate-state/recovery matrix before closure. Appendix B and C preserve detailed proposals, but the appendices are provenance only.

**Disposition:** H2 P1-02 remains OPEN. Owner receipts and independent crash-cut reconstruction are also absent.

### 3.5 Operational fencing, quarantine and total restore/rollback

**R5 anchors:** §4.9.

R5 correctly states that resource/fence states do not grant ACL, data-read, disclosure, trust, retention or restore permission. Every protected read/diagnostic/replay/restore/dispatch still needs a separate current principal-bound authorization and privacy-deletion check. Operator inspection needs a separate observer capability.

QUIESCED, QUIESCE_BLOCKED, QUARANTINED_NON_SERVING, DRAIN_RECONCILING, DRAINED and FENCE_UNKNOWN/SERVING_UNKNOWN attest only operational state. Quarantine is containment rather than DRAINED or resource release; unresolved charges, pins, copies and effects remain retained. DRAINED needs exact-scope/generation blocker census and terminal owner receipts. Expired/revoked/conflicting/superseded or scope/path-incomplete fence receipt means FENCE_UNKNOWN/SERVING_UNKNOWN.

The restore/rollback machine is required to be total over declared state/event/guard/outcome. All failures, timeouts, partial replay/publication, missing receipts, outstanding pins/charges/effects, cancellations, crashes/restarts and late callbacks must map to a named transition or rejection. All pre-publication failures remain non-serving; SERVING is reachable only by the guarded publication commit.

**Residual:** the main normative core does not spell out the full basis/receipt transition algebra captured in the H2 proposal's detailed DRAIN_RECONCILING appendix: immutable EntryPathBasis; genesis EffectiveBasisRevision=0 established by the exact AdmissionFenceCommit / GlobalNonServingFenceReceipt / QuarantineFenceReceipt; no transition receipt for revision zero; exact n→n+1 append-only FenceBasisTransitionReceiptV1 for every later basis change; and immediate FENCE_UNKNOWN/SERVING_UNKNOWN if the active semantic receipt or any required positive-revision transition-chain receipt expires, is revoked, conflicts, is superseded or loses exact scope/path coverage. R5's general fence-expiry rule is good, but without the precise entry-basis and positive-revision chain contract, independent implementers can differ on which receipt proves the state after upgrade/re-entry.

The core also requires totality without supplying a compact authoritative state/event/guard table for each entry path. Detailed tables survive in Appendix B only. Because §8 says the source appendices do not themselves add authority, the critical state/receipt semantics should be incorporated into the normative core.

**Disposition:** H2 P2-01 remains OPEN.

### 3.6 Fairness, telemetry, observer privacy and measurement

**R5 anchors:** §4.10; supporting §6.

R5 requires a versioned eligible-request cohort, eligibility linearization event, immutable cohort snapshot, monotonic age clock, useful-service-progress event, denominator, observation window and load/availability assumptions. It correctly says dequeue, transport ACK or worker acceptance is not useful progress unless the bounded owner-defined work unit is complete, and makes retry/cancel/defer/reject/nested child accounting deterministic. It does not invent numeric service-share/starvation/queue-wait targets.

The telemetry privacy boundary is explicit: raw per-request/per-scope resource, queue, cohort, topology, generation, receipt and measurement data are operator/audit-only under an explicit current observer capability. Ordinary consumers and other tenants receive no cross-scope counts, timing, queue position, contention, topology, remaining capacity, candidate existence or denial-reason signal. Raw evidence references reauthorize exact tenant/scope observers; aggregation must resist differencing. O38 includes absent vs present-but-denied, capacity hit/miss, queue delay, contention, retries, telemetry, logs, dashboards, raw manifests and repeated/differencing queries.

**Residual:** no owner-approved fairness policy, actual event ledger, eligible cohort census, monotonic clock semantics, service-progress evidence or owner-set fairness thresholds were supplied. Likewise O38 observer profile, channel registry, privacy budget and independent paired-world results remain UNKNOWN / NOT APPROVED. The section defines the contract direction; it does not establish a fair or non-leaking runtime.

**Disposition:** H2 P2-04 remains OPEN pending policy/ledger evidence and independent recomputation. O32 remains UNKNOWN; O38 remains NOT APPROVED. H2 P3-01 also remains advisory/open because no reproducible measurement cohort manifest, raw measurements or uncertainty analysis were produced.

### 3.7 Scalar oracle and traceability

**R5 anchors:** §4.11, §5.4, §8.

R5 requires a typed transition-system oracle and a full finding→typed field/state/edge/guard→invariant→schedule/event sequence→expected result→owner evidence→independent verifier→pass predicate path. It expressly distinguishes DESIGN_ONLY, IMPLEMENTED, EXECUTED and VERIFIED and says a schedule name or author summary is not proof coverage.

This is appropriate, but it is not an executed oracle. H3 F01–F11 remain open, H3-R4-A31..A41 remain DESIGN ONLY / NOT RUN, and no formal model, fixture or model-check result was created by the present H2 review.

## 4. Finding-by-finding disposition

The exact H2 ledger is preserved, not regraded:

| H2 finding | Severity | R5 treatment in the normative core | Remaining H2 disposition |
|---|---:|---|---|
| P1-01 Cache hit/read-use linearization | P1 | §4.8 introduces CacheHitUsePin / compare-and-use against invalidation and currentness | OPEN — actual owner/guard/use/release receipts and independent race evidence absent |
| P1-02 Capacity/disclosure permit and EgressTicket crash composition | P1 | §4.8 orders intent, permit consumption, ticket, final authorization and possible-escape fencing | OPEN — missing explicit same-attempt intermediate crash-state/reconciliation matrix for consumed permit before durable ticket across separate owners |
| P1-03 Coordinator mixed settlement | P1 | §4.6 requires per-owner vector, per-class receipts, conservation and explicit MIXED_SETTLED/RECONCILING | OPEN — full typed claim-slice disposition and total aggregate algebra should be made normative, not left only in provenance proposal |
| P1-04 O31/O32 physical enforcement and authority map | P1 | §4.5 separates GTEA, actual shared-bottleneck sub-permits, PPG and DBG; makes topology/owners/units unknown | OPEN — actual topology, owners, physical enforcement, measurements and independent evidence absent |
| P2-01 QUIESCED versus DRAINED | P2 | §4.9 distinguishes admission fence, non-serving quarantine, full drain and unknown fence | OPEN — exact entry-basis/genesis revision/append-only transition-receipt semantics and total table remain insufficiently explicit in core |
| P2-02 Typed multidimensional budget and parent/child settlement | P2 | §§4.5–4.6 separate domains and capacity/lifecycle ledgers; give parent/shared/residual equation | OPEN — typed WorkBudgetVector, per-dimension charge state and full child reservation/debit/settlement transitions are not fully normative |
| P2-03 Expired ProviderCapacityPermit | P2 | §4.8 requires current expiry/revocation/one-use recheck at final dispatch | OPEN — explicit EXPIRED_UNRESOLVED, historical reconciliation and fresh-renewal state semantics are not fully normative |
| P2-04 Frozen fairness cohort | P2 | §4.10 defines immutable eligibility cohort, age, useful progress and denominator | OPEN — owner policy, clocks, cohort data and independently verified fairness evidence absent |
| P2-05 PeakReservation allocator-start guard | P2 | §4.5 requires reservation before DB-consuming phase and sub-permit at actual shared bottleneck spend | OPEN — core does not explicitly require one exact atomic reservation at every allocator entry point before the first physical allocation, including child/callback/replay/device paths |
| P3-01 Versioned cohort measurement manifest | P3 | §§4.10 and 6 keep measurements and thresholds evidence-bound/unknown | ADVISORY / OPEN FOR MEASUREMENT PLANNING — no manifest/raw run/uncertainty evidence exists |

### 4.1 H2 resource/SRE pre-audit carried forward

Appendix F preserves the prior H2 X1/X2 R8 + Final Report R3 pre-audit exactly: P0=0 / P1=2 / P2=3 / P3=0, with findings all open. Its five specific issues remain relevant:
- P1 H2-R8R3-01: explicit resource admission/builder lease authority and linearization map;
- P1 H2-R8R3-02: topology and real shared-bottleneck enforcement evidence for O32;
- P2 H2-R8R3-03: approved stage/profile mapping for numeric work/memory proposals;
- P2 H2-R8R3-04: cross-surface terminal resource lifecycle matrix for pins, DB sessions, queues and copies;
- P2 H2-R8R3-05: explicit lock-order/resource-admission interaction.

R5 §4.5 meaningfully addresses the sequencing and authority concerns, while §§4.6–4.7 address conservation, replay, generation and retained obligations. Nevertheless, the appendix itself says the actual owner/topology/evidence is unknown; the normative core does not yet provide all stage/profile and per-resource transition details. A1–A12 remain DESIGN ONLY / NOT RUN.

### 4.2 Cross-role ledgers preserved

- H1 R5: P0=0 / P1=6 / P2=4 / P3=0, all findings OPEN; O38 NOT APPROVED; no security signoff.
- H3 R5 formal: P0=0 / P1=6 / P2=5 / P3=0, F01–F11 OPEN; H3-R4-A31..A41 DESIGN ONLY / NOT RUN; no formal proof or executable oracle.
- H1 cross-review of H2: H1-local P0=0 / P1=2 / P2=2 / P3=0, documentary clarification only; no runtime defect reproduced.
- H1 DOD R2/WMA R8 pre-audit: historical HIST-EG-P0 OPEN (not freshly reproduced); 13 inherited P1 and 10 inherited P2 remain open; three documentary P2 clarifications.
- No severity totals are summed across roles because the finding sets overlap.

## 5. Owner evidence and independent verification still required

The following remain OWNER_UNKNOWN / UNKNOWN / NOT_MEASURED / NOT_APPROVED until actual evidence is supplied by the responsible owner and independently reviewed:

1. Canonical resource authority registry, including actual owner and incarnation for GTEA, PPG, DBG and every shared worker/cache/compaction/DB/dispatch bottleneck.
2. Complete builder and worker topology across active, inactive, detached, replay, callback, child/fanout and recovery execution paths.
3. Exact transaction/linearization relationship between builder lease, project-wide DB reservation and generation publication, including every durable intermediate state, idempotency, compensation and restart reconciliation.
4. Per-dimension unit dictionary, physical boundaries, numeric limits, overflow/deny/defer policy, concurrency limits and freshness/retention semantics.
5. Claim-slice lifecycle ledger and owner receipts covering reservations, physical allocations, child/shared/COW identities, DB sessions/snapshots/pool slots, generation pins, cache entries, hydrated/serialized/queued copies, dispatch attempts and outbox/tombstones.
6. Complete fence/receipt source inventory; actual AdmissionFenceCommit, GlobalNonServingFenceReceipt, QuarantineFenceReceipt, transition chain, exact blocker census and terminal owner receipts.
7. Provider/capacity/disclosure permit issuers, durable egress intent/ticket/effect journal, final dispatch fence and terminal sink/recipient receipts.
8. Owner-approved fairness policy, eligible cohort snapshots, monotonic age clock, useful-service-progress evidence, denominator rules, workload assumptions and any numeric service-share/starvation/queue-wait targets.
9. ObserverProfile, O38 channel inventory, telemetry privacy/accounting policy, raw evidence access controls, aggregate/differencing rules and independent paired-world evaluation.
10. Versioned cohort measurement manifest, raw run IDs, exact environment/build/configuration fingerprints, terminal denominators, sample counts, uncertainty method and independently reproduced measurements.
11. Independent scalar-oracle schemas, fixtures, assertions, fault cuts, proof records and accepted verifier output for H3 scope.

No authority, resource unit, numeric budget, SLO, fairness weight, clock, physical limit, lease duration, threshold or verifier identity is invented in this report.

## 6. Adversarial evidence still required — all DESIGN ONLY / NOT RUN

The following are acceptance requirements, not completed test results:

- **H2-R5-A01 — Cache invalidation/use order:** pause after currentness validation, race deletion/ACL/generation invalidation against CacheHitUsePin acquisition and protected semantic use; verify invalidation-first rejects and pin-first use is scoped and retained through exact release.
- **H2-R5-A02 — Permit-consume/ticket crash cuts:** crash before/after durable intent, one-use permit consume, durable ticket, possible-escape fence, provider send and terminal receipt; verify one same-attempt state per cut and no new key/retry/release while unresolved.
- **H2-R5-A03 — Mixed settlement vector:** permute RELEASED/CONSUMED/RETAINED/UNKNOWN results, delayed owner receipts, exact duplicate and changed-preimage conflict; recompute the complete vector and per-dimension conservation.
- **H2-R5-A04 — Physical boundary over-admission:** multiple processes/builders compete for GTEA/PPG/DBG and real shared worker/DB/cache queues; verify the linked permit is enforced at actual spend and owner evidence covers all paths.
- **H2-R5-A05 — Fence/drain/restore totality:** test every fence entry path, genesis revision zero, later append-only basis transitions, receipt expiry/revocation/scope loss, late callback, retained pin/charge and FullDrainCommit; no unknown blocker may be drained/reclaimed.
- **H2-R5-A06 — Parent/child budget conservation:** split/merge exclusive/shared/COW allocations, retry, fanout and cancellation; verify no residual multiplication, double count or premature parent release.
- **H2-R5-A07 — Expired permit:** expire a provider permit, reconcile a late historical receipt and attempt a new send; ensure only a fresh explicit owner renewal can authorize a new dispatch and old callbacks settle only the old attempt.
- **H2-R5-A08 — Fairness cohort integrity:** retries, requeue, defer, cancel and reject around eligibility; confirm immutable membership, attempt separation and that dequeue/transport ACK alone is not useful progress.
- **H2-R5-A09 — PeakReservation-before-allocation:** run concurrent builders and late child/callback/replay/device allocator paths; verify each path consumes a current exact sub-reservation before first allocation and cannot double-spend residual.
- **H2-R5-A10 — Measurement reproducibility:** freeze cohort manifest and environment, rerun identical workload and independently recompute terminal denominators, resource overlap and uncertainty; no numeric SLO follows without owner approval.
- **H2-R5-A11 — Stale builder/publication:** expire/revoke builder lease or DB reservation while a query/backend/MVCC snapshot remains live; successor races target-side CAS; old builder cannot publish or release successor charges.
- **H2-R5-A12 — Replay/pin/queued-copy lifecycle:** incomplete commit group, incompatible schema, restart, old-generation outcome, pin release with queued copy/late ACK; ensure prefix remains blocked and each retained class holds its own charge until owner terminal receipt.

H1/H3 cross-role hostile schedules from their source appendices remain separate. They are not counted as H2 execution evidence.

## 7. Final H2 position and non-claims

**Final technical disposition: MODIFY / WITHHOLD — NOT ACCEPTED / NOT ADOPTED / NOT FROZEN.**

- H2 P0=0 / P1=4 OPEN / P2=5 OPEN / P3=1 ADVISORY / OPEN FOR MEASUREMENT PLANNING.
- H2 R8/R3 pre-audit P0=0 / P1=2 OPEN / P2=3 OPEN / P3=0.
- All H1 and H3 findings remain OPEN; their technical verdicts are not replaced or merged by this H2 review.
- H1's report-quality PASS does not imply R5 technical acceptance. H3's formal proposal and H1/H3 appendices are not proof or closure.
- All H2-R5-A01..A12 schedules are DESIGN ONLY / NOT RUN.
- No implementation, source conformance, runtime defect, security exploit, leak, measurement, proof, test, benchmark, deployment or physical enforcement is claimed.
- Gate 3 remains NOT PASSED; Stage B remains NO-GO / NOT STARTED; target remains NOT QUALIFIED; Stage C remains EXCLUDED.
- No owner, unit, numeric limit, physical boundary, fairness guarantee, SLO, measurement result or authority was created by this review.

**Recommendation to H0:** retain the integrated R5 as a design candidate, but keep H2's ledger OPEN and do not freeze/adopt it yet. Before normative freeze, fold the explicit same-attempt egress crash-state/reconciliation table, complete settlement algebra, WorkBudgetVector/child-allocation lifecycle, fence-basis transition/expiry rules, expired-permit renewal state, and allocator-start PeakReservation gate into the normative core rather than relying on verbatim appendices. Independently, require actual owner/topology/unit/receipt/measurement evidence and the relevant H1/H3 review gates. No implementation authority follows from this report.

# Amai — R8 publisher logical-claim / attempt-start consistency erratum

Date: 2026-12-15
Authoring role: permanent Amai H0 chief architect
Parent workline: `AMAI-20261111-8091f46a`
Status: DESIGN-ONLY / PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED

## 1. Exact basis and non-mutation

This additive erratum addresses one internal inconsistency in the isolated draft:

`notes/AUTOMATIC_MEMORY_TRUSTED_INGRESS_AND_PROJECTION_ARCHITECTURE_DRAFT_20261215.md`

The inspected file in managed worktree `agent-memory-index-50f26b9b` had SHA-256
`ca3442307140534760369163c8f83f33cf82d6f83fde069fb5cf7e1d0b818b4d`,
656 lines and 126,330 bytes at inspection.

This is **not** the earlier 212a2840… fingerprint cited in H1/H2/H3's summary-only
messages. Those reviews are not transferred to this exact file. This erratum does
not rewrite the draft, any frozen DOD/Graph/Report/Crosswalk revision, source code,
schema, database, runtime or deployment. It does not adopt the design or claim
that any of its mechanisms exist in production.

## 2. Confirmed document inconsistency

The draft's detailed publisher lifecycle in §5.5.2 correctly defines two separate
linearization steps:

1. `PUBLISH_CLAIM` reserves one logical publication. It does not authorize a
   network call.
2. Immediately before transport handoff, one unique `publish_attempt_id` must
   win `PUBLISH_START` against the same per-scope gate revision used by
   `FENCE_REQUESTED`.

The detailed logical publication key in §5.5.2 also correctly excludes
`publisher_id`; publisher identity is authenticated owner/attempt metadata.
One stable `publish_claim_id` and original `outbox_id` survive a verified
publisher takeover; attempts are separately identified.

However, the draft's vertical slice and acceptance corpus still contain the
older, incompatible formulation:

- §10 item 3 lists the gate mutation for ISSUE/CLAIM/EGRESS_CLAIM/PUBLISH_CLAIM
  but omits PUBLISH_START and the sink-start admissions from its canonical
  implementation sequence.
- §10 item 3 describes the logical publish uniqueness key as
  `(outbox_id, stream, publisher, scope, epoch)`, which reintroduces
  `publisher_id` into logical identity and conflicts with §5.5.2.
- §10 item 8 requires one-use PUBLISH_CLAIMs and publisher drain receipts but
  does not name per-attempt PUBLISH_START receipts or distinguish reserved
  claims from started attempts.
- The acceptance tests use uniqueness/drain language around PUBLISH_CLAIMs
  without the required claim-vs-start and start-vs-fence race schedules.
- The status definition around §10's lifecycle summary describes zero
  in-flight PUBLISH_CLAIMs. A claim can be reserved but not started; this count
  is not a proof that no send is in flight.
- The final summary sentence in §5.5.2 says the gate revision is mutated by
  P2 ISSUE/CLAIM, EGRESS_CLAIM, PUBLISH_CLAIM and FENCE_REQUESTED/L0, while
  its preceding sentence also includes PUBLISH_START, SINK_EFFECT_START and
  REMOTE_EFFECT_START. The summary must enumerate the same serialization set.

These are specification-consistency defects. They do not prove that a runtime
publisher is currently vulnerable; no corresponding production path was tested.

## 3. Normative correction for any future successor

The future successor must preserve these separate identities and states:

**Logical publication identity**

`(outbox_id, target_stream_id, tenant/project, namespace, subject_scope,
purpose, action_type, grant_or_lineage_target, epoch)`

- `publisher_id` is excluded from this key.
- One stable `publish_claim_id` identifies this logical publication.
- Same logical key plus same digest returns the original claim/outbox receipt.
- Same logical key with a changed digest or scope is an integrity conflict.
- Publisher ownership and worker/session identity are attempt metadata, not
  publication identity.

**Attempt identity**

- Each network attempt has one unique `publish_attempt_id`.
- The attempt binds the stable `publish_claim_id`, original `outbox_id`,
  authenticated publisher identity, publisher incarnation/session, exact
  subject scope, action/purpose and epoch.
- `PUBLISH_CLAIM` creates/resolves the stable reservation only.
- `PUBLISH_START` is a one-use CAS on the same per-scope gate revision,
  immediately before handing bytes to the transport. It creates the durable
  start receipt for that attempt.
- No network handoff is allowed without the matching successful start receipt.
- `FENCE_REQUESTED` serializes against both claim and start. If the fence wins,
  an unstarted reservation becomes terminally FENCED/ABORTED and cannot start
  when a paused worker resumes. If PUBLISH_START wins first, that attempt is
  admitted pre-fence work and remains in-flight until it settles or its
  transport/session termination is verified.

**Retry and takeover**

- A retry of the same still-live attempt queries/reuses the same
  `publish_attempt_id`, `publish_claim_id` and `outbox_id`; it never mints a
  replacement logical publication.
- A new attempt under the same claim is allowed only after the previous attempt
  is terminal or its exact old publisher session/connection is verifiably
  terminated. It receives a new `publish_attempt_id`, but retains the original
  claim and outbox identity.
- Lost PubAck or uncertain transport outcome remains `DELIVERY_UNKNOWN` until
  reconciled. Unknown is not success, not failure and not permission to mint a
  new outbox ID.
- A late broker delivery is rejected by the independently fenced consumer
  before payload dereference/decryption or effect application.

**Fence and drain evidence**

- At `FENCE_REQUESTED`, no new claim or start may be admitted. Every
  reserved-but-unstarted claim is terminally fenced; every pre-fence started
  attempt is tracked until PubAck/definitive failure or verified session
  termination.
- L0 requires a signed, exact-scope/epoch publisher receipt covering the full
  attempt set: zero non-terminal `PUBLISH_STARTED` attempts, no reserved
  unstarted attempt that can still start, and verified termination evidence
  for unreachable publisher incarnations.
- The receipt must distinguish logical claim count from started-attempt count;
  "zero in-flight claims" alone is not admissible drain proof.
- A stopped process, expired lease, local queue-empty indicator or credential
  deletion alone is not proof of broker/sink terminality. If a remote effect
  remains uncertain, retain the corresponding UNKNOWN/PENDING state and do
  not claim L0 or completion for that sink.

## 4. Required textual reconciliation points

The next immutable successor should make the following sections mutually
consistent; the existing draft remains unchanged:

| Draft location | Required correction |
|---|---|
| §5.5.2 shared gate summary | Enumerate PUBLISH_START, SINK_EFFECT_START and REMOTE_EFFECT_START alongside claims and the fence mutation. |
| §10 item 3 | Include PUBLISH_START in the implementation order. Define logical-key uniqueness without publisher_id, and define the separate attempt key/receipt. |
| §10 item 8 | Require one stable claim/outbox identity, one-use per-attempt PUBLISH_START, durable explicit-ack publisher and consumer, and downstream sink epoch fencing. |
| §10 lifecycle/status summaries | Replace zero-in-flight PUBLISH_CLAIM wording with zero non-terminal PUBLISH_STARTED attempts plus terminal fencing of all unstarted reservations. |
| §10 acceptance corpus | Add the attempt-level race and crash tests listed below. |

## 5. Mandatory acceptance schedules

An eventual implementation must provide deterministic tests for at least:

1. **Claim vs fence:** claim-first yields one stable reservation; fence-first
   rejects the claim; no duplicate outbox/claim is created.
2. **Start vs fence:** start-first is tracked as pre-fence in-flight work;
   fence-first rejects start and causes no transport call.
3. **Pause after claim, before start:** FENCE_REQUESTED wins; the paused worker
   resumes, its old-epoch PUBLISH_START is rejected, and send count remains zero.
4. **Pause after start, before handoff:** the started attempt remains in the
   drain set; L0 cannot commit until it settles or the exact session/transport
   path is verifiably terminated. A later stale send cannot occur after L0.
5. **Publisher failover:** a new publisher incarnation takes over only after
   exact prior-attempt terminality/verified termination; claim_id and outbox_id
   remain identical, attempt_id changes, and no parallel duplicate send occurs.
6. **Lost PubAck:** retry returns/reconciles the same claim, outbox and attempt;
   uncertainty remains DELIVERY_UNKNOWN until a terminal receipt is obtained.
7. **Stale publisher reconnect:** after fence, an old publisher cannot obtain
   a new start receipt or publish under a cached ACTIVE epoch.
8. **Late broker/consumer delivery:** an old-epoch message is durably rejected
   by the sink before payload access and before any derived effect.
9. **Publisher drain receipt completeness:** a receipt omitting an attempt,
   reporting only reserved-claim count, or reporting a nonzero started attempt
   is rejected; L0 remains pending.
10. **Logical idempotency:** publisher identity changes do not create a new
    logical claim; a changed payload digest conflicts; the original outbox ID
    remains stable across every retry and takeover.

All tests must assert both expected state and the absence of forbidden effects.
An UNKNOWN branch must remain visible and must never be converted into a
successful drain/completion state by timeout.

## 6. Disposition

H0 records this as an accepted documentation-consistency correction for the
current isolated draft only. It is not approval of the overall trusted-ingress
architecture, does not close #358, does not grant implementation/DB/VM/runtime
authority and does not change any product gate.

The current draft and this erratum are both immutable, separate design inputs.
Any future adoption requires a successor with exact provenance and independent
exact-hash security, consistency/SRE and formal-oracle reviews. Summary-only
reviews of another fingerprint do not satisfy that requirement.

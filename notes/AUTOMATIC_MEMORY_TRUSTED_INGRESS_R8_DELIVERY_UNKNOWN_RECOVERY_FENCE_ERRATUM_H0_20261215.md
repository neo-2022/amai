# Amai — R8 DELIVERY_UNKNOWN containment and registry recovery-head erratum

Date: 2026-12-15
Authoring role: permanent Amai H0 chief architect
Parent workline: `AMAI-20261111-8091f46a`
Status: DESIGN-ONLY / PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED

## 1. Scope and provenance

This note refines the two separate H0 design errata for the isolated trusted
ingress draft:

- `AUTOMATIC_MEMORY_TRUSTED_INGRESS_R8_PUBLISH_ATTEMPT_CONSISTENCY_ERRATUM_H0_20261215.md`;
- `AUTOMATIC_MEMORY_TRUSTED_INGRESS_R8_SINK_MEMBERSHIP_FENCE_ERRATUM_H0_20261215.md`.

The inspected parent draft is the current isolated file with SHA-256
`ca3442307140534760369163c8f83f33cf82d6f83fde069fb5cf7e1d0b818b4d`
(656 lines / 126,330 bytes). H1's received note
`dba523ee-0c06-4fd2-b1bc-4c8203a202b4` is design input only; it explicitly
does not claim to have read this file or either erratum. No review verdict is
transferred between fingerprints.

## 2. Correct the dispatch outcome state machine

The irreversible transport uncertainty starts at the durable
`PUBLISH_STARTED` marker, not at receipt of PubAck. The marker must be durably
committed before control is handed to the NATS client/network. This deliberately
chooses conservative uncertainty over an unobservable crash window.

Allowed transitions and evidence:

- `CLAIMED`: one stable logical `publish_claim_id` and original `outbox_id`
  are durably owned by one authenticated publisher incarnation. No network
  dispatch is allowed yet.
- `PUBLISH_STARTED`: one durable, one-way attempt transition with unique
  `publish_attempt_id`, committed before transport handoff. From this point,
  the broker may have accepted the message even if the process, socket or ACK
  disappears.
- `PUBLISH_ACKED`: only from a verified PubAck bound to the same outbox,
  logical claim, attempt, stream and broker sequence/receipt.
- `PUBLISH_FAILED`: only from a definitive broker rejection that proves
  non-acceptance for that attempt. A timeout, connection close or missing ACK
  is not a definitive rejection.
- `PUBLISH_ABORTED`: only from `CLAIMED`, before `PUBLISH_STARTED`, after
  the fencing CAS wins and the exact publisher generation is prevented from
  dispatching. It is not a legal transition from `PUBLISH_STARTED`.
- `DELIVERY_UNKNOWN`: after `PUBLISH_STARTED` when neither a verified PubAck
  nor definitive non-acceptance evidence exists. Disconnect, process death,
  lease expiry, credential rotation and host reboot do not by themselves prove
  that the broker did not accept the message.

This clarification is normative over any ambiguous reading of the first H0
publisher erratum: a confirmed publisher-session termination is evidence that
the old incarnation cannot dispatch more bytes; it is **not** a terminal
delivery receipt and does not resolve an already-started attempt. Where the
first erratum mentions session termination in the in-flight boundary, that
means dispatch authority has ended while delivery certainty may remain unknown.

The stable logical identity remains independent of publisher identity:
`(outbox_id, stream_id, exact tenant/project/namespace/subject scope,
purpose/action, grant-or-lineage target, epoch)`. Publisher identity and
incarnation are owner/attempt attributes. Takeover preserves the original
`publish_claim_id` and `outbox_id`; each permitted attempt has its own
`publish_attempt_id`. No retry or takeover may mint a second logical outbox
publication for the same operation.

**No independent publication while DELIVERY_UNKNOWN.** An unresolved
`DELIVERY_UNKNOWN` attempt blocks creation of any new logical
`publish_claim_id` or `outbox_id` for that operation, regardless of a new
`publisher_id`, worker, process, connection or retry window. A takeover may
only continue the same stable claim/outbox/stream/scope/epoch identity after
the previous publisher incarnation is fenced from further dispatch. The
takeover is a compare-and-swap transfer of owner/generation metadata on that
same durable claim, conditional on the exact current claim revision and prior
publisher fence receipt; it does not create a replacement claim. A new
`publish_attempt_id` is an attempt under that same claim, not a second
publication. If the broker/provider cannot guarantee stable idempotency for
that identity and the durable consumer inbox cannot suppress a repeated effect,
an unknown attempt must remain pending for reconciliation; do not automatically
resubmit it as a new operation.

If PubAck is lost, the operation remains `DELIVERY_UNKNOWN` until the original
attempt is reconciled. A new publisher may take over only after the prior
publisher incarnation is fenced from any further dispatch. The new attempt
still uses the same logical claim/outbox and cannot treat the old attempt as a
proven non-publication.

## 3. Separate dispatch containment from delivery certainty

The system must expose two different facts:

1. **Old-epoch dispatch is fenced:** no publisher incarnation can initiate a
   new old-epoch network handoff or resume a paused pre-start attempt.
2. **Broker delivery is known:** PubAck/definitive rejection resolved the
   attempt, or the outcome remains `DELIVERY_UNKNOWN`.

These are not interchangeable. In particular, termination of a publisher
session can prove that the process cannot issue future sends, but cannot prove
that a send already handed to the broker was not accepted.

Therefore:

- L0's publisher condition is a signed **dispatch-fence receipt** covering the
  exact scope, old/new epochs, publisher incarnations, logical claim IDs,
  attempt IDs, final dispatch states and a monotonic watermark. It must prove
  that no old publisher can start or continue a new old-epoch send.
- The receipt lists every `DELIVERY_UNKNOWN` claim/attempt explicitly. Unknown
  is not counted as PubAck, failure, abort, zero-in-flight certainty or
  non-publication.
- L0 / `SERVING_FENCED` may complete while historical delivery uncertainty
  remains only if the **complete closed-world sink snapshot** is independently
  fenced and every path rejects the old epoch before payload access or effect.
  The uncertainty remains visible in durable audit/reconciliation state.
- If an unknown delivery could still reach an unfenced or unregistered
  consumer, cache, replay path or provider, L0 cannot complete. The scope
  remains `FENCE_REQUESTED` / `RECOVERY_INCOMPLETE`.
- A late broker delivery after L0 may be acknowledged only after the current
  sink epoch check and a durable minimal `STALE_EPOCH_REJECTED` inbox receipt.
  The consumer must reject before payload dereference, decryption, hydration,
  prompt/model handoff or business effect. The rejection receipt must be bound
  to the pinned sink registry revision/digest, sink incarnation, outbox ID,
  payload digest and source epoch; it contains no source content.

This makes the safety claim precise: an unknown message may exist or arrive
late, but it cannot produce a post-fence disclosure/effect. The system must
never rewrite `DELIVERY_UNKNOWN` as `PUBLISH_FAILED` merely to make the fence
look complete.

## 4. Closed-world sink universe and independent recovery head

The sink membership erratum requires a complete per-scope registry. This note
adds its restore authority boundary:

- The authoritative registry stores the full versioned sink snapshot and
  signed/immutable membership changes. It includes every effect or data-egress
  path: serving/retrieval/prompt gateways, streaming sessions, caches,
  background processors/summarizers, broker consumers, durable subscriptions,
  DLQ/replayers/redrive workers, export/webhook workers, remote providers and
  backup/restore/replay handlers capable of restoring or re-exposing content.
- Before a sink can subscribe, receive credentials, dereference/decrypt payload,
  materialize or execute an effect, its exact sink identity/incarnation and
  scope/purpose/capabilities must be in the authoritative registry and admitted
  under the current epoch.
- The registry has a monotonically increasing per-scope
  `sink_registry_revision` and deterministic `snapshot_digest`. Every
  register/remove/route/subscription/credential/consumer-group mutation is a
  durable operation serialized against the same per-scope gate revision as
  `FENCE_REQUESTED`.
- At FENCE_REQUESTED, membership and routes are frozen and the exact
  `(sink_registry_revision, snapshot_digest)` is pinned into the fence record.
  Every sink receipt must bind that exact pair, sink incarnation, scope,
  purpose, old/new epoch, terminal watermark and zero non-terminal effects.
- The RRL need only retain the monotonic registry revision and snapshot digest
  head plus its signed operation history; it must not store sink names,
  credentials, routes, payload or the full membership list. This preserves the
  RRL's deny-only/privacy boundary.
- The detailed registry may live in the authoritative PG control plane, but
  PG PITR/restore cannot roll it back unnoticed. After restore, the PG registry
  revision/digest must match the independent RRL head exactly and all missing
  membership events must be replayed and verified. Missing, stale, partial or
  mismatched state is `RECOVERY_INCOMPLETE`; serving, subscriptions, writes and
  sink effects remain closed until the complete current snapshot is restored.
- Configuration files or a process-discovered list alone are not a
  completeness proof. The system needs an independently reconciled inventory
  of effect-capable paths and technical enforcement at broker ACL/credential
  issuance/route admission so an unregistered consumer cannot bypass the
  registry.
- Membership is per exact subject/scope/purpose/grant. A fence for one subject
  cannot shut down an independent subject using the same physical service.
  Shared sinks carry independent scoped permits, epochs and receipts.

**Already-accepted remote work requires its own terminality proof.** A
provider's route/credential shutdown or a zero-new-submissions response does
not prove that asynchronous jobs accepted before the fence have stopped. The
provider's authenticated durable fence/drain receipt must bind the exact
subject-scope, action/purpose, old/new epoch, pinned sink-registry
revision/digest, accepted-request watermark and the complete set (or
verifiable contiguous range) of accepted provider operation IDs covered by
that watermark. Every pre-fence accepted job must be accounted for as
terminally committed/completed, terminally cancelled with provider
confirmation, or fenced by a provider-enforced epoch barrier that guarantees
it can never execute an effect or invoke an unguarded callback later.

If a job committed irreversibly before the fence, record that fact as
committed; any compensation is a separate operation with its own identity and
receipt, not a rewrite of the original outcome. If an accepted job remains
non-terminal, unqueryable, uncancellable and not covered by a provider-enforced
effect fence, the provider remains UNKNOWN and the scope stays
`FENCE_REQUESTED` / `RECOVERY_INCOMPLETE`; L0 and downstream completion
claims are not allowed for that sink. A callback/webhook that reaches Amai
after the fence must also be rejected at its own current-epoch admission gate
before payload access/effect, but that callback fence does not by itself
cancel an external side effect already executing inside the provider.

## 5. Required acceptance schedules

An eventual implementation must prove, with adversarial deterministic tests:

1. `CLAIMED → FENCE_REQUESTED` before start: dispatch is rejected; the only
   legal result is `PUBLISH_ABORTED`; send count remains zero.
2. `PUBLISH_STARTED → crash before send`: outcome remains
   `DELIVERY_UNKNOWN` unless definitive non-acceptance evidence exists; no
   replacement outbox/claim is created.
3. Broker accepted → PubAck lost → publisher disconnect → late delivery after
   L0: the unknown remains recorded and the sink rejects before payload access
   or effect using the current epoch and pinned registry snapshot.
4. Publisher takeover after exact old-generation dispatch fencing preserves
   claim/outbox identity, uses a new attempt identity, and cannot dispatch in
   parallel with the old generation.
5. Unknown delivery plus incomplete/unreachable sink registry blocks L0 and
   remains REQUESTED/RECOVERY_INCOMPLETE.
6. Unknown delivery plus complete signed sink snapshot, all required sink
   fences and a verified no-more-old-dispatch receipt permits the fence state
   to advance without claiming delivery failure or non-publication.
7. PG PITR restores an older sink registry revision: comparison with RRL
   revision/digest prevents serving/subscription until full replay and parity.
8. A new/unknown consumer, DLQ replayer or provider attempts old-epoch payload
   access after FENCE_REQUESTED/L0: technical admission rejects before
   dereference, decrypt or effect.
9. A registered sink's omitted, duplicate, wrong-scope, wrong-epoch,
   wrong-revision, wrong-digest, wrong-incarnation or incomplete-watermark
   receipt is rejected.
10. A fence for one subject/purpose does not deny an unrelated subject/purpose
    on the same physical sink; each has separate membership and receipts.
11. A `DELIVERY_UNKNOWN` claim cannot mint a new logical claim/outbox under a
    different publisher identity; same-claim takeover preserves the original
    outbox and requires durable downstream effect idempotency.
12. A remote provider has accepted asynchronous jobs at the fence: its receipt
    must cover the exact accepted-request watermark and every accepted job;
    missing, non-terminal or unverifiable jobs keep the scope pending unless a
    provider-enforced epoch fence proves no later effect/callback can execute.

Every test asserts both the expected state and the absence of forbidden
network handoffs, payload reads, derived outputs and sink effects. Timeout or
process loss must never convert uncertainty into a successful terminal receipt.

## 6. Reconciliation points for a future immutable successor

| Area | Required statement |
|---|---|
| Publisher state table | `PUBLISH_ABORTED` is legal only before `PUBLISH_STARTED`; after start with no definitive receipt the state is `DELIVERY_UNKNOWN`. |
| L0 publisher gate | Separate "no further old-epoch dispatch possible" from "broker delivery known"; list unknown claims/attempts instead of counting them as failed or absent. |
| L0/sink gate | Unknown delivery is safe only with complete pinned sink membership and pre-payload epoch rejection on every sink/replay path. |
| Sink registry | Include full capability universe, route/subscription/credential changes, registry revision/digest pinning and independent recovery head. |
| State summary | `FENCE_REQUESTED` closes admission; L0 follows drain/containment. `DELIVERY_UNKNOWN` remains visible after safe containment and is not global publication failure. |
| Acceptance corpus | Include the ten schedules above plus companion no-existence-oracle/privacy and tenant-isolation assertions. |

## 7. Disposition

This is a third additive H0 design erratum. It refines the publisher and
closed-world membership errata without editing either one or the parent draft.
It is DESIGN-ONLY / PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED.
It does not close #358, establish runtime guarantees, or authorize code,
schema, DB, VM, build, tests, release or deployment. Any future adoption
requires an exact-hash successor with independent security, consistency/SRE
and formal-oracle review.

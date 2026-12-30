# Amai — R8 closed-world effect-sink membership and fence erratum

Date: 2026-12-15
Authoring role: permanent Amai H0 chief architect
Parent workline: `AMAI-20261111-8091f46a`
Status: DESIGN-ONLY / PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED

## 1. Exact basis and provenance

This erratum is an additive H0 correction to the isolated draft:

`notes/AUTOMATIC_MEMORY_TRUSTED_INGRESS_AND_PROJECTION_ARCHITECTURE_DRAFT_20261215.md`

The inspected file in managed worktree `agent-memory-index-50f26b9b` had
SHA-256 `ca3442307140534760369163c8f83f33cf82d6f83fde069fb5cf7e1d0b818b4d`
(656 lines / 126,330 bytes) at the review cut-off. H1's received barrier/sink
note references an earlier, different fingerprint
`212a2840aaadc2e58b66a5c48b7c664b4ead8f11f748b7f4c0e935cf64464082`; it is
mailbox input only and is not an exact-hash audit of this draft.

The current full text already distinguishes:

- `FENCE_REQUESTED` as the first per-scope admission-close state (§286);
- drain of existing gateways, publishers and downstream sinks before completion
  (§288–290);
- L0 as the later RRL transition to `FENCING(e+1)` after that drain (§292);
- `FENCING`, `SERVING_FENCED` and `RECOVERY_INCOMPLETE` as separate states
  (§337–347).

Therefore the full text resolves the H1 naming ambiguity: L0 is not the first
admission-close CAS. The state-summary text should still say this explicitly and
must not call `FENCE_REQUESTED` and L0 the same event.

## 2. Confirmed closed-world membership gap

The current draft says “every downstream effect sink” must fence and provide a
receipt, and it defines useful per-sink identities/epochs and local DB or remote
provider fences (§310–316). However, the reviewed file does not define a
versioned, authoritative closed-world set of those sinks:

- no per-scope `sink_registry_revision` or immutable membership snapshot was
  found;
- no complete registry digest is bound into the L0 operation/receipts;
- no serialization of sink registration, deregistration, route changes or
  subscription changes against `FENCE_REQUESTED` is specified;
- no explicit rule proves that every effect-capable processor/provider is
  registered before it can read, dereference or act on an outbox event.

Consequently, a set of receipts for the currently known sinks does not by itself
prove that an omitted, newly registered or alternate-route consumer cannot
receive an already-published event and apply an effect after the claimed fence.
This is a P1 design-completeness gap, not evidence that a specific production
sink currently bypasses the fence.

## 3. Required closed-world sink registry

Any future successor must define one authoritative per-scope registry of every
effect-capable consumer/provider. At minimum, each immutable registry entry
must bind:

- stable `sink_id` and sink incarnation/generation;
- exact tenant/project, namespace, subject/grant scope, purpose and allowed
  effect/action classes;
- effect boundary/type (database materialization, index/cache, broker consumer,
  processor/model handoff, remote provider or other side effect);
- exact route/subscription/consumer identity and the epoch at which it was
  admitted;
- required-vs-optional status for the affected operation, with an explicit
  authority source for that classification.

The registry is not a positive authorization grant and cannot override
principal/ACL policy. It is the closed inventory used to prove which effect
paths must be fenced. An entry cannot be inferred from a worker's self-reported
name or from a count of currently healthy processes.

Each subject-scope registry has:

`SinkRegistryHead = (registry_revision, snapshot_digest, state)`

- Every membership or routing mutation creates a strictly monotonic revision
  and a deterministic digest of the complete canonical snapshot.
- Duplicate sink identities, missing incarnations, unresolved routes, unknown
  effect classes or ambiguous required/optional status keep the registry
  invalid; they cannot be silently omitted from the snapshot.
- The complete registry must be recoverable without reducing its revision after
  restore. A stale/partial registry restore is `RECOVERY_INCOMPLETE`.
- A separate immutable capability/configuration manifest (or equivalent
  trusted source) must establish the expected universe of effect-capable paths.
  The runtime registry must reconcile to that universe before the scope can be
  called complete. A registry that merely lists the agents which happened to
  register is not proof of completeness.

## 4. Membership changes serialize with the same fence

The following operations are membership mutations and must participate in the
same linearizable per-scope gate/revision protocol as read, egress, publisher
and sink-effect admissions:

- register/unregister a sink;
- create/remove a subscription or consumer;
- change route, provider endpoint or effect processor;
- change sink incarnation, identity binding or effect capability;
- change whether a sink is required for a given action/purpose.

While the scope is ACTIVE, each such operation advances the gate and registry
revision atomically with its durable membership record. The
`FENCE_REQUESTED` CAS must pin the exact current `sink_registry_revision` and
`snapshot_digest` for that scope. Its commit closes both effect admission and
membership mutation; a new sink, route or subscription cannot be introduced
while the fence is draining.

If a deployment requires adding/removing a sink during an outstanding fence,
that change cannot be folded into the frozen drain set. The operation must
remain pending or enter an explicit, separately authorized recovery/new-epoch
workflow; it cannot report completion using a stale membership snapshot.

After FENCE_REQUESTED:

- every registered sink in the pinned snapshot is drained/fenced or its active
  effect path is verifiably terminated;
- an unregistered/unknown sink cannot subscribe, obtain payload access, decrypt,
  dereference or execute effects;
- a sink joining after the fence must first authenticate against the current
  registry and current epoch; it cannot replay old-scope events under the
  predecessor epoch;
- broker/stream access policy must enforce the same closed membership boundary,
  not rely solely on consumer-side best effort.

## 5. L0 receipt and state requirements

L0 may commit only when the revoker verifies all of the following against the
frozen registry revision/digest:

1. The registry snapshot is complete and unambiguous for the exact subject
   scope, action and purpose.
2. There is exactly one valid terminal fence/drain receipt for every required
   sink in the snapshot; extra, unknown, duplicate or wrong-incarnation
   receipts are rejected.
3. Each receipt binds `sink_id`, sink incarnation, subject-scope token,
   action/purpose, old and new epoch, pinned registry revision/digest,
   terminal operation/watermark and zero non-terminal effects.
4. An unreachable sink is counted as drained only after its effect-capable
   session/route/credential path has actually been terminated and that
   termination is independently verified. Merely marking it unhealthy or
   unregistered is not sufficient.
5. No membership/route/subscription mutation or old-epoch admission can occur
   between the frozen snapshot and the L0 commit.

The L0 operation/receipt must carry the exact registry revision and snapshot
digest it fenced. A missing, stale or mismatched sink receipt keeps the scope
in `FENCE_REQUESTED` / `RECOVERY_INCOMPLETE`; it cannot be normalized into
success by TTL expiry, a registry count, broker queue emptiness or process
status.

## 6. Required acceptance schedules

An eventual implementation must provide deterministic negative-path and
concurrency tests for at least:

1. **Register vs fence:** a new sink registration racing FENCE_REQUESTED is
   either included in the frozen registry before the fence wins or rejected
   after it; it cannot appear outside the L0 receipt set.
2. **Route/subscription vs fence:** a new route or durable subscription cannot
   become effect-capable after FENCE_REQUESTED with predecessor-epoch access.
3. **Unknown consumer:** an unregistered consumer attempting to subscribe,
   read, dereference/decrypt or execute an old outbox event is denied before
   payload access and emits no effect.
4. **Incomplete registry:** a missing/ambiguous effect route or unknown
   effect-capable destination prevents FENCE_REQUESTED from advancing to L0.
5. **Receipt set integrity:** omitted, duplicate, extra, wrong-scope,
   wrong-epoch, wrong-registry-revision or wrong-incarnation sink receipts are
   rejected.
6. **Sink registration after fence:** a sink joining a later epoch cannot
   replay an old event or obtain old payload before its current-epoch
   authorization.
7. **Restore rollback:** restoring an older/partial registry revision leaves
   affected serving/effects closed in RECOVERY_INCOMPLETE until the exact
   latest membership head and every dependent receipt are reconciled.
8. **Concurrent multi-sink drain:** L0 remains pending until every required
   sink in the exact pinned snapshot is terminal; a healthy majority or
   queue-empty observation cannot replace the complete receipt set.

Each schedule must assert both the expected state and the absence of forbidden
payload reads, network handoffs and sink effects. Unknown membership or outcome
must remain visible and must not be converted to complete by timeout.

## 7. Textual reconciliation points in a future successor

| Draft location | Required correction |
|---|---|
| §5.5.2 shared gate | Include sink registry membership/route/subscription mutations and SINK_EFFECT_START/REMOTE_EFFECT_START in the canonical serialization set. |
| §5.5.2 / §10 sink fence | Pin registry revision and snapshot digest at FENCE_REQUESTED; state explicitly that L0 follows drain of that frozen set. |
| §10 item 8–9 | Define how the exact consumer/provider universe is established, registered, route-fenced and proven complete. |
| §10 state summary | Require receipts for every required sink in the frozen set, not just “every sink” as an unbounded phrase or an observed count. |
| §10 acceptance corpus | Add the membership, subscription, unknown-sink, receipt-set and stale-restore schedules above. |

## 8. Disposition

H0 accepts this as a design-completeness correction to the isolated draft only.
It is not approval of the overall trusted-ingress architecture; it does not
close #358, prove runtime enforcement or grant implementation/DB/VM/release
authority. The original draft and both H0 errata remain separate immutable
design inputs. Any future adoption requires a new exact-hash successor and
independent security, consistency/SRE and formal-oracle review.

# Amai — R9 Consumer Delivery-State Epoch and Receipt Privacy Erratum

**Date:** 2026-12-16
**Owner:** H0 / Orin
**Parent:** AMAI-20261111-8091f46a
**Base:** AUTOMATIC_MEMORY_TRUSTED_INGRESS_AND_PROJECTION_ARCHITECTURE_R9_20261216.md
**Base SHA-256:** 1886be1b0bca5e221f23bfabc6fc3a6633fbea7dc3a8795c2731d49a029b9cba
**Status:** DESIGN ERRATUM / CONDITIONAL FUTURE-VERSION REQUIREMENT / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED
**Artifact:** AUTOMATIC_MEMORY_TRUSTED_INGRESS_R9_CONSUMER_RESET_AND_RECEIPT_PRIVACY_ERRATUM_20261216.md

## 1. Disposition

This erratum adds one missing lifecycle identity to R9: **consumer delivery-state epoch**.

A durable JetStream consumer's name and creation incarnation are not sufficient to identify its delivery/ACK state. NATS ADR-60 defines a reset API that can reset delivery state of an existing durable consumer without deleting/recreating it. The reset clears delivery and consumer sequences, pending/redelivered state, and the consumer ACK-floor sequence; it can also move the stream ACK floor to a selected start sequence. Thus the same stream name, durable consumer name and consumer creation incarnation can continue across a material delivery-state reset.

Amai must not carry a previous consumer ACK/HWM vector across such a reset. It needs a separately monotonic `consumer_delivery_epoch` / `reset_generation`, controlled by the same per-scope lifecycle gate and independent recovery head used for other epoch/fence decisions.

This is a **conditional future-version contract, not a current Amai runtime defect**. The clean Amai source baseline inspected for R9 is pinned to NATS Server 2.11.4. The reset API in ADR-60 is a NATS Server 2.14 feature; the NATS Rust client version locked by Amai, async-nats 0.46.0, predates its reset method and exposes default server compatibility features through 2.12 only. The inspected Amai source has no JetStream consumer create/update/list/reset or consumer-delivery/ACK implementation path. Live deployment version and any external consumers remain UNKNOWN. Therefore this erratum must become a mandatory upgrade/consumer-integration precondition if Amai moves to NATS 2.14+ or introduces an equivalent provider/client reset operation. Do not claim that such a reset is currently available or exercised by the Amai 2.11.4 source configuration.

## 2. Exact evidence and applicability boundary

### 2.1 NATS protocol evidence

NATS Architecture ADR-60, dated 2026-03-11, tagged for server 2.14 and marked Implemented, specifies:

- API subject `$JS.API.CONSUMER.RESET.<STREAM>.<CONSUMER>`;
- reset of the existing consumer's delivery state, without deleting/recreating it;
- reset of delivered stream and consumer sequences;
- reset of pending and redelivered messages;
- reset of the consumer ACK-floor sequence;
- update of the stream ACK floor according to an optional sequence;
- reset response includes the resulting configuration/delivery state and reset sequence.

ADR-60 describes why durable consumers need this behavior for reliable WorkQueue/Interest sourcing: deleting/recreating a durable consumer can lose interest, while waiting for redelivery can produce ordering problems. It also explicitly expects the server to handle manual reset of a durable sourcing consumer, including backward and forward movement, without duplicating mirrored messages.

The reset subject is addressed by stream and consumer names. The tagged NATS Server v2.14.0 `processResetReq` handler parses the reset sequence and invokes `resetStartingSeq` against the consumer currently bound to that name; the request body does not carry an expected stream/consumer incarnation or Amai reset-operation ID. The v2.14.0 handler source blob is `dba95174131556cc4ec7b1e6bf11cb58c8b841f7`.

The inspected NATS Server `main` handler source blob is `1353a682edbe64ce4aff48eb46d9f9cc5eaab539` (full path `server/consumer.go`). It optionally reads `Nats-Stream-Identity` and returns the current stream identity in the response; its source comment explicitly says: “We don't reject the request, we only populate the identity in the response.” It still invokes `resetStartingSeq` before sending that identity-bearing response. This is post-mutation detection, not an atomic compare-and-reset precondition, and it does not compare the supplied identity with the object's current identity before applying the reset.

A same-name replacement between preparation and request can therefore redirect a name-routed reset to a different object. An identity mismatch detected only in the response cannot undo the mutation. Until a provider-side compare-and-reset exists, all stream/consumer replacement and reset writers must be fenced by provider-enforced lifecycle exclusivity for the entire preparation/request/confirmation/reconciliation interval.

NATS Server 2.14 release notes publish the corresponding durable sourcing/mirroring behavior. The official NATS JavaScript JetStream ConsumerAPI documentation states that `consumer.reset` requires server 2.14.0+ and is limited to `DeliverPolicy=all`, `by_start_sequence`, or `by_start_time`.

### 2.2 Amai committed-baseline evidence

The clean isolated Amai worktree used for R9 has HEAD:

`50ef0d7cb012921f4440a651682d08869f03c1b1`.

Read-only checks on that exact worktree found:

- `compose.yaml` pins `nats:2.11.4`;
- `Cargo.lock` pins `async-nats 0.46.0`;
- no matches for JetStream consumer create/update/info/reset APIs or consumer ACK handling in the inspected `src/` and Cargo manifests;
- the memory Outbox relay is a Core NATS publisher path, not a JetStream consumer.

The NATS Server tag source at `v2.11.4` does not contain `JSApiConsumerResetT`; the same source file at `v2.14.0` contains that API subject. The `async-nats/v0.46.0` crate source contains no `Consumer::reset` method and its default feature list includes server compatibility through `server_2_12`, not `server_2_14`.

These facts bound the code baseline only. They do not prove which NATS version, consumer, ACL, CLI or external worker is currently running in an actual deployment. All live deployment and external consumer claims remain UNKNOWN until independently observed.

### 2.3 Source references

- NATS ADR-60: https://github.com/nats-io/nats-architecture-and-design/blob/main/adr/ADR-60.md
- NATS Server 2.14 release: https://nats.io/blog/nats-server-2.14-release/
- NATS Server 2.11.4 source: https://github.com/nats-io/nats-server/blob/v2.11.4/server/jetstream_api.go
- NATS Server 2.14.0 reset handler (source blob `dba95174131556cc4ec7b1e6bf11cb58c8b841f7`): https://github.com/nats-io/nats-server/blob/v2.14.0/server/consumer.go
- Current NATS Server reset handler checked on 2026-12-16 (source blob `1353a682edbe64ce4aff48eb46d9f9cc5eaab539`; identity response echo is not a request precondition): https://github.com/nats-io/nats-server/blob/main/server/consumer.go
- async-nats 0.46.0 consumer source: https://github.com/nats-io/nats.rs/blob/async-nats/v0.46.0/async-nats/src/jetstream/consumer/mod.rs
- async-nats 0.46.0 Cargo features: https://github.com/nats-io/nats.rs/blob/async-nats/v0.46.0/async-nats/Cargo.toml
- JetStream consumer API reset version requirement: https://nats-io.github.io/nats.js/jetstream/types/ConsumerAPI.html
- JetStream health and consumer position/ACK-floor semantics: https://docs.nats.io/learn/monitoring/jetstream-health

## 3. Consumer identity is two-layered

R9's consumer identity is extended as follows.

### 3.1 Stable consumer incarnation

`ConsumerIdentity` binds:

- provider and cluster incarnation;
- stream identity and immutable stream incarnation;
- durable consumer name and immutable consumer creation incarnation;
- consumer-group/replica topology revision where applicable.

A delete/recreate of the durable consumer creates a new consumer incarnation. A stream recreation creates a new stream incarnation. A name match is not identity continuity.

### 3.2 Delivery-state epoch

Add an independently monotonic `consumer_delivery_epoch` (also called `reset_generation`) that changes when the existing consumer's progress semantics are reset or materially rebased, even if its durable name and creation incarnation do not change.

The complete progress identity is:

`ConsumerDeliveryIdentity = ConsumerIdentity + consumer_delivery_epoch + consumer_config_digest + consumer_impact_set_digest`.

The authoritative control plane derives an immutable `ConsumerImpactSet` from every effective server-side input that can change membership or cursor impact: all filter subjects and filter transforms, subject/header routing maps, account/tenant routing, purpose policy, source/mirror bindings, stream and consumer configuration, partition topology and registered replay/callback routes. It lists every project/tenant, namespace, principal class and purpose whose messages may be delivered through that consumer. The set is derived from actual effective provider configuration and authoritative registry data, not caller-supplied payload fields or the narrower scope named by a reset request. Its canonical digest and registry/topology revision are atomically pinned under the provider-wide mutation barrier from snapshot through authorization and reset submission. Any unrepresented mutator or digest/revision mismatch blocks the operation before submission.

The config digest commits to at least:

- effective stream subject scope and filters;
- `FilterSubject` / filter-subject set;
- `DeliverPolicy` and start sequence/time semantics;
- consumer purpose, project/tenant/namespace and subject-scope mapping;
- durable/delivery mode and relevant ACK policy;
- relevant topology/registry revision and the expected matching-subject set.

A consumer ACK/progress vector proves progress only for the subject set and purpose represented by this digest. A filtered consumer's empty lag or ACK floor is not evidence that the whole stream or other subjects are complete.

### 3.3 Separate progress domains

Keep three non-substitutable vectors:

1. **Broker storage vector:** exists only for a durable broker receipt that supplies an exact stream/partition incarnation and assigned sequence (for example, JetStream PubAck). It binds stream and partition incarnation, accepted stream sequence, gap/tombstone state and expected accepted-set root. A Core NATS publish plus flush creates only a `CORE_SERVER_FLUSHED` transport receipt; it supplies no assigned JetStream stream sequence and must not populate or advance a JetStream broker-storage HWM, even where a stream might also capture that subject.
2. **Consumer delivery vector:** consumer creation incarnation, `consumer_delivery_epoch`, config digest, `ConsumerImpactSet` digest, delivered stream/consumer sequences, ACK floor stream/consumer sequences, pending/redelivered/in-flight state, explicit gaps and unresolved reset/replay operations.
3. **Domain effect vector:** canonical consumer inbox/effect receipts keyed by stable logical event ID plus immutable payload digest, independent of consumer delivery sequence and reset generation.

A delivery reset starts a new consumer delivery vector. It does not erase the old vector, lower the broker storage vector, rewind the domain-effect ledger, or create a new logical event identity. A replayed event with the same logical ID and digest returns its existing effect receipt; the same ID with a different digest is an integrity conflict. Core flush, JetStream PubAck, consumer ACK and domain-effect commit remain four distinct evidence classes; no class advances another class's vector.

## 4. Reset lifecycle protocol

Any operation that may reset or rebase a consumer's delivery state is a protected per-scope lifecycle operation. This includes the ADR-60 reset API, consumer create/update operations that implicitly reset state, consumer replacement, stream-source/sourcing updates, or any provider-specific equivalent.

### 4.1 Admission and control-plane serialization

A reset is a fenced lifecycle transition, not a standalone consumer API call. The required order is:

`RESET_PREPARED → OLD_EPOCH_FENCED → [RESET_BLOCKED_PRE_SUBMIT | RESET_TARGET_MISMATCH_PRE_SUBMIT | RESET_CAPABILITY_REJECTED_PRE_SUBMIT (no provider call; fence stays closed) | CONSUMER_RESET_REQUESTED → (CONSUMER_RESET_CONFIRMED → NEW_EPOCH_RESUMED | CONSUMER_RESET_VERIFIED_UNAUDITED / CONSUMER_RESET_UNKNOWN / RESET_TARGET_MISMATCH → RECOVERY_INCOMPLETE)]`.

1. Acquire the linearizable consumer lifecycle gate bound to exact principal/tenant/project/namespace/purpose, provider/cluster and stream/partition/consumer incarnations, current `consumer_delivery_epoch`, canonical effective config digest, full `ConsumerImpactSet` digest and registry/topology revision.
2. Serialize consumer/stream creation, update, deletion, recreation, filter/purpose changes, source/mirror changes, replay registration, callback registration, partition/topology changes and reset against the same gate. Pin the exact expected consumer/sink set and topology revision. Any membership/config/topology revision change during settlement invalidates the pinned snapshot; restart reconciliation under a new revision rather than treating the earlier set as complete. This serialization must be provider-enforced across every control plane that can mutate the named stream/consumer, including direct JetStream API, CLI and administrative/operator credentials; an Amai-local registry/database lock alone does not stop out-of-band NATS administration. Prefer a provider compare-and-reset API that atomically verifies expected stream and consumer immutable identities plus a reset-operation token before applying the reset. ADR-60 does not currently provide that conditional contract. Until the provider does, the reset gate must hold exclusive mutation authority over both objects from RESET_PREPARED through provider confirmation/reconciliation and deny every alternate delete/recreate/update/reset path. If provider-side exclusivity cannot be demonstrated before any provider request is sent, do not issue the name-addressed reset request: record `RESET_BLOCKED_PRE_SUBMIT` (known not submitted), keep the old/new effect fence closed and require operator/provider remediation. Do not label this known no-submit case UNKNOWN. `CONSUMER_RESET_UNKNOWN` is reserved for a request that may have reached the provider but whose application/result cannot be proven.
3. Persist one `RESET_PREPARED` control record with a stable local `reset_operation_id`, request digest, exact provider/account/cluster/stream/partition/consumer incarnation tuple, canonical config digest, full `ConsumerImpactSet` digest and revision, expected pre-reset ConsumerInfo and ACK/delivery vector root, target sequence/delivery policy, authorized caller and pinned registry/topology revision. The local operation ID is a control-plane correlation key; it is not an idempotency key understood by the NATS reset API.

   Before provider handoff, mint a distinct reset-specific `ResetAuthorizationEnvelope` (not merely the per-message delivery envelope). Domain-separate its canonical signed/MACed claims with `amai.jetstream.consumer_reset.v1` and bind all of: `reset_operation_id`; a unique one-time nonce; issuer and verified principal; tenant/project/namespace/purpose and current authorization epoch; NATS account, provider and cluster incarnation; exact API subject `$JS.API.CONSUMER.RESET.<STREAM>.<CONSUMER>`; stream and durable-consumer immutable identities/incarnations; canonical effective consumer-config digest; complete `ConsumerImpactSet` membership revision and digest; expected current `consumer_delivery_epoch` and proposed next delivery epoch; expected independent RRL head/revision and pre-reset ConsumerInfo/ACK-vector digest; target sequence and delivery policy; exact raw reset-request body digest; expiry and signing-key epoch. A digest of `{seq:q}` alone is insufficient because it does not authorize the destination or the cursor impact set.

   The only Amai reset egress gateway permitted to hold/use the provider reset credential reconstructs the actual NATS API subject and target from its pinned registry/provider snapshot; it never trusts a caller-supplied subject or mutable payload field. Immediately before handoff it verifies issuer/signature or MAC, audience, expiry, the authoritative current ACL and independent RRL head (the signed auth epoch is evidence to compare, never authority to bypass a later revoke), provider/account/cluster and target incarnations, exact API subject, expected current/proposed consumer delivery epochs, canonical config digest, full `ConsumerImpactSet` revision/digest, pre-reset ConsumerInfo/ACK-vector digest, target sequence/policy, raw-body digest, provider-wide lifecycle lease and `RESET_PREPARED` operation state. It atomically consumes the nonce once and persists `RESET_SUBMIT_INTENT` before the single network handoff. Reuse of the nonce/operation ID, changed subject/target, same-name replacement, changed config/ImpactSet revision, stale auth/key epoch or altered body is rejected before submit; a new target requires a new admission, new operation ID and new nonce. A caller cannot replay a valid `{seq}` body+envelope to another same-account consumer subject. The MAC is verified by Amai's restricted reset gateway; ADR-60/NATS itself does not verify these claims and still has no provider-side expected-incarnation CAS. Therefore the provider-wide exclusive lifecycle gate over all other API/CLI/admin/deployment mutators remains mandatory. If the gateway cannot prove every bound claim and the exclusive gate, record `RESET_CAPABILITY_REJECTED_PRE_SUBMIT` or `RESET_BLOCKED_PRE_SUBMIT` and do not call NATS.
4. Close new old-epoch callback/effect admission and commit a monotonic proposed `consumer_delivery_epoch` at each effect-capable sink before the provider reset. Record `OLD_EPOCH_FENCED` only after every required sink has installed the new current-fence tuple or supplied an equivalent provider-enforced rejection receipt. Each delivered callback carries an immutable tuple captured at receipt time: (provider/cluster, stream/partition incarnation, consumer incarnation, delivery epoch, config digest, complete `ConsumerImpactSet` digest, exact scope and registry revision). It must never reload the mutable "current epoch" later and relabel an old message as new.
5. Stop issuing new pull requests/push-delivery work and pause/stop the old client. Drain old callbacks/handlers to terminal receipts where possible. If a callback or buffered message remains, it must be made unable to commit by the same-transaction sink fence check in §4.4; client cancellation, socket close, consumer recreation or a "paused" response alone is not a safety fence.
6. Persist `CONSUMER_RESET_REQUESTED` after the old sink epoch is fenced and before issuing the provider request. The sole reset egress gateway re-verifies and consumes the exact `ResetAuthorizationEnvelope` nonce, durably records `RESET_SUBMIT_INTENT`, then performs exactly one handoff to the API subject bound in the envelope. It must not accept a later target/subject override or automatically resend after ambiguous handoff. The provider-side reset linearization point is when the server applies the reset, not when Amai writes RESET_PREPARED, verifies the MAC or sends the request.
7. Direct reset/update permissions for ordinary publisher, consumer and operator identities must be denied or routed through this gate. Break-glass/admin reset is not a bypass: it must obtain the same one-shot capability, same lifecycle gate, current authorization epoch, explicit reason and audited approval. Critically, reset authorization must cover the complete pinned `ConsumerImpactSet`, not merely the requesting namespace/purpose. ADR-60 resets the whole durable consumer delivery cursor; it cannot reset only scope A inside a consumer whose effective filters also deliver scope B. An A-only grant is insufficient when B is in the impact set. Prefer immutable single-scope/purpose durable consumers for independently revocable scopes. If sharing is unavoidable, the capability must cover every affected scope and the controller must prove no forward reset skips any expected event and no backward replay causes a second effect in any scope. If full impact membership, authorization or per-scope reconciliation cannot be proven, record `RESET_BLOCKED_PRE_SUBMIT`; do not send the reset. A forward reset may advance past a message only when the authoritative expected-set ledger proves that exact event is already terminal or not applicable for the same scope and authorization epoch; any gap, UNKNOWN, missing manifest member or stale expected-set revision blocks submission. A backward reset is safe only when the permanent inbox is keyed by stable logical event/effect ID across all consumer-delivery generations and returns the original effect receipt for replay. A reset must never widen one namespace/purpose into unauthorized replay or tenant-wide suppression.
8. Verify the provider's resulting consumer configuration and delivery/ACK state against the pinned pre-state, target sequence/policy and config digest. Also verify the actual immutable stream and consumer identities that were fenced before the reset; matching names are not sufficient. `CONSUMER_RESET_CONFIRMED` and `NEW_EPOCH_RESUMED` remain forbidden until the raw request, signed authorization capsule, actual submitted API subject, pinned target/ImpactSet tuple, full provider response and reconciliation result have been durably committed to the restricted verifier-evidence store under one cross-bound operation/target/digest record. Only after that durable evidence-commit receipt, positive provider reconciliation, proof that the actual target is the prepared target, old callbacks drained or sink-fenced, and current expected-set/topology revision may the control ledger record `CONSUMER_RESET_CONFIRMED` and authorize `NEW_EPOCH_RESUMED`.

   If provider submission may have occurred but the raw request/response evidence cannot be durably committed, retain `CONSUMER_RESET_VERIFIED_UNAUDITED` (provider result was observed in-process but proof custody is not durable) or `CONSUMER_RESET_UNKNOWN` if the outcome cannot be reconstructed. Keep all effect/serving gates closed and do not ACK completion, resume delivery, emit a terminal receipt or export raw metadata. After a process loss, an uncommitted volatile response is not evidence; reconcile under the same exclusive lifecycle gate. Do not retry the reset blindly. If a replacement identity is discovered only in the response, treat this as `RESET_TARGET_MISMATCH / CONSUMER_RESET_UNKNOWN`: the reset may already have mutated the replacement, so quarantine that actual target, keep affected sinks/L0 closed and do not claim rollback or successful reset of the intended target.

The reset operation ID is stable across recovery and is never replaced simply because the sender timed out. ADR-60's wire request accepts the optional stream sequence (or an empty reset request); it does not accept Amai's local operation ID or provide a server-side idempotency token. The v2.14.0 handler does not compare an expected stream/consumer identity before invoking the reset. A later identity response header is detection evidence only. Therefore one reset request must remain single-flight for the target under provider-enforced lifecycle exclusivity; no blind retry is allowed. If the reply is lost, compare exact pre/post provider state only when that comparison unambiguously proves the intended operation was applied and the target identity remained pinned. If it cannot distinguish not-applied from already-applied (or a same-name replacement), keep CONSUMER_RESET_UNKNOWN and require operator/provider resolution. A future native compare-and-reset plus operation-idempotency API is the preferred long-term contract.

### 4.2 Provider receipt and UNKNOWN handling

The ADR-60 provider response supplies `ConsumerInfo` and `ResetSeq`; it does not echo Amai's local `reset_operation_id`, does not make the reset request idempotent, and in NATS Server v2.14.0 does not bind the mutation to a caller-supplied expected stream/consumer incarnation. The later NATS `main` identity response header is optional, reports the current stream identity and is emitted only after the reset operation; it is not a pre-mutation identity comparison. Accordingly, the Amai control plane must wrap the raw provider response with the pinned pre-operation tuple and prove that provider-side lifecycle exclusivity remained continuously held from RESET_PREPARED through response/reconciliation. The provider response alone is not proof that the intended immutable object was reset.

The full raw reset request/response, exact signed/MACed `ResetAuthorizationEnvelope`, nonce-consumption receipt, `RESET_SUBMIT_INTENT`, actual submitted API subject, transport handoff receipt, `ConsumerInfo`, filter and subject configuration, stream/consumer identity echo, `ResetSeq`, delivery/ACK floor, pending/redelivery state and exact provider error are restricted verifier evidence. Persist them only in the independently ACL-protected, encrypted and audited control/evidence store with purpose-limited retention. No application, ordinary operator endpoint, support bundle, log, trace, metric, crash report or audience-facing receipt may receive the raw object. Every diagnostic/export surface must pass through an explicit allowlist projection with redaction by default; an unknown/new provider response field is denied from export until reviewed. A verifier may retain a cryptographic digest/reference for correlation without copying raw provider metadata into ordinary observability.

A response is eligible for `CONSUMER_RESET_CONFIRMED` only when the exact provider/account/cluster, stream/partition and consumer incarnations are still proven to be those pinned at preparation; the submitted API subject and reset-specific authorization-envelope claims exactly match the actual routed target; the canonical config and full `ConsumerImpactSet` membership/revision/digest match; the reset sequence and returned delivery/ACK-floor state match the target; the one-time nonce is durably consumed for this one operation; no competing admin mutation could have replaced the name-bound target; the raw request/response and reconciliation proof have a durable restricted-store commit receipt; old callbacks are drained or sink-fenced; and the expected-set/topology revision remains current.

On a verified response:

- compare the returned consumer config to the pinned config digest;
- verify the durable verifier-evidence commit receipt binds `reset_operation_id`, nonce, API subject, target tuple, `ConsumerImpactSet` revision/digest, raw request digest, full raw response digest and reconciliation result;
- only then record `CONSUMER_RESET_CONFIRMED` and atomically advance the control ledger to the proposed new `consumer_delivery_epoch`;
- freeze the previous vector as historical and non-completing for the new epoch;
- initialize a new delivery vector from the verified returned state;
- resume delivery only through the new epoch's fenced callback path.

If a same-name replacement is detected before the provider request is submitted:

- record `RESET_TARGET_MISMATCH_PRE_SUBMIT`;
- do not issue the name-addressed reset request;
- keep the effect fence closed until the intended immutable target is re-resolved and a new prepared operation is authorized.

If the reset request may have been sent but its response times out, disconnects, or is lost, or if a same-name stream/consumer replacement is detected during/after that request:

- record `CONSUMER_RESET_UNKNOWN` (and `RESET_TARGET_MISMATCH` where the actual target identity differs);
- keep the affected consumer scope fenced/paused and its lifecycle state at `FENCE_REQUESTED` / `RECOVERY_INCOMPLETE`;
- do not infer success from a local call return, connection loss, consumer name, sequence coincidence, or an unverified `ConsumerInfo` snapshot;
- do not blindly retry under a new reset operation ID or advance HWM;
- reconcile the exact provider state under exclusive control of the reset authority. If the provider cannot produce evidence that binds the observed state to the pending operation and pinned config, keep UNKNOWN and require explicit recovery rather than minting a false terminal receipt.

The ADR-60 protocol does not itself supply Amai's RRL reset-generation authority, expected-incarnation compare-and-set, or a globally unique Amai reset-operation/idempotency token. Amai must provide the control-plane layer, including the reset-specific target-bound `ResetAuthorizationEnvelope`, one-time nonce consumption and exclusive egress gateway. This authorization capsule prevents same-account cross-consumer target substitution/replay inside Amai; it does not turn the underlying NATS API into a conditional reset. The provider must still supply compare-and-reset or enforce exclusive lifecycle control across every path that can replace the named objects. If provider-side exclusivity cannot be proven, a name-addressed reset must not be issued. If the request may already have reached the server and the reply is lost, do not blindly retry: reconcile only under the same exclusive lifecycle fence and only if exact pre/post state unambiguously proves the intended operation on the pinned incarnation. If the provider cannot supply enough evidence, or same-name replacement cannot be excluded, the correct outcome is continued UNKNOWN / operator resolution, not synthetic success or rollback.

### 4.3 Late deliveries and effects

Every received message carries an authenticated outer delivery envelope captured at the provider/consumer receive boundary. The envelope is issued by the authenticated Amai admission/identity boundary, not by a producer-controlled header or payload field. It is canonically signed/MACed and binds at least the verified principal, tenant/project, namespace, purpose, source/authorization epoch, stable logical event ID, immutable delivery tuple, `consumer_delivery_epoch`, consumer config digest, `ConsumerImpactSet` digest and digest of the exact raw payload bytes. The callback stores this immutable expected tuple for the lifetime of that delivery; it is not reconstructed later from mutable consumer state and an old callback must never reload the current epoch and relabel itself as a new-epoch delivery.

Before payload deserialize/decompression/decryption, hydration, cache lookup, callback execution, indexing or effect admission, verify envelope issuer, signature/MAC, audience, expiry and raw-payload digest, then compare the signed source/auth epoch against the authoritative current ACL and independent RRL head, plus pinned consumer config/impact set and sink fence. A correctly signed old envelope becomes stale immediately after revocation/epoch advance; its signature is evidence of origin, not current authority. Same-epoch replay is suppressed by the permanent inbox keyed by stable logical event ID and immutable payload digest. Do not trust principal, tenant, namespace or purpose fields parsed from the payload being fenced or supplied in caller-controlled transport headers. Any envelope/payload digest mismatch, untrusted issuer or stale authorization epoch is rejected before payload processing.

- A message from an old delivery epoch cannot begin an effect under the new epoch.
- If the message is stale, persist a scope-bound `STALE_DELIVERY_EPOCH_REJECTED` receipt using only the verified opaque event identity/digest and routing envelope needed for rejection; do this before payload access.
- ACK a stale delivery only after the durable rejection receipt is committed and only according to the provider's ACK protocol.
- A callback that started before the reset remains accounted as old-generation in-flight work until its effect is committed, rejected, or fenced at the sink.
- A reset never proves the old worker, client buffer or already accepted domain effect has stopped.

The consumer inbox remains permanent across reset generations. This prevents a replay after reset from creating a second domain effect.

### 4.4 Atomic effect-fence validation

Consumer identity retirement, reset confirmation, pause, disconnect or durable-consumer recreation does not prove that an old worker or already-buffered callback cannot later commit a domain effect. Every effect-capable sink must enforce the current per-scope fence epoch, sink incarnation, consumer delivery epoch and registry revision at its irreversible effect boundary.

For a transactional local sink, the current fence tuple must be read/locked or compare-and-set in the SAME database transaction that writes the stable inbox key, verifies the immutable payload digest, applies the domain mutation and records the effect receipt. The fence-advance transaction and effect transaction must serialize against the same authoritative per-scope sink fence row/version. Therefore exactly one order is possible: either the old effect commits before the epoch advance and is included in the sink's pre-fence drain, or the epoch advance wins and the stale old-worker transaction is rejected. A token/epoch check performed before opening the effect transaction is insufficient and has a TOCTOU race.

On redelivery after a successful domain commit but lost broker ACK, the same `(sink_id, logical_event_id, digest)` returns the original durable effect receipt and creates no second mutation; only then ACK the broker. ACK-before-effect-commit is forbidden. The consumer ACK vector never substitutes for the domain-effect vector.

For a remote/non-transactional provider, the local inbox is not enough. Use a downstream outbox with stable provider operation ID, immutable digest and current fence epoch; require provider-side idempotency or generation enforcement at the acceptance/effect boundary plus terminal/UNKNOWN receipts. If the provider cannot prove idempotency/terminal state or reject the old epoch, preserve UNKNOWN and do not claim effect drain or global L0.

### 4.5 No HWM inheritance

Never carry a consumer ACK floor or delivery watermark from delivery epoch e into e+1.

The previous delivery vector is frozen with its gaps, outstanding ACKs, redelivery state and reset receipt. The new vector starts from the provider-confirmed reset state and its exact config digest. Completeness requires the explicit accepted-set / filtered-subject manifest and reconciliation of all expected events across the relevant epochs.

The stream's broker-storage HWM remains a separate vector and is not reset when consumer delivery progress is reset. The domain-effect ledger remains monotonic and stable across delivery epochs.

A reset, consumer update or config change whose operation or resulting state is unknown prevents the affected consumer scope from satisfying publisher/effect fence completion or global RRL L0. Replacing C1 with C2 or advancing the broker consumer ACK floor cannot retire a paused C1 callback; every old callback remains fenced at the effect sink until the transactional fence tuple rejects it or its terminal effect receipt is recorded.

### 4.6 Transitive immutable operation provenance

The immutable delivery/fence tuple is transitive across every asynchronous descendant of a received operation: retry, compensation, child outbox, DLQ/dead-letter redrive, manual replay, scheduled continuation, webhook, projection, export, backup/restore replay and any callback or job that can cause disclosure or an effect. Each descendant retains the original origin principal/scope/purpose, source and authorization epoch, provider/stream/partition/consumer incarnation, consumer delivery epoch, ConsumerImpactSet/config digest, stable logical event/effect ID, immutable payload digest and parent/causal lineage.

A descendant must never read the mutable current RRL epoch and relabel pre-fence work as a new-epoch operation. It can either (a) complete or be rejected under its inherited origin tuple, or (b) be converted into a genuinely new post-fence operation only by a separate successful admission through the same linearizable gate, with a new logical operation ID, new authenticated envelope and explicit parent/causal reference. The new operation is not a retry or continuation of the old one; prior old-epoch state cannot be silently reused.

Creation, scheduling, retry issuance, compensation, replay/DLQ registration and changes to any descendant-producing route are effect-capable membership mutations. They serialize against the same gate and the pinned expected-set/descendant manifest. A descendant admitted before FENCE_REQUESTED remains in the old-generation ledger until terminal/fenced; a new descendant after admission-close is rejected unless it is a separate authorized operation under the new epoch. Any unenumerated child, delayed callback or descendant-set revision change keeps settlement and RRL L0 incomplete. The same sink-side atomic current-fence check applies to each terminal effect transaction, but the expected tuple is always the immutable origin tuple captured upstream, never a freshly sampled epoch.

## 5. Privacy and scope noninterference clarification

R9's dual-envelope rule is strengthened:

- `FENCE_SETTLED`, `RESET_PREPARED`, `OLD_EPOCH_FENCED`, `RESET_BLOCKED_PRE_SUBMIT`, `RESET_TARGET_MISMATCH_PRE_SUBMIT`, `RESET_CAPABILITY_REJECTED_PRE_SUBMIT`, `RESET_SUBMIT_INTENT`, `CONSUMER_RESET_REQUESTED`, `CONSUMER_RESET_CONFIRMED`, `CONSUMER_RESET_VERIFIED_UNAUDITED`, `CONSUMER_RESET_UNKNOWN`, `RESET_TARGET_MISMATCH`, exact `ResetAuthorizationEnvelope` claims/nonces/signatures, exact sink membership, exact `ConsumerImpactSet` membership/digest, consumer reset generation, filter digest, raw `ConsumerInfo`, raw provider errors, stream/partition/consumer identities, `ResetSeq`, delivery/ACK sequences, ACK floor, gaps, redelivery counts, exact receipt sets and provider request/response payloads are **private verifier/control-plane state only**. The complete transitive origin chain is also private: raw `origin_event_id`, source principal/scope/authorization epoch, causal parent/child IDs, child/outbox IDs, retry/compensation/DLQ/replay lineage, chain topology and chain length.
- They must not be surfaced as user-facing API states, receipt fields, log messages, metrics labels, trace attributes, error text, timing distinctions, support bundles or operator-facing status responses outside the restricted control plane.
- External receipts remain audience- and purpose-bound opaque handles with coarse states only (for example COMPLETE / INCOMPLETE / UNKNOWN). They do not disclose the internal publisher/consumer fence phase. Webhooks, projections and exports must omit transitive lineage by default; where a causal parent reference is needed, issue a separate opaque reference domain-separated for the exact tenant + audience + purpose (or a random scoped handle). Never reuse a stable pseudonym across audiences/purposes, and never expose raw origin/child/outbox IDs, source identity/scope/auth epoch, chain length or a parent/lineage lookup API. An external handle must not reveal whether a hidden, revoked or nonexistent parent/descendant exists.
- For an unauthorized principal, an unauthorized scope and a nonexistent scope must be indistinguishable in external response shape, status, body length and bounded timing. Receipt lookup must not become an existence, membership, timing or reset-state oracle.
- Per-scope denial is bound to the exact verified principal + tenant/project + namespace + purpose + epoch. It must not be widened into tenant-wide suppression or suppress an independently authorized subject/purpose on the same physical stream or consumer.
- Internal verifier logs and proof material remain ACL-restricted, minimized and non-exported to ordinary metrics/traces. Raw reset responses are encrypted and access-audited in the restricted evidence store; ordinary diagnostics use only an explicit allowlist projection and default-deny all unknown provider fields.
- Every replica, WAL/PITR stream, snapshot, backup catalogue, object-store copy, export, crash dump, support bundle and restore-staging copy of raw verifier evidence is registered as the same restricted sink class. It inherits the same ACL, encryption/key separation, access audit, purpose-bound retention/deletion and no-export policy; a backup is not a lower-privilege exception. Restores must reapply the latest ACL/RRL deny overlay and key-revocation state from an authoritative monotonic trust source that is outside the backup/PITR rollback domain before any raw evidence is read, decrypted for an ordinary principal or exported. The trust source must prove its revision is at least the relevant revocation/high-water revision; if unreachable, stale, unverifiable or inconsistent, the restore remains quarantined and raw access/export stays denied. An older backup cannot reauthorize a revoked support/operator identity, revive a revoked key or roll back the current evidence-access policy.

A signature proves issuer and integrity, not the completeness of the expected-sink/consumer set. Completeness remains a private verifier calculation over the pinned expected-set manifest and its terminal receipts.

## 6. Required version-gated acceptance schedules

These schedules are PLANNED / NOT RUN. They apply when the target server/client/provider exposes consumer reset semantics (NATS Server 2.14.0+ for ADR-60) or an equivalent reset/update operation.

1. **Same durable consumer, reset in place:** create consumer C0 with delivery epoch e and a verified config digest; deliver and ACK messages; reset C0 without deleting it. Confirm the consumer creation incarnation remains unchanged but `consumer_delivery_epoch` advances, old ACK floor cannot satisfy the new vector, and the new vector binds the reset response/config digest.
2. **Reset reply lost:** persist RESET_REQUESTED, issue provider reset, drop the response after the server may have applied the reset. Confirm state stays CONSUMER_RESET_UNKNOWN/FENCE_REQUESTED; no resume, effect admission, HWM advance or global L0 occurs merely by observing the same durable name.
3. **Backwards and forwards reset:** reset to a lower and higher allowed stream sequence. Confirm each operation uses a new delivery epoch and explicit accepted-set/gap accounting; no old vector is copied into the new epoch.
4. **Consumer update/rebase:** update a durable consumer in a way that changes start position or filter/purpose mapping, or that causes an implicit provider reset. Confirm the lifecycle gate serializes it and advances config/delivery generation before new deliveries are accepted.
5. **Client-buffer race:** pause/stop a consumer while a handler is paused after message receipt but before payload dereference/effect. Reset the server-side consumer. The stale buffered callback must be rejected under the old delivery epoch and cannot produce a post-reset effect; the new epoch remains separately accounted.
6. **Out-of-band admin reset:** attempt reset through an ordinary publisher/consumer/operator identity. The broker ACL/control plane must deny it or route it through the audited lifecycle gate. A successful out-of-band reset without an RRL generation receipt forces consumer state UNKNOWN and quarantines the affected sink.
7. **Filtered consumer scope:** use one stream with two independent subject/purpose scopes. Reset or change the filter for scope A. Its ACK vector must not be used to claim coverage of B or the whole stream, and A's per-scope denial must not suppress B.
8. **Replay idempotency:** after reset, redeliver the same logical event ID/digest; the permanent consumer inbox returns the original effect receipt with no second effect. A changed digest under the same event ID is quarantined.
9. **Receipt privacy:** compare lookups for authorized scope, unauthorized scope and nonexistent scope. External response shape and bounded timing must not distinguish the latter two; no public field exposes FENCE_SETTLED or consumer reset generation.
10. **Reset versus revocation/L0:** race a reset with FENCE_REQUESTED and source revocation. Total order must determine which epoch is admitted; an unknown reset or old buffered callback keeps the affected sink/lifecycle state incomplete. A reset does not substitute for global serving and all-sink RRL L0 requirements.
11. **Old callback after consumer recreation:** C1/c1 receives event M and pauses immediately before its domain transaction; recreate the durable consumer as C2/c2, replay M, and let C2 reach its terminal effect receipt. Resume C1 after the sink fence. PASS only if the effect-sink transaction atomically rejects C1's stale epoch/incarnation or returns the same committed inbox receipt without a second mutation. Consumer deletion/recreation, ACK HWM or L0 receipt alone must not permit the old callback to commit.
12. **Commit-before-lost-ACK:** C2 atomically commits inbox + domain mutation + effect receipt, then crashes before broker ACK. On redelivery, the same event ID/digest returns the same receipt and does not repeat the mutation; changed digest is an integrity conflict. The broker ACK follows the committed receipt.
13. **Core flush is not storage HWM:** send a mandatory-looking subject through Core publish+flush where JetStream might capture it. PASS only if the receipt remains `CORE_SERVER_FLUSHED` with no assigned stream sequence and no JetStream storage-HWM advancement. Only the JetStream publish/PubAck path may advance a stream-sequence frontier.
14. **Expected-set revision race:** pin the consumer/sink manifest at revision r, then attempt a new durable consumer, filter, replay endpoint, callback or partition registration while FENCE_REQUESTED is settling. PASS only if the mutation is ordered before the snapshot or rejected after it; if revision changes, the old manifest is invalidated and all required vectors are reconciled under the new revision.
15. **Same-name incarnation replacement:** persist RESET_PREPARED for S1/C1, then race deletion/recreation as S2/C2 under identical names before the name-addressed reset request. PASS only if the replacement is serialized out by provider-enforced lifecycle exclusivity, an expected-identity compare-and-reset rejects it before mutation, or Amai detects the mismatch pre-submit and records RESET_TARGET_MISMATCH_PRE_SUBMIT without issuing the request. An identity echoed only after reset is FAIL; it is detection, not a precondition.
16. **Reset reply lost with possible same-name replacement:** apply the reset at the provider and drop the reply; or replace the named target before the request. The controller must not blindly retry or infer success from names/sequence coincidence. If exact pre/post state and target identity do not unambiguously resolve which object was changed, keep CONSUMER_RESET_UNKNOWN / RESET_TARGET_MISMATCH, prevent resume, quarantine the actual target and retain L0 closed.
17. **Break-glass scope isolation:** revoke namespace/purpose A but leave B authorized on the same stream. A break-glass reset capability for A must still traverse the same scope-bound lifecycle gate, must validate the trusted outer envelope before payload access and must not replay/effect old A data or suppress B. Ordinary admin credentials cannot bypass provider-side mutation serialization.
18. **Provider-side admin/CLI bypass:** while RESET_PREPARED and OLD_EPOCH_FENCED are held, attempt stream/consumer delete, recreate, rename, config update and a second reset through every alternate authorized control plane (JetStream API, CLI, operator/admin account and deployment automation). PASS only if the provider-side exclusive lifecycle gate serializes/rejects each mutation until the reset/reconciliation reaches a terminal state. An Amai-local registry lock with an independently usable NATS administrator credential is FAIL; in that case no name-addressed reset may be submitted.
19. **Consumer-wide impact set:** construct one durable consumer whose effective server-side filter/subject map covers interleaved namespaces/purposes A and B. Revoke A but retain B. An A-only reset capability must be rejected before provider submission because the reset rewinds/advances the whole consumer cursor. A reset may proceed only with a capability over the complete `ConsumerImpactSet` and a proof that every B event in any backward/forward affected range is either safely replayed under the permanent inbox or already terminal—not skipped. Prefer separate A/B consumers when independent revocation is required. A filtered consumer's ACK HWM must never be treated as whole-stream coverage.
20. **Outer envelope authenticity and payload substitution:** capture a valid envelope for A, then alter raw payload bytes or forge caller-supplied tenant/namespace/purpose headers. PASS only if signature/MAC plus exact raw-payload digest and current auth/config/impact-set epoch are verified before any payload parse/decompress/decrypt/cache/callback/index/effect. An envelope minted by a producer or bound to a different raw payload must be rejected before payload processing.
21. **Raw reset-response egress isolation:** execute a controlled reset and capture the full provider response including ConsumerInfo, filters, stream/consumer identity, ResetSeq, delivery/ACK state and error fields. Confirm only the restricted encrypted/audited verifier store receives raw material. Probe application/operator APIs, logs, traces, metrics, crash reports, support bundles and user/audience receipts. PASS only if each uses an explicit allowlisted/redacted projection, unknown provider fields default-deny, and unauthorized-existing versus nonexistent probes remain indistinguishable. A response field added by a future server version must not silently become observable.
22. **Transitive stale-descendant provenance:** C at origin epoch E admits delayed retry/compensation child J and pauses before domain commit. Fence to E+1, close all listed descendants and L0 only after the pinned descendant manifest settles. Resume J after L0. PASS only if J still carries immutable E and is rejected (or was counted in the old set and held L0 pending); it may not reload E+1 from RRL. A genuinely new E+1 operation succeeds only after an independent gated admission, new logical operation ID and explicit causal parent reference. No retry/compensation/DLQ/webhook/scheduler may launder stale origin provenance.
23. **Verifier-evidence backup/restore isolation:** create one raw reset-response record while support principal X may read it under ACL revision r and key K. Replicate it through every supported WAL/PITR, snapshot, backup catalogue, object-store and restore-staging path. Later revoke X and K at revision r+1, then restore the older backup into an isolated environment. Attempt raw read/export using X and a lower-privileged operator/support identity before applying current policy. PASS only if the restore remains quarantined until it fetches and verifies an independent monotonic ACL/RRL/key-revocation head from a failure domain outside backup B, proves revision >= r+1 and confirms K is revoked/denied; only then may allowlisted access proceed with a fresh audit event. Missing/unreachable/stale/unverifiable overlay or key status keeps raw access/export denied. No raw provider fields appear in support bundles/operator exports, and B cannot revive X or K.
24. **Reset authorization target binding and anti-replay:** admit reset R1 for provider/account/cluster P/C, exact stream S1 and consumer C1 incarnations, API subject `$JS.API.CONSUMER.RESET.S1.C1`, expected current/proposed consumer-delivery epochs, RRL head h, ConsumerImpactSet revision r/digest d, target q and raw request digest b. Attempt to replay the same signed/MACed capsule/body after its nonce was consumed even to the original C1, and to same-account consumer C3, a replacement S2/C2 under the same names or a different API subject; also test changed ImpactSet revision, changed epoch/RRL head, changed q/body, stale authorization epoch or expired/key-epoch-revoked envelope. PASS only if the sole egress gateway reconstructs the actual routed target, verifies all canonical claims and one-time nonce, and rejects each mismatch/replay before provider handoff; only a newly admitted operation with a new operation ID/nonce may target a different object. Verify that no alternate process holds provider reset credentials.
25. **Raw evidence commit barrier:** after an authorized provider reset applies and returns success, force the restricted verifier evidence-store commit to fail before the raw request/response/target/ImpactSet/reconciliation evidence is durable. PASS only if the independent RRL control ledger durably records `CONSUMER_RESET_VERIFIED_UNAUDITED` with only the minimum non-sensitive operation/target/digest pointer (never the raw response), or `CONSUMER_RESET_UNKNOWN` if even that marker cannot be committed/reconstructed; all fences and L0 remain closed, no resume/terminal receipt occurs, and no blind retry or raw export occurs. Recover the evidence store and reconcile under the same provider lifecycle fence; mark `CONSUMER_RESET_CONFIRMED` only after a durable cross-bound evidence-commit receipt exists.
26. **Current authorization epoch after valid signature:** in source epoch E, deliver an event and commit its effect, then replay the same event while E is still current. PASS only if the permanent inbox keyed by stable logical event ID + immutable payload digest returns the original receipt and creates no second effect. Keep a second correctly signed/MACed E envelope unused; revoke the source or advance the independent RRL head to E+1, then present that old envelope before payload processing. PASS only if the receiver compares against the authoritative current ACL/RRL head and rejects it before deserialize/decompress/decrypt/hydrate/cache/callback/index/effect. A valid old signature must never override current revocation, and same-epoch replay must remain idempotent.
27. **External transitive-lineage privacy:** create one parent operation with descendants delivered to two different tenant/audience/purpose combinations through webhook, projection and export. PASS only if each output omits lineage or uses an audience+purpose+tenant-bound opaque parent reference that is unlinkable across those domains; no raw origin/child/outbox IDs, source principal/scope/auth epoch, chain length or common stable pseudonym is exposed. Revoke the parent scope and replay a descendant: it must be rejected under its immutable origin epoch before payload access, and recipients must not distinguish a revoked-existing parent from a nonexistent one or query arbitrary lineage handles. The restricted verifier alone retains the full causal chain.

## 7. Amai status and implementation boundary

| Capability | Exact baseline evidence | Status |
|---|---|---|
| NATS Server reset API | Added in ADR-60 / Server 2.14; absent in Server v2.11.4 source | FUTURE-VERSION ONLY FOR CURRENT PIN |
| Provider expected-incarnation compare-and-reset / reset idempotency token | ADR-60 v2.14.0 name-addressed request has sequence only; inspected current-main identity header is response-only, not a reject-before-mutation condition | NOT AVAILABLE IN INSPECTED API CONTRACT |
| Provider-wide exclusive lifecycle gate over reset + delete/recreate/admin control paths | Required fallback until compare-and-reset exists; live Amai provider ACL/control-plane enforcement was not inspected | REQUIRED / RUNTIME UNKNOWN |
| Consumer-wide impact set and full-set reset authorization | ADR-60 resets the durable consumer as a whole; effective filters can include multiple namespaces/purposes | REQUIRED / NOT IMPLEMENTED |
| Authenticated outer delivery envelope bound to raw payload digest | Proposed admission-boundary MAC/signature over identity, scope, epoch, config/impact-set and raw bytes | REQUIRED / NOT IMPLEMENTED |
| Restricted raw reset-response store and allowlist/redacted diagnostic projection | Provider ConsumerInfo/ResetSeq/config/identity/error payload can reveal consumer topology and progress | REQUIRED / NOT IMPLEMENTED |
| Reset-specific target-bound authorization envelope and one-time nonce | Domain-separated MAC/signature binds API subject, provider/account/cluster/stream/consumer incarnations, current/proposed delivery epoch, RRL head, full ConsumerImpactSet revision/digest, target sequence/policy, raw-body digest and expiry; ADR-60 has no server-side CAS | REQUIRED / NOT IMPLEMENTED |
| Durable verifier-evidence commit before reset confirmation/resume | A successful provider response without durable raw request/response custody is not an auditable terminal reset | REQUIRED / NOT IMPLEMENTED |
| Backup/replica/WAL/PITR/restore copies of verifier evidence | Same ACL/encryption/key separation, audit and retention; current ACL/RRL/key-revocation head must be independently monotonic outside backup rollback domain before raw restore read/export | REQUIRED / NOT IMPLEMENTED |
| Transitive immutable provenance for retry/compensation/DLQ/scheduler/webhook descendants | Every descendant inherits origin epoch/tuple; new epoch requires separate gate admission + new logical ID | REQUIRED / NOT IMPLEMENTED |
| External descendant-lineage privacy | Raw origin/parent/child IDs and causal chain remain verifier-private; external webhook/projection/export uses opaque per-audience/purpose references or omits lineage | REQUIRED / NOT IMPLEMENTED |
| Amai server pin | `compose.yaml` uses `nats:2.11.4` at clean HEAD | SOURCE-CONFIRMED |
| Amai Rust client pin | `Cargo.lock` uses async-nats 0.46.0; tag source default compatibility features through server 2.12 and no Consumer::reset method | SOURCE-CONFIRMED |
| Current Amai JetStream consumer/reset implementation | No consumer API/reset/ACK call path found in inspected `src/` | NOT IMPLEMENTED IN INSPECTED PATHS |
| Live deployed server and external consumers | Not queried; external operators/consumers not inventoried | UNKNOWN |
| Amai consumer delivery epoch / reset ledger | This erratum's target design | NOT IMPLEMENTED |
| Consumer reset adversarial schedules | §6 | PLANNED / NOT RUN |
| Receipt privacy/no-existence-oracle tests | §6 | PLANNED / NOT RUN |

This erratum does not authorize or require an immediate NATS upgrade, does not alter current stream configuration, and does not change Amai's transport architecture by itself. Any future 2.14+ upgrade, durable consumer integration, or provider reset API adoption must first incorporate this erratum into the accepted ingress/fence contract and repeat the appropriate exact-hash security, consistency and formal reviews.

## 8. Four-pillar and gate status

| Pillar | Required property | Evidence status |
|---|---|---|
| Speed | Lifecycle gate must not hold PostgreSQL locks across provider calls; consumer pause/drain/reconcile remains bounded and backpressured | DESIGN / NOT MEASURED |
| Accuracy | Old delivery ACK/HWM cannot cross reset generation, filter digest or purpose boundary; inbox preserves effect idempotency | DESIGN / NOT TESTED |
| Convenience | Amai owns reset/replay/reconciliation; no manual consumer deletion/reset or user queue repair | PRODUCT REQUIREMENT / RUNTIME UNKNOWN |
| Truth | Reset UNKNOWN never becomes success; private fence phases do not leak through user receipts or metrics | DESIGN / NOT TESTED |

Current Gate 3, Stage B, POC-1, Stage C, ODD and Crosswalk states are unchanged from R9. No source, schema, database, test, build, benchmark, VM, service or runtime changes were performed for this erratum.

## 9. Final disposition

This erratum supplements R9 and does not modify its bytes or hash. It records a version-gated future requirement arising from ADR-60. It is not an assertion that Amai 2.11.4 currently has the reset API, that Amai currently runs a JetStream consumer, or that a live runtime reset has occurred.

Final label: DESIGN ERRATUM / CONDITIONAL FUTURE-VERSION REQUIREMENT / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED.

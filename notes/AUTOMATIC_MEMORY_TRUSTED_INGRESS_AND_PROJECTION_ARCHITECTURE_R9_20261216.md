# Amai — Trusted Memory Ingress, Outbox Dispatch and Effect-Fence Architecture R9

**Date:** 2026-12-16  
**Owner:** H0 / Orin — sole Amai chief architect  
**Parent:** AMAI-20261111-8091f46a  
**Status:** DESIGN SUCCESSOR / PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED  
**Artifact:** AUTOMATIC_MEMORY_TRUSTED_INGRESS_AND_PROJECTION_ARCHITECTURE_R9_20261216.md

## 1. Executive disposition

R9 is an immutable, source-grounded successor to the isolated trusted-ingress R8 draft. It reconciles the R8 base and three H0 errata with the exact current Outbox/relay source path and the cross-role H2/H3 failure analysis.

The central correction is precise:

**A database row-lock query is not a durable Outbox claim, and a Core NATS flush is not a JetStream PubAck or a consumer/effect receipt.**

The current implementation performs a short PostgreSQL statement that selects pending rows with FOR UPDATE SKIP LOCKED and increments attempt_count. The statement completes before the NATS send loop. The row remains pending; no owner, claim generation, attempt identity or durable claimed state is recorded. PostgreSQL releases the row lock at the end of that statement transaction. A second relay can therefore select the same row while the first relay is still publishing.

The publisher then uses the Core async_nats::Client::publish path followed by Client::flush. JetStream streams are provisioned elsewhere in the same module, but the relay does not call the JetStream-specific publish API and does not receive a JetStream PubAck. The successful flush is a publisher-to-server barrier only. It does not prove durable stream storage, consumer delivery or business-effect completion.

R9 therefore fixes the protocol model in five separate dimensions:

1. **Durable row ownership:** one atomic PostgreSQL compare-and-set claim with stable logical Outbox identity and unique attempt identity.
2. **Dispatch admission:** a one-use generation-bound permit serialized against a fence request; no local epoch check followed by an unguarded send.
3. **Transport settlement:** explicit Core flush, JetStream PubAck, definitive pre-handoff rejection/abort and unknown outcomes.
4. **Closed-world sink containment:** exact, versioned membership/route/subscription snapshot and per-sink epoch receipts before revocation/forget completion.
5. **Effect completion:** independent consumer inbox, canonical database effect and remote-provider receipts. No publisher acknowledgement is promoted into an effect acknowledgement.

The R8 authority, consent, source-event, projection, privacy, RRL, sink-membership, restore/replay and M0/M1 rules remain in force unless a narrower clarification is stated here. R9 does not change Graph First, PostgreSQL canonical truth, the five graph authority domains, #358 relation semantics, ExecCtl authority or any implementation gate.

## 2. Scope, immutable inputs and evidence provenance

### 2.1 R8 family retained unchanged

The following artifacts are immutable inputs. R9 does not edit or replace them:

| Input | Exact fingerprint | Role |
|---|---|---|
| Trusted-ingress R8 base | SHA-256 ca3442307140534760369163c8f83f33cf82d6f83fde069fb5cf7e1d0b818b4d; 656 lines / 126,330 bytes | Original trusted source, projection, privacy and revocation architecture |
| R8 publish-attempt consistency erratum | SHA-256 42007714702d02d6b566b09d3c6bbfa55bd9dae63fcdba3528412ebcd654272b; 186 lines / 10,188 bytes | Durable PUBLISH_STARTED marker, attempt identity and DELIVERY_UNKNOWN |
| R8 sink-membership fence erratum | SHA-256 f09c7923d259f9a39151add1b5296d7e96c60429404e8edebc0f25a0f9bcbebf; 204 lines / 10,797 bytes | Closed-world sink registry, routes/subscriptions and pinned membership revision |
| R8 delivery-unknown recovery erratum | SHA-256 8786cf9c232ac8fa071500ee628089471e1fe04b7af52198482bc449a505dc8a; 256 lines / 15,543 bytes | Dispatch containment versus delivery certainty, independent registry recovery head and remote job terminality |

R9 is the current successor for the transport/claim/fence section. The remaining R8 provisions continue to apply: authenticated source and grant; K/S/F/A/P/O identity separation; PostgreSQL-first source acceptance and projection; separate D1/D2 authority; RRL deny-only recovery authority; source and consumer idempotency; exact scope/purpose binding; closed-world sink membership; privacy-preserving external receipts; and distinct revocation, retraction and physical-purge states.

### 2.2 Controlling Graph Core inputs retained unchanged

| Input | Exact fingerprint | Boundary |
|---|---|---|
| Graph Core DOD R2 | SHA-256 b6c7bc70ab94784917c36ed216e08245d7f30aa89fab66fad770875f6be40cc3; 1,238 lines / 250,774 bytes | DOD/SoA, immutable segmented CSR, ordered delta/tombstones, compaction and lifecycle |
| Graph Core typed contract R8 | SHA-256 d0e9bc38dfb42482e31c8db5232a2713b7fb05c535a3a7be5285cb68a9cd4baf; 1,228 lines / 171,784 bytes | Typed graph, evidence/currentness, source-cut, WMA and publication contract |
| Final architecture report R3 | SHA-256 8e56168232fe4356414d0f584c5be31e0c25df62e2b6366ce36dc35a47174e9a; 545 lines / 145,129 bytes | Five authority domains, retrieval admission, WMA and open owner decisions |

Graph Core DOD R2, typed Graph R8, Report R3 and Crosswalk R2 remain separate frozen artifacts. Crosswalk R2 D2 lines 201–386 remain PARTIAL / BLOCKED / NOT READ and are not used by this successor.

### 2.3 Exact code baseline and dirty-tree distinction

The source evidence was read from the clean isolated worktree:

- root: /home/art/.devspace/worktrees/agent-memory-index-50f26b9b
- HEAD: 50ef0d7cb012921f4440a651682d08869f03c1b1
- detached managed worktree; source-root baseline reported clean
- R8 base and its three errata are present in this worktree.

Exact relevant source fingerprints in that clean HEAD worktree:

| File | Lines / bytes | SHA-256 |
|---|---:|---|
| src/nats.rs | 92 / 2,959 | 658f7e1f7398acb680f2e238cce73bdf3740648a7a3b9c273ea9ad79782ccb55 |
| src/main.rs | 3,664 / 186,994 | 72b327a794474183f042926cf5eaecedf994b5f7c020bbd16afd52ba63063132 |
| src/postgres/postgres_memory_runtime.rs | 3,941 / 142,944 | b55f142b33c2dc62afdd28b29c6b210e8248602cbeb2a0c43e318beab243e9b8 |
| src/bootstrap.rs | 88 / 2,634 | 3b8172084316602630d20024b72de9a30a28538764b9864da8d22fee936c3a8e |
| src/maintenance.rs | 2,006 / 80,960 | f7392e622fb82a0d52923896cdcb8314c0baa47e70336045e35586c40dc8c831 |
| src/mcp.rs | 13,023 / 512,781 | 8ecee4f555389280a9d68264afdc575edf3e42bffd08ffcbc9e240595bc47533 |
| src/indexer.rs | 6,766 / 260,444 | 69df16a2dcff98553cbb26d31116c6de501c7c3715d66410c9743746fe86db99 |
| src/qdrant.rs | 997 / 35,498 | a885c43b04984c4a596de077634f391de6d515ad819ccfacedc775105a954b73 |
| sql/000_bootstrap.sql | 6,925 / 277,104 | f3c281032041c692ae2f7caa75abb2dcd42b3507425ddd4c075dba698822e433 |
| Cargo.toml | 64 / 2,325 | bcde3752eccbbb7211ac5c764b87b8a44da877f2a7b3dd70abdead578dac9b9f |

The canonical source checkout /home/art/agent-memory-index has the same Git HEAD but has a dirty working tree. In the inspected source set, src/main.rs, src/postgres/postgres_memory_runtime.rs, src/bootstrap.rs, src/maintenance.rs, src/mcp.rs, src/indexer.rs, src/qdrant.rs, sql/000_bootstrap.sql and Cargo.toml have local modifications; src/graph_core.rs and src/lib.rs are untracked.

The exact Outbox claim function, relay function, CLI branch, stream provisioning and Outbox table definition were independently read from the clean HEAD worktree. The corresponding dirty-tree diffs do not alter the inspected Outbox claim function, relay branch or Outbox DDL. Therefore the P1 race described below is present in the committed baseline, not only in the dirty canonical checkout.

The local canonical src/graph_core.rs snapshot is 1,395 lines / 49,543 bytes, SHA-256 4cb74fa26624e8ad8b1259231187e717bf55b2868edeb633c372964466e8fe80, and is untracked. It is not present in the clean HEAD worktree and is not a committed Graph Core integration. Its existence is recorded as a separate local candidate only; it is not implementation-stage or Gate 3 evidence.

No dirty canonical file was edited, reset, staged, committed or reverted while producing R9.

## 3. Source-confirmed Outbox path

### 3.1 Atomic initial write

In src/postgres/postgres_memory_runtime.rs, create_memory_item begins one PostgreSQL transaction, writes the raw event, MemoryItem and provenance, inserts six Outbox intents, then commits the transaction.

The six current intents are:

- ami.index.memory.lexical — index_lexical
- ami.index.memory.graph — index_graph
- ami.index.memory.embedding — index_embedding
- ami.index.memory.restore_summary — index_restore_summary
- ami.event.memory_item.created — fanout_created
- ami.event.memory_item.invalidate_cache — cache_invalidation

The six inserts occur inside that same transaction. This is a useful atomic intent boundary: the MemoryItem cannot commit without its six intent rows through this call path. It does not provide a complete expected-sink manifest, durable publisher ownership, transport confirmation or downstream effect completion.

The current schema stores an Outbox UUID, subject, delivery kind, delivery state, payload, attempt_count, error text and publish/ack timestamps. It allows pending, published, acked, failed and cancelled. It does not store a durable owner incarnation, claim generation, claim revision, unique publish attempt, dispatch-start receipt, transport type, stream incarnation/sequence or effect receipt in this table.

### 3.2 Current claim query

claim_pending_memory_write_outbox uses raw tokio_postgres::Client::query with a CTE:

- selects pending rows ordered by created_at;
- limits the batch;
- uses FOR UPDATE SKIP LOCKED;
- updates attempt_count;
- returns outbox ID, subject and payload.

It does not set delivery_state to claimed. It does not persist owner_id, owner_generation, claim_id, attempt_id or a lease. Its returned object is not a durable claim receipt.

The method receives Client, not a transaction reference. The inspected callsite does not begin a transaction around this query. The single statement runs as its own implicit transaction and releases the row locks when the statement transaction ends.

### 3.3 Current relay and status transition

relay_memory_write_outbox:

1. connects an ordinary async_nats::Client;
2. calls claim_pending_memory_write_outbox;
3. iterates the returned rows;
4. serializes each payload;
5. calls Client::publish(subject, payload);
6. on publish success, calls Client::flush;
7. after flush success, marks the Outbox row published;
8. on a direct publish error, marks the row failed.

The relay does not pass the outbox UUID as a NATS message ID. It does not set a JetStream-specific PubAck expectation. It does not use a durable owner/attempt CAS when marking published or failed.

The CLI caller located in the inspected source set is ObserveCommand::RelayMemoryWriteOutbox in src/main.rs. The inspected src/maintenance.rs, src/mcp.rs and src/lib.rs paths do not call this relay. This is a bounded source inventory, not proof that no external scheduler, operator or deployment unit invokes the CLI.

### 3.4 Confirmed P1 concurrent duplicate-selection race

The race requires two relay invocations; it does not require a process crash:

1. Relay A executes the claim statement and selects row O while its state is pending.
2. A's statement finishes. PostgreSQL releases its row lock at transaction end.
3. The update changed attempt_count only; O remains pending.
4. A begins the NATS publish/flush loop.
5. Relay B executes the same claim statement while A is still in that loop.
6. B sees O still pending, locks it and increments attempt_count again.
7. Both relays can publish the same logical O.

SKIP LOCKED prevents two transactions from acquiring the same row lock concurrently. It does not preserve ownership after the autocommit statement completes. attempt_count is telemetry, not a claim/fencing token.

This is a source-level P1 duplicate-dispatch race in the committed source baseline. The independent H2 and H3 mailbox analyses confirmed the schedule from the exact call-path facts. Their messages are advisory input, not exact-hash audit results or runtime reproductions.

### 3.5 Additional unknown-outcome window

In the current relay, a successful Core publish is followed by Client::flush(). If flush returns an error, the question-mark propagation exits before mark_memory_write_outbox_published and before the publish-error branch can record failed. The row therefore remains pending with an incremented attempt_count.

That state cannot distinguish:
- the server did not receive the message;
- the server received it but the flush reply was lost;
- the server received it and a matching stream captured it;
- the message reached a subscriber or downstream handler;
- no matching subscriber/consumer existed.

A later relay may retry the same Outbox row. Because the current relay does not supply a broker message ID and has no durable consumer-inbox proof in this path, duplicate dispatch/effect cannot be ruled out.

A direct publish error is currently marked failed. The code does not establish that every error is definitive proof of non-acceptance. The successor protocol must not promote a generic transport error into PUBLISH_FAILED without evidence that the broker did not accept the attempt.

## 4. Correct transport semantics

### 4.1 JetStream stream provisioning versus actual publishing

nats::ensure_streams uses a JetStream Context to create or retrieve:

| Stream | Subject filter | Retention |
|---|---|---|
| AMI_INDEX | ami.index.> | WorkQueue |
| AMI_RUNS | ami.run.> | Limits |
| AMI_EVENTS | ami.event.> | Limits |

This provisioning does not make every later publish a JetStream publish. A Core NATS publish to a subject that is covered by a stream may be captured by that stream when the live configuration matches, but the Core publisher does not receive the JetStream PubAck that identifies the stored stream sequence. Live stream incarnation, subject bindings and consumer configuration were not inspected here.

The current relay uses Client::publish plus Client::flush on async_nats::Client. It does not use the JetStream Context::publish API.

### 4.2 Four distinct evidence states

R9 requires the following distinctions:

| State | Meaning | Does not prove |
|---|---|---|
| CORE_SERVER_FLUSHED | Successful Core NATS flush barrier on the exact publisher connection; messages queued before that barrier have been delivered to the server boundary | Durable stream storage, subscriber delivery, consumer ACK or effect |
| JETSTREAM_PUBACKED | JetStream-specific publish returned a verified PubAck bound to exact stream incarnation/name and sequence | Consumer delivery, consumer DB commit or external effect |
| CONSUMER_ACKED | A durable consumer has committed its own inbox/effect transaction and then acknowledged the broker delivery | Completion of a separate remote provider effect |
| DOMAIN_EFFECT_COMMITTED | The named canonical sink's idempotent business effect is durably committed with its receipt | Completion of another sink or global fanout |

Core NATS is at-most-once. A successful flush is a server round-trip/handoff barrier for that connection; it is not a durable acceptance receipt and does not prove a subscriber processed the message. An absent matching subscriber may result in silent drop.

JetStream publishing is a different API and yields a PubAck with stream/sequence information. PubAck proves broker storage, not consumer processing. JetStream duplicate suppression using Nats-Msg-Id has a configured, bounded duplicate window; it is not the permanent business idempotency ledger. A durable consumer inbox remains mandatory beyond that window.

A future mandatory-delivery path must use the JetStream-specific publish API and await its PubAck, or define a different transport contract with equivalent authoritative acceptance evidence. It must not infer PubAck from Core flush.

### 4.3 Required transport choice

- Use Core NATS only for explicitly best-effort, ephemeral notifications whose loss is acceptable and whose effect is not a required member of a durable completion/fence set.
- Use JetStream for durable asynchronous work that must be replayable, accounted and delivered to consumers.
- Do not silently change a Core route into a durable-work route merely because the subject happens to match a JetStream stream.
- Do not use stream queue depth, stream existence, Core flush, attempt_count or the Outbox row UUID as a substitute for an exact publisher receipt.
- Do not use one global scalar acknowledgement watermark across independent streams/partitions. Each progress vector is bound to the exact provider/cluster incarnation, registry/topology revision and snapshot digest, stream identity/incarnation, partition identity/incarnation, and consumer identity/incarnation where applicable.
- Maintain separate progress vectors for broker storage acceptance, consumer delivery/ACK, and committed domain effects. A broker HWM never substitutes for a consumer/effect HWM. Each partition vector records highest_seen, highest_contiguous_terminal, explicit gaps, rejected/tombstoned IDs and outstanding/UNKNOWN attempts, plus the immutable expected-set or accepted-set manifest root used to prove coverage.
- Sequence numbers are meaningful only within their exact incarnation. Delete/recreate under the same stream name, restore/PITR, provider-cluster replacement, partition split/merge, or consumer recreation creates a new incarnation; never inherit the old HWM from a reused name. Cutover requires an authenticated old-incarnation terminal/fence receipt, exact new topology/registry revision and anti-rollback continuity against the independent RRL head. Missing partitions, open gaps, UNKNOWN attempts or a regressed/mismatched incarnation keep completeness false and recovery at RECOVERY_INCOMPLETE; RRL L0 remains pending when an unfenced path could still act.

## 5. R9 durable Outbox claim contract

### 5.1 Logical identity and attempt identity

Keep O, the logical Outbox publication identity, stable across worker restarts and publisher takeover. A retry of the same logical publication reuses O and its original logical claim.

Each physical dispatch attempt has a separate unique attempt_id. Publisher identity is attempt metadata, not part of O.

The logical publication key binds at least:

- outbox_id;
- target transport and stream identity;
- project/tenant, namespace and exact subject-scope;
- purpose and action type;
- grant or source-lineage target;
- revocation/source epoch;
- stable logical payload digest and schema/canonicalization version.

A changed digest, stream, target scope, purpose or action under the same logical O is a conflict, not a new retry.

### 5.2 Atomic durable claim

Acquire pending rows in one short PostgreSQL transaction:

1. select a bounded ordered set with FOR UPDATE SKIP LOCKED;
2. update each selected row from PENDING to CLAIMED in that same transaction;
3. allocate or resolve the stable logical claim_id;
4. persist authenticated owner_id, non-reused owner_generation, claim_revision, lease_until and attempt metadata;
5. return the exact committed claim tuple;
6. commit before any NATS/network call.

The durable claim is the state transition and compare-and-set, not the row lock itself.

Every renew, transfer, release, suppression, start and terminal update compares the exact expected state and the complete tuple:

(outbox_id, claim_id, owner_id, owner_generation, claim_revision, attempt_id where applicable).

The database must reject a stale generation or stale claim revision. attempt_count remains telemetry only.

Lease expiry determines when takeover may be considered. It does not fence an old worker and does not prove that process, socket, queued bytes or callbacks have stopped.

No PostgreSQL transaction or row lock is held across NATS, JetStream, Qdrant or remote-provider network calls.

### 5.3 Claim and attempt state machine

Recommended minimum states:

- PENDING — no active durable claim.
- CLAIMED — one stable logical claim and one current owner generation; no dispatch has started.
- PUBLISH_STARTED — one unique attempt is durably admitted and marked before the transport call. This is the one-use dispatch-start point.
- CORE_SERVER_FLUSHED — Core server-side flush barrier returned successfully for the same publisher connection and covered attempt.
- JETSTREAM_PUBACKED — exact JetStream PubAck recorded with stream incarnation/name/sequence.
- PUBLISH_FAILED / REJECTED_PRE_HANDOFF — definitive provider evidence that this attempt was not accepted.
- PUBLISH_ABORTED — only a pre-start claim that was fenced before dispatch and proven unable to send.
- DELIVERY_UNKNOWN — PUBLISH_STARTED exists but no authoritative transport result or safe provider-side resolution is available.
- CONSUMER_ACKED / EFFECT_COMMITTED — separate consumer/sink receipt states, not publisher states.

A process crash after PUBLISH_STARTED but before send may leave DELIVERY_UNKNOWN. This deliberately chooses conservative uncertainty rather than inventing a proof that no bytes were sent.

A session termination receipt proves that the old publisher can no longer initiate additional dispatch. It does not resolve an already-started delivery attempt. Do not relabel DELIVERY_UNKNOWN as PUBLISH_FAILED because the process disconnected or its lease expired.

An unknown attempt blocks creation of a new logical claim_id or outbox_id for the same operation. A takeover may continue only the same claim/O/stream/scope/epoch identity after the prior publisher generation is fenced. A new attempt_id is a new attempt under that same O, not a second logical publication. Where Core NATS provides no broker deduplication and downstream inbox/effect idempotency cannot be guaranteed, an unknown attempt must remain pending for reconciliation rather than being automatically resent as a new operation.

## 6. Dispatch admission, egress fencing and fence-completion LP

### 6.1 No TOCTOU epoch check

This is not a valid fence:

1. read current epoch;
2. compare a local token;
3. release the gate;
4. call publish.

FENCE_REQUESTED can win after step 2 and before step 4. A stale worker can therefore initiate a network send after the supposed fence.

Every PUBLISH_CLAIM, PUBLISH_START and FENCE_REQUESTED operation must participate in one linearizable per-scope compare-and-mutate gate. The gate includes the exact subject-scope, action/purpose, grant/lineage target, old epoch and gate revision. PUBLISH_START must atomically consume its one-use permit and durably record the exact publisher incarnation and attempt identity before the transport call.

Two valid implementation patterns remain:

- a shared external coordinator/egress gate that serializes start permits with fence and keeps each permit accounted through irreversible handoff; or
- a provider-enforced epoch fence that atomically rejects old-generation requests after its own LP and returns authenticated accounting for already accepted/in-flight requests.

Do not hold a PostgreSQL source-row transaction open across the network call merely to keep a local lock. The egress coordinator is a separate authority with explicit ordering, availability and recovery semantics.

### 6.2 Two fence points, not one

R9 makes the two phases explicit:

1. OPEN(epoch=e) → FENCE_REQUESTED(epoch=e): atomically close admission of new old-epoch egress, publisher and effect permits. This is the admission-close point. It is not the fence-completion point.
2. Every permit admitted before FENCE_REQUESTED remains in the frozen old-generation ledger until its dispatch/transport outcome is accounted. A worker paused after receiving a permit but before socket write remains capable of sending unless the shared gate or provider has fenced it.
3. FENCE_SETTLED is recorded only when the old-generation admission path is closed, no old permit can begin a later send, all started handoffs are settled or independently contained by provider-side fencing, and the exact participant/topology revision remains unchanged.
4. The RRL L0 deny point follows the complete serving, publisher and downstream effect-sink fence requirements in the R8 recovery erratum. A local FENCE_SETTLED receipt is one component, not global L0.

If a provider-side epoch barrier wins first and atomically rejects all old-generation requests, it can establish an earlier provider fence LP. The local process must still reconcile every attempt and every already-accepted asynchronous job. The provider barrier does not erase unknown historical delivery facts.

### 6.3 Handoff settlement outcomes

Each attempt records one of these outcomes with exact scope, epoch, publisher incarnation, claim_id, attempt_id and provider evidence:

- CORE_SERVER_FLUSHED — the Core connection flush barrier completed. It settles the publisher-to-server handoff only; it is not durable delivery.
- JETSTREAM_PUBACKED — the JetStream broker accepted and stored the message, with exact stream incarnation/name/sequence.
- REJECTED_PRE_HANDOFF — authoritative evidence proves no provider acceptance occurred.
- ABORTED_PRE_HANDOFF — the attempt was never started and a generation fence proves it cannot start.
- DELIVERY_UNKNOWN — the attempt started but its transport outcome cannot be proven.

A lost flush reply, timeout, disconnect or process loss after PUBLISH_STARTED is UNKNOWN unless an authoritative provider result resolves it.

A successful Core flush may settle the narrow publisher-to-server permit if it is tied to the same connection and all preceding sends are covered by that flush barrier. It does not close the accepted-message set, prove stream capture or prove delivery/effect. If the logical operation requires a durable accepted event or downstream effect, Core flush is insufficient.

A JetStream PubAck closes the broker-storage part only. Consumer delivery, consumer DB commit, remote provider execution and domain-effect completion remain separate.

### 6.4 When can a fence complete while DELIVERY_UNKNOWN remains?

The default is fail closed: an unresolved attempt keeps the scope pending.

The R8 recovery exception remains valid only when all of the following are independently proven:

- no old publisher incarnation can initiate or continue an old-epoch send;
- the exact closed-world sink registry snapshot is pinned by registry revision and snapshot digest;
- every serving, consumer, cache, replay, DLQ, provider and backup/restore path in that snapshot rejects the old epoch before payload access/decrypt/hydration/effect, or is verifiably removed/terminated;
- unknown attempts remain durably enumerated, never converted to FAILED or ABSENT;
- late messages receive a durable STALE_EPOCH_REJECTED receipt before broker ACK and before any payload access.

In that case the publisher-side FENCE_SETTLED receipt may be recorded even though the historical delivery outcome remains DELIVERY_UNKNOWN: the old publisher cannot dispatch again, and the complete pinned sink set rejects any late old-epoch message before payload access or effect. This local receipt is not the global RRL L0 commit. RRL L0 may commit only after the separate serving-gateway and every required downstream effect-sink fence/drain conditions from R8 are also satisfied. DELIVERY_UNKNOWN remains visible for reconciliation. If any unregistered, unreachable or unfenced sink could still act on the unknown message, publisher containment alone is insufficient and RRL L0 remains blocked.

## 7. Closed-world sink membership and recovery

R9 carries forward the R8 sink-membership and delivery-unknown errata as mandatory constraints:

- The authoritative registry includes all effect-capable paths: serving/retrieval/prompt gateways, streaming sessions, caches, background processors, JetStream consumers and durable subscriptions, DLQ/replayers/manual redrive, exports/webhooks, remote providers, backups, restore/replay handlers and any callback path capable of producing a disclosure/effect.
- Every register/remove/route/subscription/credential/consumer-group mutation is serialized against the same per-scope gate as FENCE_REQUESTED.
- FENCE_REQUESTED freezes exact membership and pins (sink_registry_revision, snapshot_digest), including each provider/cluster incarnation, stream/partition topology revision, stream/partition incarnation and consumer-group incarnation relevant to the affected scope.
- Every required sink receipt binds exact scope/purpose, old/new epoch, registry revision/digest, sink incarnation, terminal watermark and zero non-terminal effects. Where the sink is partitioned, the receipt carries its complete per-partition HWM/gap/UNKNOWN vector and the expected-set manifest root; a scalar maximum sequence or same-name stream lookup is insufficient.
- A count, queue-empty observation, health flag, route unregister or TTL expiry is not a membership or drain proof.
- An unreachable sink is complete only after its effect-capable session/route/credential path has actually been terminated and that termination independently verified.
- PostgreSQL PITR cannot silently roll the registry behind the independent RRL head. Revision/digest mismatch is RECOVERY_INCOMPLETE; affected serving, subscriptions, writes and effects remain closed until the complete current snapshot and all missing receipts are reconciled.

RRL remains a negative-only safety authority. It does not store raw payloads, issue positive capture grants, become a second Memory Core or replace PostgreSQL truth. Its monotonic recovery head must survive the supported PostgreSQL backup/PITR rollback domain.

## 8. Consumer and downstream effect contract

For every mandatory consumer:

1. receive an opaque O and canonical payload digest;
2. validate current source/grant epoch and exact sink registry revision before payload dereference/decryption/hydration;
3. validate exact project/namespace/subject scope, purpose, registry membership and schema;
4. begin one local transaction;
5. insert or resolve a unique consumer inbox receipt for (consumer_id, O, digest);
6. apply the local domain effect in that same transaction;
7. commit;
8. ACK the broker only after commit.

Same consumer/O/digest returns the original inbox/effect receipt. Same consumer/O with a changed digest is an integrity conflict. If the database commit succeeds and the broker ACK is lost, redelivery has no second business effect. The JetStream duplicate window is not the permanent inbox.

A remote provider or external side effect requires its own downstream outbox/idempotency boundary, provider operation ID, accepted-request watermark and terminal/unknown receipt. The local consumer inbox cannot make an external side effect atomic.

A late old-epoch message is rejected before payload access and receives a durable STALE_EPOCH_REJECTED inbox receipt. A stale message is not silently discarded and not allowed to mutate an effect sink.

No global COMPLETE status may be inferred from publisher flush, PubAck, consumer ACK, stream emptiness or one sink's receipt. Global fanout completion is the complete expected-set result over the pinned sink manifest and its terminal receipts.

## 9. Fanout group and projection receipts

The current initial MemoryItem transaction creates six Outbox intent rows. R9 requires a stable event_group_id and immutable fanout manifest binding:

- source MemoryItem/raw-event identity;
- exact schema and payload digest;
- expected logical delivery kinds/targets;
- stable Outbox IDs per logical target;
- project/namespace/subject scope and purpose;
- expected sink registry revision/digest where an effect fence applies.

A group is not complete because all six rows were inserted or published. Each required sink has its own receipt. Unknown or absent expected membership remains UNKNOWN, not zero.

Keep O_ingress, O_projection and any domain-effect Outbox distinct. Keep Qdrant projection receipts distinct from NATS transport receipts. Keep Graph Core publication receipts distinct from PostgreSQL source receipts and recipient/effect receipts. Never use one published boolean as an end-to-end status.

## 10. Qdrant is a separate projection/effect domain

The inspected structural code indexer uses a separate PostgreSQL/Qdrant staged-write path in src/indexer.rs and src/qdrant.rs. It has point-ID and alias advisory locks, a staged Qdrant upsert, alias revalidation and PostgreSQL reservation commit/rollback logic. It is not a NATS subscriber for the memory Outbox in the inspected call paths.

Do not treat that code-indexer path as a consumer receipt for the six MemoryItem Outbox intents. Do not reuse the Outbox published state to claim Qdrant visibility.

A memory-to-Qdrant projection, if/when implemented, needs its own stable projection operation ID, target collection/alias incarnation, expected point IDs/digests, staged-write receipt, post-write visibility/reconciliation state, compensation/orphan marker and terminal receipt. Its effect and rollback are separate from NATS broker acceptance. Current external/live Qdrant state and complete memory projection-consumer inventory remain UNKNOWN.

## 11. Graph Core and WMA integration boundary

Graph Core remains an Amai-owned typed projection and compute substrate, not canonical Memory Truth, ACL authority, provenance authority, source-event authority, task/lease authority or a sink registry.

The local untracked src/graph_core.rs candidate inspected in the canonical working tree implements an in-memory slice: typed 128-bit keys, scalar oracle, immutable segmented CSR/SoA, ordered bounded delta/tombstones, immutable generations, in-process RwLock head publication and Arc reader pins. Its own module header explicitly disclaims PostgreSQL source-cut adapter, ACL/currentness evaluator, WMA admission, durable journal, multi-process writer fence, distributed CAS, OS reclaim receipt and production CLI/retrieval wiring.

That file is untracked in the canonical checkout and absent from the clean HEAD worktree used for R9. It is not evidence that Stage B, Gate 3 or production Graph Core is complete.

The memory Outbox may eventually feed an admitted Graph Core projection, but the projection must consume only committed canonical source receipts and complete commit groups under the R8/R9 source/authorization contract. It must not publish a GraphGeneration from an incomplete feed, attempt_count, Core flush or unverified stream cursor. Per-stream/per-partition incarnation and applied HWM vectors remain distinct from source-commit frontiers and the target GraphGeneration CAS.

WMA remains dialogue-local transient activation over a fully admitted graph/source cut. It cannot grant truth, ACL, currentness, trust, relation authority, durable use or a replacement for missing source/consumer receipts.

## 12. Privacy and receipt disclosure

Retain the R8 dual-envelope model:

- Private verifier evidence may contain exact sink IDs, stream incarnations/sequences, attempt IDs, provider/consumer receipts, source principal, project/tenant/namespace, source and policy epochs, expected-vs-actual membership, failure details and replay lineage. It is protected by restricted ACL and minimized retention.
- External/user-facing receipts are separate audience- and purpose-bound opaque handles with coarse states such as COMPLETE, INCOMPLETE or UNKNOWN, a coarse time bucket and integrity commitment. They must not reveal provider names/IDs, subjects, stream/partition IDs, sequences/HWM, exact sink counts, topology, precise timestamps or high-cardinality logs/metrics.
- A valid signature proves issuer/integrity, not closed-world completeness. Completeness requires the authoritative expected-sink census, pinned revision/digest and required terminal receipts.
- Do not create existence/timing/fanout oracles through receipt lookup, error messages, logs, metrics, queue depth, fallback or partial status.

## 13. Required adversarial acceptance schedules

These are design requirements, PLANNED / NOT RUN. The independent oracle must be separate from production relay code.

1. Two relays select the same pending row. Exactly one durable claim CAS succeeds; the second cannot obtain the same owner generation/claim revision.
2. Relay A commits claim, pauses before send; Relay B attempts takeover. Expiry alone cannot allow B to send until A's generation is fenced.
3. A's SQL statement returns, its row lock is released, A begins publishing; B cannot see O as pending because the durable state is CLAIMED.
4. Old worker pauses after permit acquisition but before socket write; FENCE_REQUESTED closes new permits, while FENCE_SETTLED remains pending until the old attempt settles or a provider barrier blocks it.
5. FENCE_REQUESTED races PUBLISH_CLAIM/PUBLISH_START. Whichever wins the same gate revision determines admission; a stale local epoch read cannot authorize a later send.
6. PUBLISH_STARTED commits and the process crashes before send. Result remains DELIVERY_UNKNOWN unless authoritative proof establishes non-acceptance; no new logical O is minted.
7. Core publish succeeds and flush succeeds. Record CORE_SERVER_FLUSHED only; do not report JetStream storage, consumer delivery or effect.
8. Core publish succeeds but flush response is lost. Preserve UNKNOWN; do not mark failed or silently resend as a new logical operation.
9. Core flush succeeds but there is no eligible consumer/effect route. Core at-most-once semantics do not become durable delivery; mandatory work cannot be considered complete.
10. JetStream stores the message but PubAck is lost. Retry uses the same O/Nats-Msg-Id and consumer inbox; bounded broker dedup alone is insufficient.
11. Consumer DB effect commits and JetStream ACK is lost. Redelivery resolves the same inbox receipt and produces no second effect.
12. Consumer ACK before inbox/effect commit is forbidden and tested as a negative control.
13. Publisher disconnects after PUBLISH_STARTED. Session termination proves no future dispatch only; it does not rewrite delivery outcome.
14. A DELIVERY_UNKNOWN message arrives after L0. Every registered consumer rejects it before payload dereference and commits STALE_EPOCH_REJECTED before ACK.
15. Registry registration/removal/route/subscription/credential changes race FENCE_REQUESTED. Every change is ordered before the frozen snapshot or rejected after it.
16. One sink is missing, unregistered, unreachable or has a stale registry revision. L0 cannot claim complete membership; the operation remains REQUESTED/RECOVERY_INCOMPLETE.
17. Restore PostgreSQL to a registry snapshot behind the independent RRL head. Serving and effects stay closed until exact revision/digest and every required sink receipt are reconciled.
18. An asynchronous provider has accepted jobs before FENCE_REQUESTED. The provider receipt covers the accepted watermark and each job's committed/cancelled/fenced terminal state; any unresolved job keeps the scope pending unless provider-side epoch enforcement proves no later effect.
19. Six Outbox intents commit atomically but one required sink has no receipt. The fanout group is incomplete, not complete.
20. Qdrant staged upsert succeeds but its PostgreSQL reservation/alias publication fails. Its own orphan/compensation/visibility receipt is reconciled; no NATS or Graph Core receipt is substituted.
21. Same consumer/O with changed payload digest is quarantined as integrity conflict.
22. A fence for one subject/purpose does not suppress independently authorized subjects/purposes on the same physical sink.
23. An unknown delivery with incomplete sink membership blocks L0; with a complete pinned sink set and verified old-epoch rejection at every sink, safe containment may advance while DELIVERY_UNKNOWN remains visible.
24. Restore/replay after a newer revocation/forget tombstone cannot resurrect any MemoryItem, relation, summary, graph generation, cache or external sink copy.

25. Delete/recreate or restore a JetStream stream under the same visible name with a lower sequence, or split/merge its partitions. The new provider/stream/partition incarnation cannot reuse the prior HWM; old accepted IDs, gaps and UNKNOWN attempts must be terminally reconciled against the RRL head before cutover or L0.

Each test records expected durable state, forbidden network handoffs, forbidden payload reads and forbidden sink effects. Timeout, process exit, expired lease or queue emptiness never converts uncertainty into a successful terminal receipt.

## 14. Current implementation and authority status

| Capability | Current evidence | Status |
|---|---|---|
| Atomic MemoryItem + raw-event + six Outbox intents | One PostgreSQL transaction in create_memory_item | SOURCE-CONFIRMED |
| Durable Outbox claim ownership | No claimed state or owner/generation/attempt receipt in inspected schema/query | NOT IMPLEMENTED |
| Concurrent duplicate claim prevention | Statement lock ends before send loop; pending state remains | P1 SOURCE-CONFIRMED RACE |
| Core NATS relay | Client::publish + Client::flush | IMPLEMENTED IN SOURCE |
| JetStream provisioning | Three stream configurations created by ensure_streams | IMPLEMENTED IN SOURCE; live state UNKNOWN |
| JetStream PubAck in memory Outbox relay | Not present in inspected relay call path | NOT IMPLEMENTED IN THAT PATH |
| Outbox message ID / broker dedup | Outbox ID not passed as Nats-Msg-Id in inspected relay | NOT IMPLEMENTED IN THAT PATH |
| Consumer inbox and business effect receipt | No corresponding consumer/ACK call path found in inspected files | NOT ESTABLISHED |
| Exact closed-world sink registry at runtime | Design in R8 errata; live complete inventory not inspected | UNKNOWN |
| Qdrant memory projection consumer for these six rows | Not established; separate code-indexer staged path exists | UNKNOWN |
| Source-event trust and capture grants | R8 design requirement; no independent trusted ingress receipt established by this source audit | NOT ESTABLISHED |
| Graph Core in-memory candidate | Untracked local src/graph_core.rs only; absent from clean HEAD worktree | LOCAL UNTRACKED CANDIDATE |
| Graph Core production path / WMA admission | Explicitly disclaimed by inspected module header | NOT WIRED / NOT ESTABLISHED |
| Tests, build, benchmark, VM, database or live runtime proof for R9 | None performed | NOT RUN |

The current source paths do not establish that the six memory Outbox subjects have live subscribers, that the configured streams are present with the expected incarnation/retention, or that any consumer has committed the intended effect. No live stream, database row, broker, provider, sink, Qdrant or service state was queried for R9.

## 15. Gate, adoption and four-pillar status

R9 grants no source, schema, DB, migration, test, build, benchmark, VM, host, cgroup, service, runtime, release or deployment authority.

Current controlling product status remains:

- Graph Core + Memory/WMA is the primary Amai workline.
- Parent AMAI-20261111-8091f46a remains IN_PROGRESS under H0.
- Gate 3 remains NO-GO.
- Stage B implementation remains NOT STARTED / NOT ACCEPTED / NOT QUALIFIED.
- POC-1 remains PRE-EXECUTION HOLD.
- Stage C remains EXCLUDED.
- ODD-01..08 remain OPEN / NOT AUTHORIZED / NOT RUN.
- Crosswalk R2 D2 201–386 remains PARTIAL / BLOCKED / NOT READ.
- H2 #41 and H3 #332 retain their existing blocked task states, epochs and scopes. R9 does not resume or reassign them.
- No Graph Core or Memory authority is promoted by this document.

Four-pillar matrix for this design-only change:

| Pillar | Intended invariant | Evidence state |
|---|---|---|
| Speed | Durable claims must be short DB transactions; no network call under an Outbox row lock; bounded relay batches and backpressure | DESIGN REQUIREMENT / NOT MEASURED |
| Accuracy | One logical O maps to one stable claim; receiver inbox suppresses duplicate effects; ordering and exact sink set are explicit | DESIGN REQUIREMENT / NOT TESTED |
| Convenience | Amai performs relay, replay, recovery and projection internally; users do not repair graph/outbox/queues manually | PRODUCT REQUIREMENT / RUNTIME NOT VERIFIED |
| Truth | Core flush, PubAck, consumer ACK and domain effect remain separate truthful states; UNKNOWN is never rendered as success | DESIGN REQUIREMENT / SOURCE GAP CONFIRMED |

No numeric SLO, retry horizon, duplicate window, DB timeout, lease duration, batch size, queue bound or provider RPO is approved by R9.

## 16. Cross-role research and review status

The following mailbox inputs informed R9:

- H2 Atlas, message 13fbab9f-17ce-4df3-9cba-a24b69991af1: dispatch-admission LP versus handoff settlement; no epoch-check TOCTOU; unknown attempts prevent premature fence completion.
- H2 Atlas, message 9be46146-2124-4c49-84fe-9fc1a7a51682: distinguish CORE_SERVER_FLUSHED from JETSTREAM_PUBACKED; Core flush is a narrow server barrier, not durable delivery.
- H2 Atlas, message c79b4a50-0716-43f5-b7e7-3c5b35c0acb3: distinguish FENCE_REQUESTED admission-close from later fence-completion LP; account all old permits and paused workers.
- H2 Atlas, prior source refinement f8700fb7-0b9b-4f6f-a398-6f86a5426584: source-level concurrent duplicate claim schedule confirmed.
- H3 Logos, message 4637e568-0e9d-4d9c-9714-7c03c3289054: independent formal confirmation of the autocommit/SKIP LOCKED duplicate-selection schedule from the supplied source facts.

H0 acknowledged the H2 messages with separate durable mailbox notes. These are mailbox-only advisory contributions. They are not exact-hash file reviews, formal TaskCtl results, runtime validation or sign-off.

R9 now requires:
- H1 Mira: bounded privacy/red-team review of receipt disclosure, sink membership completeness, stale payload rejection and tenant/subject noninterference.
- H2 Atlas: bounded consistency/SRE review of durable claim CAS, Core-vs-JetStream semantics, publish attempts, FENCE_REQUESTED/FENCE_SETTLED, takeover and restore.
- H3 Logos: bounded formal review of the concurrency schedule, LP ordering, UNKNOWN state transitions, six-intent fanout and no-resurrection invariant.

No new helper TaskCtl task is created. Existing blocked task ownership, epochs, checkpoints, leases and quarantines are unchanged. Any replies received through mailbox remain advisory unless a separate exact-hash process is explicitly authorized and completed.

**Adoption rule:** after the successor bytes are stable, H0 must capture the exact SHA/line/byte fingerprint and obtain independent H1/H2/H3 review against that exact artifact. A changed R9 hash invalidates any prior exact-hash verdict. Owner adoption, ODD closure and implementation authority are separate later decisions.

## 17. Final disposition

R9 supersedes only ambiguous R8 transport/claim/fence wording with the source-reconciled protocol in §§3–10 and the acceptance schedules in §13. All other R8 requirements and its three errata remain in force.

Final label: DESIGN SUCCESSOR / PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED. The P1 duplicate-selection race is confirmed in the committed source baseline. The proposed durable claim CAS and two-phase egress fence are not implemented. Gate 3 and Stage B states do not change.

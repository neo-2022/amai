# Trusted Memory Ingress, Automatic Projection and Relation Lifecycle — H0 architecture draft

**Date:** 2026-12-15  
**Owner:** H0 / Orin — sole Amai chief architect  
**Parent:** AMAI-20261111-8091f46a  
**Status:** DESIGN ONLY / PROPOSED / NOT ADOPTED / NOT IMPLEMENTATION AUTHORITY  
**Purpose:** additive clarification to #304 and the existing Memory Core / Graph Core / WMA contracts. This note does not edit or supersede frozen DOD R2, Graph R8, Report R3, Crosswalk R2, #296–#304 or the AGOP protocol.

---

## 1. Executive decision

Amai must remain fully automatic in normal operation. Users do not create, edit, repair or delete graph vertices/edges, maintain indexes, compact storage, retry event deliveries, reconcile replicas or recover projections manually. Amai owns those operations internally.

The current implementation does **not** yet provide a complete automatic trusted-memory ingress path:

1. The inspected production INSERT into ami.memory_raw_events is inside create_memory_item. That transaction creates the initial MemoryItem and an event envelope from the same caller-supplied MemoryItemInsert. It is not an independent source-event acceptance boundary.
2. auto_memory_synthesizer scans a subset of those existing envelopes and creates a second derived MemoryItem. It is an envelope re-projection step, not initial capture from an ordinary conversation or connector.
3. No independent production chat-to-D1 or connector-to-D1 ingress was found in the inspected call paths. MCP amai_memory_remember is a separate D2 MemoryCard writer.
4. Generic CLI MemoryCommand::CreateItem does not bind or verify a human operator principal/capture capability. connect_admin proves a database service identity, not the person or source that authorized the record.
5. The auto-extract job is registered in the periodic maintenance scheduler and is also reachable through the CLI AutoExtract command. A scheduler-only stop would therefore be bypassable.

**H0 disposition:**

- Keep the existing D2 `amai_memory_remember` policy separate from M0: it is intended only for an explicit user-requested, source-attributed one-shot assertion; it has no deduplication, exactly-once or supersession promise; it must not be used for passive/background writes or automatic retries after an ambiguous outcome. This is a product/contract disposition, **not proof that the current dispatcher enforces one-shot behavior**. Its current guard-bypass defect remains: repeated explicit invocations may create multiple current/active cards, and no DB row audit was performed. Until the separate D2 writer correction is implemented and verified, the runtime must not claim safe one-shot/idempotent behavior; a successful `SAVED` result requires confirmed commit, while an ambiguous outcome is `OUTCOME_UNKNOWN`, not success or a safe retry.
- Do not treat caller-created raw-event envelopes as independently authenticated source events. H0's **policy decision** is an empty production M0 source allowlist until a trusted ingress receipt exists.
- Operational hygiene: pause/unschedule the periodic auto-extract job while the allowlist is empty. This pause is **recommended, not confirmed executed**; live service state was not observed.
- A shared fail-closed authority predicate inside the materialization service / database write boundary is mandatory, because periodic maintenance and the CLI both call the path. That gate is **not implemented or verified by this design**; a manual CLI invocation may still reach the current path until the separate correction is implemented and proved.
- Therefore distinguish policy from enforcement: `M0_ALLOWLIST_POLICY=EMPTY` is H0's decision; `SERVICE_GATE=NOT_IMPLEMENTED/NOT_VERIFIED`, `SCHEDULER_PAUSE=NOT_CONFIRMED`, `LIVE_SERVICE_STATE=UNKNOWN`. No one may claim that current runtime writes are mechanically blocked merely because this draft says they must be.
- Keep existing untrusted raw records intact and attributed; do not silently relabel, merge, delete or promote them. Keep them out of verified factual retrieval until their authority and permission are established. Apply the project's actual retention/forget policy to any legacy content for which capture consent cannot be demonstrated.
- The fail-closed persistence boundary must cover every initial writer that can create a raw event or a MemoryItem eligible for auto-extract/trusted factual serving, including `create_memory_item` itself and the generic CLI path. Gating only the extractor leaves its initial MemoryItem side effect exposed. Generic CLI raw-fact creation is denied until principal/capture authorization exists. The technical working-state `task/operator_write` route may remain separate, but it cannot gain raw-fact or source-authority status.
- Keep read-only diagnostics available where useful, but do not continuously scan an unauthorized population merely to report recurring no-op work.
- Preserve separate technical continuity and derived-summary paths only under their own authenticated source, scope, transaction and retrieval contracts.
- Do not connect current MCP remember to passive capture, background structured-fact writing or the CLI ApplyCardUpdate path.

This is a narrow correction to the memory ingress and projection lifecycle. It is not a change to Graph First, PostgreSQL canonical truth or the user's requirement for a fully automatic system.

## 2. Authority boundaries and vocabulary

The system must not collapse these separate concepts:

| Concept | Meaning | It does not prove |
|---|---|---|
| Source authenticity | Which principal, connector or issuer originated an event | Consent to capture, or truth of the assertion |
| Capture authority / consent | Permission for this source, scope, content class and purpose to be captured and processed | Truth or correctness of the content |
| Operation idempotency | Whether this request is a replay of the same requested operation | Whether a source event is authentic or semantically identical |
| Source-event identity | Which immutable event/revision an issuer emitted | A semantic fact slot or a MemoryItem ID |
| Projection identity | Which derived MemoryItem/result was materialized from a source receipt | A new source event or a new fact |
| Semantic fact identity | Which typed proposition/relation slot is being asserted under approved cardinality, qualifier and temporal rules | Request identity or source identity |
| Authorization/currentness | Whether this principal may read/use the current source, parent, edge and endpoint | Whether an event was historically accepted |
| Delivery identity | Which outbox event and consumer effect are being delivered/replayed | Global exactly-once behavior across arbitrary systems |

A non-empty source_event_id, message reference, artifact path, raw_capture enum, source_kind string, provenance row, service database connection or project membership is not by itself source authority or consent.

### 2.1 Preserve existing authority partitions

- PostgreSQL remains canonical durable truth for Memory Core.
- D1 MemoryItem / ami.memory_edges and D2 MemoryCard / ami.memory_relation_edges remain distinct authority, identity, revision and lifecycle domains.
- Graph Core is an Amai-owned typed projection and compute substrate; it does not become source truth, ACL authority, provenance authority or a task/lease authority.
- WMA is bounded, dialogue-local activation. It may affect transient candidate ordering, not truth, trust, ACL, retention, verification, source authority or durable usage scores.
- NATS / JetStream is the event/feed transport, not canonical truth.
- ExecCtl remains the task/lease/control authority.
- Qdrant, SQLite, vector caches and any retained GraphGeneration are derived accelerators.

## 3. Target end-to-end automatic flow

The normal product loop is:

1. A trusted host or registered connector supplies a source event to Amai. It binds the event to an authenticated principal/issuer, an approved project and namespace, an explicit source/capture grant, permitted purpose, current policy revision and a stable source-event identity.
2. A trusted client wrapper creates and durably journals an opaque operation retry identity before its first network call. The same operation identity and canonical digest are reused after timeout, process restart or lost acknowledgement.
3. Amai validates source identity, grant, scope, purpose, schema, currentness, revocation generation and replay constraints. The decision is based on server-verified identity and policy state, not caller-authored metadata.
4. A single PostgreSQL transaction accepts the immutable raw event, its operation receipt, its source-event receipt and any issuer-defined contiguous source watermark. This commit is the source-acceptance linearization point. The source is acknowledged only after that commit is confirmed or recoverable by the same operation identity.
5. An asynchronous projection worker reads only accepted, eligible, consent-valid and non-revoked source receipts. It extracts candidate memory objects, applies policy/scope and evidence rules, and performs verification/conflict checks.
6. In a separate PostgreSQL transaction, the worker commits the derived MemoryItem, its exact provenance, its durable projection receipt and the required outbox records atomically. Projection failure does not erase the accepted raw source event.
7. A separate publisher emits committed outbox records to JetStream. Durable consumers apply effects idempotently and acknowledge only after their own database effect/inbox commit.
8. Relationship extraction and mutation are a distinct M1 stage. It applies the approved #358 cardinality/qualifier/temporal/authority semantics and performs a canonical D1 or D2 relation write atomically. It is never inferred merely because an M0 MemoryItem exists.
9. G2 reads canonical relation truth through a bounded, coherent, read-only snapshot. WMA and Context Composer consume only the admitted cut and preserve source, trust, currentness, temporal and authorization witnesses.
10. Optional retained R1 GraphGeneration may be built later, only if measured whole-path evidence pays for its durable feed, cursor, replay, compaction, pin, reclaim and recovery costs.

Amai should manage extraction, relation updates, history, indexes, delivery, retries, compaction, recovery and consistency automatically. The user sees normal memory behavior, not these internal maintenance steps.

## 4. Identity and receipt model

Six identities remain distinct. A later implementation may use different physical table names, but it must preserve these semantics.

### K — operation / caller retry identity

K is an opaque high-entropy operation identifier created by the trusted host or connector wrapper. The client must persist K and its operation digest `D_op` before the first network call, then reuse the same K/`D_op` after restart or ambiguous delivery. `D_op` binds the complete request intent, not just the source payload.

The database must enforce the exact scoped unique key:

`(authenticated_principal_id, project_id, namespace_id, action_family, api_major_version, operation_id_K)`.

The trusted host/connector must journal K + `D_op` durably before first send and retain them across process restart, transport timeout and ambiguous commit. Minting a new K after an unknown outcome defeats lost-ACK reconciliation. Receipt retention must cover the complete permitted retry, manual-redrive, backup and restore horizon. After lawful payload purge, retain only the minimal permitted scoped anti-replay tombstone; if the replay horizon is unbounded, retain the fence indefinitely or retire the issuer/operation epoch.

Same scoped K and same `D_op` returns the original immutable operation receipt. Same K with a different `D_op` returns KEY_REUSE_CONFLICT and performs no second effect. A client must not mint a new K merely because the previous result is unknown.

`D_op` is a versioned canonical digest of all semantically material operation fields, including normalized request payload, source binding, authenticated principal/scope, purpose, grant and policy revision, action, expected-state preconditions and requested target. It excludes JSON-RPC IDs, tracing IDs, retry counters and generated arrival timestamps. It is not an identity by itself.

Keep `D_source` separate: it is the canonical digest of the immutable authenticated source envelope and payload (issuer, stream, incarnation, event ID/revision, causal metadata and canonical payload). Consent/grant state is recorded as immutable acceptance provenance, but is not mixed into `D_source`; a later policy revision must not make an unchanged source payload look like source equivocation. Same S + same `D_source` is replay. Same S + changed `D_source` is conflict. Same payload under two different authenticated S identities remains two distinct source events.

Every stored digest (`D_op`, `D_source`, assertion digest, projection digest and outbox/inbox payload digest) carries explicit metadata: digest algorithm, canonicalization/schema version, domain tag, scope/key namespace and digest-key ID/version. Use keyed, domain-separated, scope-bound HMAC for low-entropy or personal material; the key ID/version is comparison metadata, not part of K/S/A/P/O identity. During key rotation, a replay must be compared using the digest-key version stored on the original receipt (or a validated re-keyed alias). Never compare a newly keyed digest byte-for-byte against an old-version digest and call it source equivocation.

### S — authenticated source-event identity

S is derived from the verified issuer/source registry, not an arbitrary caller string.

The database must enforce the scoped source-event unique key:

`(registry_issuer_id, project_id, namespace_id, source_stream_id, source_incarnation, source_event_id, source_revision)`.

The authenticated identity/order coordinates are:

- issuer/source registry ID;
- project and namespace;
- source stream;
- source stream incarnation/epoch;
- source event ID;
- issuer-defined partition and sequence/offset, if and only if the issuer contract defines that ordering domain;
- per-entity/object incarnation and revision, kept separate from partition order.

If the issuer defines a unique partition sequence, enforce it separately as `(issuer, stream, incarnation, partition, source_sequence)`. Event ID, source partition offset and per-object revision are separate coordinates, not substitutes for one another.

If an issuer guarantees partitioned monotonic sequence numbers, a separate uniqueness coordinate may include issuer, stream, incarnation, partition and sequence. A contiguous watermark is valid only when the issuer contract guarantees that ordering domain. Do not use MAX(sequence) where gaps or out-of-order delivery are possible; maintain a gap-aware contiguous prefix. If the source has no ordered sequence contract, do not invent one.

Same S and same `D_source` is a replay of the same source event. Same S and a different `D_source` is a source-integrity conflict and must be quarantined or rejected. A later source revision is a new immutable event only when the authenticated issuer contract establishes causal progression. Event ID, partition sequence/offset and per-entity revision are not interchangeable. Do not infer cross-source equivalence from matching payload hashes. A replay returns the original acceptance receipt and original grant/policy provenance; it must not replace that provenance with a newer consent grant or retroactively authorize projection. If a transaction tentatively creates a new K receipt but discovers an existing S with conflicting `D_source`, the transaction rolls back the new K receipt as well as every other effect. Receipt lookup still rechecks the caller's authority to read the receipt.

For an ordered source partition, maintain separate frontiers: `highest_seen_sequence` (diagnostic maximum only), `highest_contiguous_durable_ingress` and `highest_contiguous_applied`. A partition watermark advances only across a complete contiguous prefix. A per-message-ACK source may acknowledge a later event while a gap remains only if its authenticated protocol explicitly supports ACKs with holes. A cumulative-offset source must not ACK beyond the earliest unresolved gap. If no issuer sequence/contiguity contract exists, omit the watermark and use only a proven per-entity revision/currentness contract.

### F — semantic fact / relation slot

F is owned by the approved #358 contract. It must include the exact normalized subject, predicate, object, qualifiers, valid-time interval, cardinality profile, authority domain and correction/predecessor semantics. Same subject+predicate alone is not a fact identity. Never deduplicate or supersede independent assertions merely because their text or payload digest matches.

UNKNOWN cardinality or missing qualifier/time information means no guessed supersession.

### A — immutable canonical assertion identity

A is the identity of one concrete canonical D1 or D2 assertion/edge version. Keep it separate from F: one semantic slot may have several historical assertions, independent source assertions or permitted set-valued members. A carries an immutable assertion ID, an incarnation/non-reuse boundary and an explicit revision. The database enforces uniqueness at least on `(project_id, namespace_id, authority_domain, issuer_or_authority_id, assertion_id, assertion_incarnation, assertion_revision)`. Same A key + same canonical assertion digest resolves the existing immutable assertion receipt; same A key + changed digest is a conflict. A later revision is append-only and accepted only under the issuer/authority's causal revision rule or an expected-predecessor CAS. A correction names the exact predecessor A and expected revision; it never identifies a predecessor merely by subject+predicate or by F alone. The authority domain (D1 MemoryItem/edge family or D2 MemoryCard/relation-edge family), scope and typed assertion ID are bound in the canonical row. #358 determines whether a new A may coexist, supersede an exact predecessor or must remain conflicted/held. Old A versions and their source evidence remain attributable; A is not K, S, F or P.

### P — projection receipt

P is the stable identity for a derived output, proposed as:

- accepted source-event receipt ID;
- projection kind;
- stable output key/ordinal.

The target MemoryItem ID is a foreign identity linked to P, not a source identity. The projection schema/version is retained as metadata or an explicit projection revision, not used as the sole dedup key; otherwise a projector upgrade can silently mint duplicate logical outputs. One event may later produce several stable output keys.

The database must enforce uniqueness for `(source_event_receipt_id, projection_kind, stable_output_key)`. Do not put only the algorithm/model version in this logical identity: a projector upgrade must not mint a second active MemoryItem for the same source/output. Store projection schema/algorithm version as receipt metadata or an explicit projection revision. A NOT EXISTS preflight and advisory lock alone are not the correctness boundary.

### O — outbox and consumer effect identity

O is a durable outbox ID allocated in the same PostgreSQL transaction as the logical effect/request and reused as the JetStream message ID on every publish retry. The row ID alone is not the logical uniqueness rule; the database also enforces:

- `O_ingress`: unique `(source_event_receipt_id, projection_request_kind, target_pipeline, stable_output_key)`;
- `O_projection`: unique `(projection_receipt_id, publication_kind, destination_or_consumer_contract, stable_output_key)`.

For either key, same key + same canonical payload digest resolves the original O; same key + different digest is a conflict. An ingress/projection retry must reuse the original `outbox_id` and must never allocate a new logical O merely because the previous publisher result is unknown. A projector/worker restart or a new operation K for the same accepted S cannot create a second logical O for the same target/output.

Each consumer keeps a durable inbox with unique `(consumer_id_or_group, outbox_id)` and the exact payload digest. One logical projection/event/output has one producer outbox identity O; each consumer has an independent inbox receipt for that O. A consumer applies its database effect and inserts that inbox receipt in one transaction, commits, then acknowledges JetStream. If the acknowledgement is lost, redelivery finds the inbox row and does not repeat the effect. If the effect transaction fails, the consumer does not acknowledge.

External side effects require their own consumer-side outbox/receipt boundary and destination idempotency/reconciliation contract. A database inbox alone cannot make an external API effect atomic. No global exactly-once claim is made across PostgreSQL, NATS and arbitrary third-party systems.

## 5. PostgreSQL-first acceptance and projection

H2's selected architecture is PostgreSQL-first, matching the current source-of-truth boundary:

### 5.1 Source acceptance transaction

Before writing, authenticate the request principal and issuer independently; resolve the data subject/account and any delegating principal; verify that the grant explicitly authorizes this principal/source to capture this subject's data for this exact project/tenant, namespace, source/event class and purpose; verify validity, schema, issuer key status and current policy/revocation generation. A source signature authenticates origin but does not establish subject consent. A user grant does not authenticate a connector. Both proofs and their binding must be checked before S is accepted.

Within one PostgreSQL transaction:

- insert or resolve the scoped K operation receipt and compare `D_op`;
- authenticate and bind issuer, principal, project/namespace, source enrollment, capture grant, policy revision, purpose and current revocation generation;
- insert or resolve the scoped S source-event receipt and compare `D_source`;
- append the immutable raw source event and persist its exact source/consent provenance;
- insert a durable `projection_requested` work/outbox record (`O_ingress`) in the same commit, so accepted raw input cannot be stranded without a discoverable projection work item;
- persist source partition/incarnation/order metadata where the issuer contract defines it;
- update the contiguous durable-ingress watermark only when the full prefix is closed. Keep highest-seen diagnostic position separate from highest-contiguous-durable-ingress and highest-contiguous-applied.

COMMIT is the logical linearization point for source acceptance (`I4 RAW_EVENT_ACCEPTED`). It means only that authenticated raw evidence and its projection work request are durably accepted; it does not mean MemoryItem projection, relation truth, indexing, verified fact or graph update succeeded. ACK the upstream source only after this commit is known to have succeeded **and** the configured PostgreSQL failover durability contract preserves acknowledged commits. A PostgreSQL COMMIT followed by an asynchronous failover or point-in-time restore that can discard acknowledged commits would violate the no-loss ACK promise unless an independent source replay journal remains available until reconciliation. If commit succeeds but the response/source ACK is lost, replay with the same K/`D_op` and S/`D_source` resolves to the original receipt; it does not create another event, replace the original grant or rerun projection. If the transaction does not commit, there is no acceptance receipt and the source is not acknowledged. If an event is rejected/quarantined, persist a durable terminal rejection receipt before giving the source protocol its negative ACK/terminal response.

Never return a stored receipt before rechecking the caller's authority to read it; otherwise idempotent replay becomes a cross-principal receipt disclosure path.

#### 5.1.1 Ingress and projection outcomes

Keep these as separate state machines; a source ACK, projection ACK and fact verification are three different events.

- `I0 RECEIVED`: request arrived; no durable acceptance is implied.
- `I1 AUTHENTICATED`: principal/issuer, source enrollment, project/namespace, purpose and explicit consent grant are verified.
- `I2 VALIDATED`: schema, K/`D_op`, S/`D_source`, source order, currentness and revocation fence have passed.
- `I4 RAW_EVENT_ACCEPTED`: the ingress transaction committed raw event + K/S receipts + provenance + `O_ingress`. Only now may the source receive a positive acceptance ACK. If the commit outcome itself is unknown, return `OUTCOME_UNKNOWN` and resolve with the same K/S; do not ACK or mint a new K.
- `I_REJECTED` / `I_QUARANTINED`: a durable terminal rejection/quarantine receipt records the reason before the source receives its protocol-defined negative terminal response.

Projection is separate:

- `P0 NOT_PROJECTED`: accepted source exists; no projection receipt is committed yet.
- `P1 PROCESSING`: ephemeral worker ownership only, unless a separately proven lease/fencing receipt is persisted.
- `P2 PROJECTION_COMMITTED`: unique P + MemoryItem + source provenance + all required `O_projection` records committed atomically.
- `P3 RETRYABLE`: projection rolled back or failed transiently; I4 remains accepted and retryable.
- `P4 PROJECTION_QUARANTINED`: a durable schema/policy conflict requires explicit remediation; no verified fact is implied.
- `P5 PROJECTION_RETIRED`: a later authorized source revision/revocation fences this output; history remains attributed.

A product message after I4 may say “captured as raw, unverified evidence; projection is pending”. It must not say “memory relation updated” or “fact verified”. A product message after P2 may say “candidate projection materialized”; it still does not mean M1 relation truth or verified fact. If a user-facing feature requires a MemoryItem to be queryable immediately, I4 alone is not sufficient; wait for P2 and preserve the candidate/unverified label.

### 5.2 Projection transaction

The projection worker reads only eligible accepted source receipts. Worker leases, FOR UPDATE SKIP LOCKED and advisory locks may distribute work, but they are not the integrity guarantee.

Before commit, recheck current project/scope authorization, grant purpose, consent/revocation epoch, source currentness, source revision and deletion tombstone under a transactionally effective fence. A preflight check performed before the projection transaction is insufficient. In one transaction insert:

- the stable projection receipt P, inserted under the scoped unique key and bound to the canonical projection digest;
- the derived MemoryItem and exact source provenance;
- required durable `projection_committed` / indexing / fanout outbox records (`O_projection`), distinct from the `projection_requested` ingress outbox (`O_ingress`), each under its logical uniqueness key.

P, the MemoryItem, its provenance and all logically required `O_projection` rows commit in this same transaction. There is no state in which a MemoryItem is reported committed without its P receipt, or P exists without its corresponding committed output. Same P key + same digest returns the original P and output; same P key + different digest is a conflict. The same-key/same-digest versus same-key/different-digest rule also applies independently to `O_ingress` and `O_projection`; a replay must return the original outbox ID, not allocate a fresh UUID.

If source permission was revoked after the queue scan, the transaction creates no derived item, projection receipt or outbox effect. If the projection transaction fails, the accepted raw event remains durable and retryable.

Same P/digest returns the original projection. Same P with a different digest is a conflict. An explicit authorized source revision creates a new immutable lineage and uses an approved correction/revision policy; it does not rewrite the old raw event.

### 5.3 NATS / JetStream feed

Do not synchronously dual-write PostgreSQL and NATS from the ingress request.

A publisher reads committed PostgreSQL outbox rows and publishes with stable O as Nats-Msg-Id. A JetStream PubAck proves broker storage, not consumer processing. If PubAck is lost, publish the same O again. JetStream delivery is at-least-once and its duplicate suppression has a configured bounded window; it is not the permanent, multi-day idempotency ledger.

Do not treat JetStream's broker sequence as source or business-effect order. For an order-sensitive source partition, keep an explicit source partition sequence and an explicit per-partition outbox sequence. Use one ordered publisher lane (or at most one outstanding publish per partition) where ordering is required; unrestricted SKIP LOCKED publishers may overtake each other. Consumers enforce their expected predecessor/sequence with a per-partition cursor/CAS before applying an order-sensitive effect. A late older message is recorded in its inbox and handled as stale/gap according to policy; it must not overwrite a newer effect. Independent partitions may proceed concurrently.

The durable consumer commits its inbox (consumer, O) and business effect together, then ACKs JetStream. A lost ACK causes redelivery; the inbox suppresses duplicate effect. A failed database transaction is not ACKed. Outbox and inbox retention/replay horizons must cover the permitted retry, dead-letter, manual redrive, backup and restore graph. If that horizon is unbounded, the anti-replay fence is retained indefinitely or the old issuer/operation epoch is retired.

If a source transport itself is JetStream, that stream is transport for this design: ACK its consumer only after the PostgreSQL source-acceptance transaction commits and the configured failover durability condition is met. JetStream PubAck alone is not Amai source acceptance.

### 5.5 Failover, backup restore and replay horizon

An acknowledged `I4` must survive the declared PostgreSQL failover/RPO contract. If a permitted failover or point-in-time restore can roll back an acknowledged source receipt, the source must remain replayable from an independent durable journal until reconciliation proves the K/S receipt exists after recovery. Without that source replay path, the system must not claim no-loss acceptance across that restore mode. The configured production replication mode, synchronous-commit policy, backup/PITR boundary and actual RPO are currently NOT_VERIFIED by this design.

A consumer restore must reconcile its database inbox/checkpoint with the JetStream durable cursor. Counterexample: the consumer commits an effect and ACKs O, then its DB is restored from a backup predating the effect while JetStream's cursor remains ahead; the broker will not redeliver the acknowledged message. Recovery must rewind/recreate the consumer cursor from its restored DB checkpoint or replay the retained canonical PostgreSQL outbox to rebuild the missing inbox/effects. Keep producer receipts/outbox and consumer replay material through the declared backup/restore and redrive horizon; if the horizon is unbounded, retain the anti-replay floor indefinitely or retire the old source/consumer epoch.

A raw event, its acceptance receipt and the `O_ingress` projection request must be part of the same PostgreSQL consistent backup/restore unit. Projection receipts, MemoryItems, provenance and `O_projection` likewise require a consistent recovery/replay rule. A restore that finds missing receipt/outbox/effect counterparts is RECOVERY_INCOMPLETE: do not advertise CURRENT/COMPLETE or advance a watermark past the missing group. Reconcile from a surviving trusted source journal/canonical outbox before serving.

No retention duration or RPO is selected here. The longest permitted path through client retries, source retention, outbox, broker redrive, consumer inbox, backups and manual recovery determines the replay horizon; a short JetStream duplicate window is not a retention policy.

### 5.5.1 Digest-key rotation and restore comparison

Each receipt stores `(digest_algorithm, canonicalization_version, domain_tag, scope_key_namespace, digest_key_id, digest_key_version)` with its digest. During normal rotation, the verifier computes the incoming canonical digest using the key version attached to the existing K/S/A/P/O receipt, or compares a precomputed alias produced by a controlled re-key migration. It must not mint a new logical event/output because the active HMAC key changed.

A re-key migration must preserve the prior comparison path until every receipt through the replay horizon has either (a) a verified new-key digest alias committed, or (b) its old key retained in a verify-only HSM/key-service role. Do not purge old key material while any supported replay may require it. If an old key is compromised, do not accept ambiguous old-epoch retries as new events: re-authenticate from a trusted source journal or retire that source/operation epoch and reject late old-epoch messages. If payload bytes have already been lawfully purged and cannot be re-HMACed, retain a scoped non-content comparison tombstone plus the old verify-only key, or retire the epoch; never silently treat an unverifiable replay as a new event.

### 5.5.2 Independent revocation recovery authority

PostgreSQL remains canonical for ordinary Memory Core facts and source receipts, but a tombstone stored only in a PostgreSQL timeline that can itself be rewound is not a sufficient no-resurrection anchor. Introduce a narrowly scoped **Revocation Recovery Ledger (RRL)** as a negative-only safety authority. It is not a second Memory Core, does not store raw payloads or positive facts, cannot grant access, and cannot authorize capture. It stores only minimum opaque, scope-keyed subject/grant/lineage references, typed deny action, monotonic generation, stable operation/tombstone identity, policy reference and integrity metadata.

The RRL accepts only two typed operations, never an arbitrary caller-defined deny:

- `GRANT_REVOKE`: only the authenticated grant owner or an independently authorized revoker may target the exact opaque grant ID, subject, project/tenant, namespace, source class and purpose. It stops future acceptance/projection under that grant and suppresses only objects whose sole current authority derives from it. Independently authorized objects are not suppressed merely because they share a tenant.
- `USER_FORGET`: only the authenticated data subject or a verified delegate may target that subject's exact project/namespace/purpose scope and the corresponding source lineage/descendants. It must not delete unrelated users' data or independent assertions merely because they share a namespace.

The operation receipt binds authenticated actor, action type, exact scope and target. Same K + same `D_op` returns the same receipt and generation; same K with a different action, subject, grant, scope or target is a conflict. An unauthenticated caller cannot create a tombstone for another subject/grant. Negative-only does not mean unrestricted negative writes: RRL append authority is itself a privileged write boundary. Absence of a tombstone never constitutes a positive grant.

Use one opaque subject-scope token for the exact `(tenant/project, namespace, data subject)` authorization boundary, plus explicit typed authorization coordinates on every permit/fence: `action_type` (`GRANT_REVOKE` or `USER_FORGET`), `purpose`, exact `grant_token` for GRANT_REVOKE, and exact target subject/source-lineage token for USER_FORGET. The logical scope is therefore not merely a subject ID or tenant ID: every P2 permit, EGRESS_CLAIM, PUBLISH_CLAIM, remote-effect claim, sink policy and drain receipt binds tenant/project, namespace, opaque subject token, typed action, purpose, grant/lineage target and epoch. `GRANT_REVOKE` also binds the exact grant ID and source class; `USER_FORGET` binds the subject-scope and all source lineages/descendants covered by the authenticated request. The canonical PG `scope_policy` row is keyed by this exact subject-scope, not by the whole tenant. If one outbox item fans out to multiple independently authorized subject/purpose scopes, create separate per-scope publication/effect claims or one atomic fanout group with a complete scope set; never widen a single claim to the union without checking every member. During L0 a grant-specific revoke may temporarily fail closed for that one subject-scope while the stable set is reconciled; after the barrier, objects with a separately verified independent authority may remain available. Unrelated subjects and tenants remain ACTIVE. This conservative temporary scope lock avoids disclosure races without turning a single-user forget into a tenant-wide denial.

Use opaque, per-scope pseudonymous tokens; do not store raw subject IDs, email addresses, source event IDs, payloads, searchable snippets or globally stable cross-tenant correlation keys. Bind each opaque token to its own key namespace/domain. Receipt and status disclosure is limited to the initiating authenticated subject or authorized delegate; do not reveal object existence, descendant counts, sink inventory or per-object IDs. Identical authorized forget requests should return the same operation semantics whether or not matching content exists. User-visible status is coarse and does not become an existence/timing oracle.

The RRL must commit on a durability/failure domain independent of the PostgreSQL backup/PITR timeline and expose an append-only, monotonic per-scope sequence with a durable receipt. Its acknowledged head must survive the supported restore/recovery model (for example, quorum-durable independent replicas plus immutable recovery archive). A local file or table in the same PostgreSQL cluster/backup set does not satisfy this requirement.

Candidate implementations to compare after the interface and failure model are approved (no dependency is selected here):

- **etcd 3.7 quorum KV/Txn + independent immutable recovery archive.** A plausible fit for per-scope compare-and-swap, monotonic revision and linearizable reads: its official API contract states KV operations are durable/strictly serializable, and the transaction API atomically evaluates comparisons before applying writes. Its Watch API is not linearizable and can be delayed without a strict upper bound, so watches are propagation only; read/effect gates must use a current linearizable KV operation or a separately proven acknowledged invalidation lease. TTL leases detect liveness and expire attached keys, but they are not the PostgreSQL commit fence; the PG scope-row L1 barrier remains mandatory. etcd snapshot restore can rewind revisions, so the latest acknowledged RRL head still needs a recovery anchor outside that snapshot/cluster timeline. [etcd API guarantees](https://etcd.io/docs/v3.7/learning/api_guarantees/), [etcd transactions](https://etcd.io/docs/v3.7/learning/api/), [etcd disaster recovery](https://etcd.io/docs/v3.7/op-guide/recovery/).

  **Version gate:** do not freeze a dependency against the initial 3.7.0 announcement. As of 2026-12-15, the latest published 3.7 patch identified in the official release channel is v3.7.4 (2026-11-18; v3.7.5 remains TBC in the changelog). If etcd is selected later, re-check the supported patch, security advisories, Raft/snapshot recovery behavior and Go/dependency updates at implementation time; qualify the exact binary and restore procedure rather than writing “etcd 3.7” as an unversioned guarantee. [etcd v3.7.0 announcement](https://etcd.io/blog/2026/announcing-etcd-3.7/), [etcd v3.7 changelog](https://github.com/etcd-io/etcd/blob/main/CHANGELOG/CHANGELOG-3.7.md), [etcd v3.7.4 patch release](https://etcd.io/blog/2026/nov-17-patch-release/).
- **A dedicated PostgreSQL control cluster.** Easier to express typed operation receipts, unique idempotency keys, per-scope generations and audit queries using familiar SQL constraints/row locks. It must have an independently operated replication, credential, backup/PITR and restore failure domain from Memory Core PostgreSQL; merely adding another database/schema/cluster under the same rollback boundary is insufficient. It still needs an independent immutable recovery anchor for acknowledged tombstones.
- **Append-only/WORM archive.** Useful as a disaster-recovery anchor and audit proof, but not alone a live linearizable read/compare-and-swap gate. Pair it with a quorum control plane rather than letting an asynchronous archive or a local watch authorize serving.
- **NATS JetStream.** Retain it as the event/feed plane, not the RRL authority. At-least-once delivery, per-consumer ACK cursors and bounded publication deduplication are not an atomic current-head compare-and-swap/deny gate.

No choice or RPO is selected here; these are candidate contours and acceptance constraints, not new product dependencies.

#### Two-store revocation barrier and projection fencing

There are two distinct linearization points; the protocol does not pretend that PostgreSQL and the RRL share a distributed transaction.

**Shared per-scope gate mutation.** Each exact subject-scope has a gate tuple `G=(state, epoch, revision)`. P2 permit `ISSUE`/`CLAIM`, `EGRESS_CLAIM`, `PUBLISH_CLAIM`, `PUBLISH_START`, `SINK_EFFECT_START`, `REMOTE_EFFECT_START` and the transition to `FENCE_REQUESTED/FENCING` all participate in the same linearizable compare-and-mutate order on this exact tuple. P2 ISSUE atomically compares `ACTIVE(e,rev)`, increments `revision`, and stores the unique logical `ISSUED` permit in the same RRL transaction. P2 CLAIM atomically compares the then-current `ACTIVE(e,rev)`, validates the unique permit is still `ISSUED` and bound to this K/P/scope/grant/kind, increments the same gate `revision`, and stores `CLAIMED/IN_FLIGHT` plus its signed receipt in that same transaction. EGRESS_CLAIM, PUBLISH_CLAIM, PUBLISH_START and SINK_EFFECT_START each compare ACTIVE plus the current gate revision, increment that same revision and store their unique admission/start receipt atomically. The revoker's FENCE_REQUESTED CAS changes this same tuple; it cannot race successfully with any admission/start that used an older revision. The revoker atomically compares the current gate revision, increments it and changes state; this fences every unclaimed P2 permit, EGRESS_CLAIM and PUBLISH_CLAIM. A compare-only read of ACTIVE(e) combined with writing only a separate permit/claim key is insufficient: any admission and revocation could both pass a stale compare and commit independent keys. The gate revision must itself be mutated by P2 ISSUE/CLAIM, EGRESS_CLAIM, PUBLISH_CLAIM and FENCE_REQUESTED/L0 so all admission/fence operations have one serial order.

**Pre-L0 serving drain (`FENCE_REQUESTED`).** The authenticated GRANT_REVOKE/USER_FORGET operation first changes the exact RRL scope from `ACTIVE(e)` to `FENCE_REQUESTED(e+1)` using the same gate revision CAS. From that commit onward, no new read authorization, EGRESS_CLAIM, P2 permit ISSUE/CLAIM, PUBLISH_CLAIM/PUBLISH_START, SINK_EFFECT_START/REMOTE_EFFECT_START, consumer-effect admission or new P2 claim may be admitted for the affected scope. Every downstream effect sink begins its own exact-scope drain/fence: a sink with a database serializes existing effect transactions against its local `sink_effect_policy` row; a remote service must provide a current epoch fence or have its effect credentials/route disabled and in-flight calls terminated/confirmed. This is a request/pending state, not yet `REVOCATION_ACCEPTED` or `FORGET_ACCEPTED`.

Each serving/egress gateway maintains an exact subject-scope egress gate. A response must obtain a durable one-use egress claim while the RRL gate is ACTIVE; the gateway holds its local egress critical section from final authorization through the irreversible handoff of the response bytes to the transport. For a streaming response, the claim remains in flight through the final chunk or until the stream is explicitly terminated and the transport confirms closure. On `FENCE_REQUESTED`, gateways reject new egress claims, drain already-claimed sends to their transport handoff, or cancel/close those streams and verify closure. Each gateway returns a durable, signed drain acknowledgement bound to the exact opaque subject-scope and new epoch, confirming zero active pre-fence egress claims and no queued response that can still be handed off. Bytes handed to transport before the drain acknowledgement are pre-L0 disclosure and cannot be recalled.

The revoker commits L0 only after every serving gateway has acknowledged full request/egress drain, every publisher has settled/aborted its pre-fence PUBLISH_STARTED attempts (reserved but unstarted claims are fenced), and every downstream effect sink/provider has acknowledged its fence/drain, or the relevant node/provider has been removed from routing and its active network/session/credential path forcibly terminated with proof that no read disclosure, publish call or sink effect can continue. A DB-backed sink returns a local per-scope row-fence receipt after its old effect transactions commit/roll back and no old-epoch effect can begin; a remote provider returns a durable epoch/retraction fence receipt or a verified transport/credential shutdown with no in-flight calls. Merely marking a node unhealthy or allowing a local permit TTL to expire is insufficient. If any gateway or effect sink cannot be proven drained/fenced/disconnected, the scope remains `FENCE_REQUESTED`; it is unavailable for new reads/effects, and the user-visible operation remains `FORGET_REQUESTED`/`REVOCATION_REQUESTED`, not accepted/complete. This creates a finite drain obligation without allowing any response handoff or downstream effect after L0. Previously committed sink objects remain subject to the later stable descendant enumeration and per-sink tombstone/purge receipts.

**L0 — RRL deny point.** After the pre-fence full request/egress drain, every PUBLISH_STARTED attempt has settled/aborted or its network session is verifiably terminated, every reserved-but-unstarted PUBLISH_CLAIM is fenced, and every downstream DB/remote effect fence described below is committed/acknowledged, a linearizable RRL transaction changes the exact scope from `FENCE_REQUESTED(e+1)` to `FENCING(e+1)`, appends the durable typed operation/tombstone receipt and records the final serving/effect fence. It also fences every still-`ISSUED` permit for epoch `e`; pre-L0 `CLAIMED/IN_FLIGHT` operations remain tracked and subject to L1. No new or renewed permit, nor any new claim, is possible after `FENCE_REQUESTED`, and no scope can return to ACTIVE without an explicit authorized recovery decision. A claim that commits its gate revision first is admitted pre-fence work; a fence transition that wins first prevents the claim, even if the permit expiry timestamp is still in the future. At `FENCE_REQUESTED`, new read admissions, response-release claims, publish and consumer-effect admissions are already denied. At L0, affected reads/serving are confirmed fenced and no old-epoch response release remains possible. A grant revoke fences only the exact grant-derived objects; a user forget fences the exact subject/source-descendant scope. RRL head reads used for serving/effect authorization must be linearizable/quorum-current. If the RRL is unavailable or freshness cannot be proven, affected scopes fail closed. An asynchronous watch alone is not an authorization check.

**Permit lifecycle.** Every permit has a durable unique `permit_id`, bound to one operation K, intended P/output, exact subject-scope, grant ID, generation and expiry. The RRL enforces uniqueness both on `permit_id` and on the logical `(operation K, P/output, subject-scope, grant ID, generation, permit kind)` tuple: a retry or worker restart returns the original permit/receipt and cannot mint a replacement UUID for the same operation. Same logical tuple with a changed request digest/target is a conflict. It follows `ISSUED → CLAIMED/IN_FLIGHT → COMMITTED(P2 receipt) | ABORTED | FENCED`. `CLAIMED/IN_FLIGHT` means the RRL atomically admitted this one operation while the scope was still `ACTIVE(e)`; it does not prove a PostgreSQL transaction has started or holds a row lock. Claim is a linearizable one-use compare-and-swap against the same RRL per-scope ACTIVE/generation used by L0. A repeated claim for the same authenticated actor/K/permit returns the same stored claim receipt, not a second permit; receipt lookup rechecks actor authority and reuse for a different K/P/scope conflicts. If the original claim committed before L0 but its reply was lost, retry returns that same pre-L0 `CLAIMED` receipt even while the scope is now `FENCING`; this is idempotent result recovery, not a new claim, and the P2 operation remains subject to L1. If L0 won or the permit was otherwise fenced, retry returns the stored `FENCED` result and never creates a replacement permit. The claim response is a signed, payload-free permit receipt containing `permit_id`, K/P identity, exact subject-scope/grant, generation, expiry, RRL revision and signing-key ID/version. Unclaimed `ISSUED` permits are fenced at L0. A pre-L0 `CLAIMED` operation may settle only before the L1 PostgreSQL barrier; if it resumes after L1, the PG generation check rejects it. Expiry is for cleanup/liveness and never proves that an admitted process or PostgreSQL transaction has terminated.

**Response-egress permit lifecycle.** Read authorization and response handoff are separate. A read-admission receipt does not authorize later processing or network release. Each user-visible request lifecycle must obtain a distinct one-use RRL `EGRESS_CLAIM` **before the first target-data dereference, decryption, hydration or prompt construction**. It is tied to an opaque request/stream ID, exact tenant/project/namespace/subject scope, purpose, epoch and serving-gateway identity. The RRL enforces uniqueness on `egress_claim_id` and logical `(request/stream ID, tenant/project, namespace, subject-scope, action_type, purpose, grant_or_lineage_target, gateway ID, epoch, egress kind)`. The claim is linearized by compare-and-mutate of the same per-scope gate revision used by `FENCE_REQUESTED`; the RRL stores only the opaque claim/receipt and state, never response bytes or a payload digest that leaks content. A retry by the same authenticated request/gateway returns the same stored receipt, while a changed request/stream, scope, purpose or gateway conflicts and cannot mint a replacement claim.

The EGRESS_CLAIM remains in flight across canonical reads, source/provenance/currentness/ACL checks, cache hydration, ContextPack construction, model-prompt handoff, model generation, streaming of the complete response, and all cache/secondary-egress writes derived from that request. The serving gateway enters a local per-scope request/egress critical section before the first target-data dereference and holds it through those steps and the final irreversible transport handoff. A read whose first SQL statement began before FENCE_REQUESTED but whose ContextPack, prompt, generation, cache write or stream is still active remains in flight; it is not exempt merely because its first SELECT preceded the request. Any secondary processor/cache/sink operation is either covered by the same request claim and drain record or has its own effect-sink claim/fence; no untracked derived output may escape the scope fence.

For a finite response, the claim transitions `EGRESS_IN_FLIGHT → EGRESS_RELEASED` only after the transport has accepted the final bytes and all derived cache/secondary-egress writes have either committed under the current epoch or been cancelled. For a stream, it remains in flight through the final chunk and final derived side effect; on cancellation it transitions to `EGRESS_ABORTED` only after model/processor work is stopped, cache writes are fenced/cancelled and the transport/session closure is confirmed. A gateway must not acknowledge drain while an old claim remains in flight or a queued response/cache write can still be flushed later. At `FENCE_REQUESTED`, no new EGRESS_CLAIM or covered sub-operation may start. Existing claims may finish before L0; otherwise the entire request lifecycle and stream must be aborted and confirmed closed. After a gateway process crash/restart, it must re-read a linearizable current RRL head and re-establish its serving epoch before accepting requests; it must never restore a cached ACTIVE epoch or resurrect a pre-crash claim. An old claim remains IN_FLIGHT until processing, derived writes and transport/session closure are independently confirmed or explicitly fenced; restart alone is not drain proof. Per-gateway drain receipts bind the new epoch and zero-in-flight request/egress count. L0 waits for all required drain receipts. If a node is unreachable, route removal alone is not proof: terminate its network/session path and verify it, or leave the request pending. A TTL/lease expiry is not evidence that a paused gateway stopped reads, prompt generation, cache writes or egress.

**Publisher reservation, start and drain lifecycle.** A logical publication is unique independently of publisher process identity. Its uniqueness key is `(outbox_id, target_stream_id, tenant/project, namespace, subject_scope, purpose, action_type, grant_or_lineage_target, epoch)`. `publisher_id` is authenticated owner/attempt metadata, not part of logical publication identity. RRL stores one stable `publish_claim_id` per logical key plus unique `publish_attempt_id` values for attempts. A publisher takeover may transfer ownership of the same claim only after the prior attempt is terminal or its session is verifiably terminated; it never creates a second logical publication for the same outbox/scope/epoch. Same logical key+digest resolves the original claim/outbox; changed digest or scope conflicts.

The protocol has two admissions. `PUBLISH_CLAIM` reserves the logical publication and increments the shared per-scope gate revision; it does **not** authorize a network call. Immediately before handing bytes to the transport, the attempt must win a separate one-use `PUBLISH_START` CAS against the same gate revision and its existing `publish_claim_id`/`publish_attempt_id`. If FENCE_REQUESTED wins first, PUBLISH_START is rejected and no send begins. If PUBLISH_START wins first, the send is pre-fence in-flight work and must settle before L0. This closes the claim-then-pause-then-send-after-fence race.

The attempt follows `PUBLISH_RESERVED → PUBLISH_STARTED → PUBLISH_ACKED | PUBLISH_FAILED | PUBLISH_ABORTED | DELIVERY_UNKNOWN`. It remains in flight from PUBLISH_START until PubAck, definitive failure or confirmed publisher-session/connection termination. If PubAck is lost, retry/query with the same logical `publish_claim_id`, original `outbox_id` and existing attempt identity; a takeover after verified prior-session termination retains the same logical claim/outbox and records a new attempt under it. Never mint a second logical publication. If the transport result remains unknown after session termination, retain `DELIVERY_UNKNOWN` and the original outbox ID. A late/duplicate message that reaches JetStream or a consumer after FENCE_REQUESTED/L0 cannot apply: the downstream sink independently checks the current RRL/sink-effect epoch. The publisher drain receipt confirms zero active PUBLISH_STARTED attempts for the exact scope/epoch; a queued outbox row is retained for post-fence reconciliation and tombstone delivery but does not authorize an old effect.

At FENCE_REQUESTED, no new PUBLISH_CLAIM or PUBLISH_START may be admitted. An unstarted PUBLISH_RESERVED claim is fenced/aborted and cannot send when its worker resumes. Every pre-request PUBLISH_STARTED attempt must receive PubAck/definitive failure or reach DELIVERY_UNKNOWN only after its network session is verifiably terminated. A PUBLISH_CLAIM whose PUBLISH_START never linearized is not counted as a network send; it is terminally FENCED/ABORTED and cannot be taken over or started under the old epoch. L0 waits for signed per-publisher zero-in-flight receipts covering all attempts or verified disconnection of the publisher's network/session path. A timer or local queue-empty indicator alone is not drain proof. Already-published messages are rejected by the downstream sink fence; transport acceptance is distinct from consumer effect.

**Downstream effect-sink fence before L0.** Every consumer that can materialize, index, cache, disclose or otherwise apply an outbox event is an effect sink. It checks the current RRL scope at effect admission and uses its own per-scope `sink_effect_policy` barrier. For a database-backed sink, each consumer effect transaction locks `sink_effect_policy FOR SHARE` and holds it through inbox+effect commit; during `FENCE_REQUESTED`, the sink revoker obtains `FOR UPDATE`, waits for every old effect transaction to commit/roll back, writes the new sink epoch and returns a durable drain/fence receipt. Direct application DML that bypasses this effect function is denied. This sink-effect row is deliberately distinct from the canonical Memory Core `scope_policy` row used by the later P2 L1 writer barrier, so the sink drain can complete before L0 while the P2 writer cutoff remains L1 after L0.

A remote provider without a transactional sink row must expose an idempotent epoch/fence-and-drain operation with a durable receipt; credential/route shutdown alone only prevents future submissions and does not prove that already accepted asynchronous jobs have stopped. Before each remote call, create a stable per-sink logical effect operation identity tied to `(outbox_id, provider_id, tenant/project, namespace, exact_subject_scope, action_type, purpose, grant_or_lineage_target, epoch)` and obtain a one-use RRL `SINK_EFFECT_START` admission from the same per-scope gate. The stable external idempotency key is created and persisted before the first network attempt and reused unchanged on all retries; the provider operation ID returned by the provider is then attached to that same logical effect operation. The RRL enforces uniqueness on this logical identity independent of worker/process ID; worker ID is owner/attempt metadata, not operation identity. Allocate a stable `sink_effect_operation_id` and a unique `sink_effect_attempt_id`; persist the provider's idempotency/operation ID before or atomically with the first call where the provider contract permits. A retry or takeover queries/cancels the same provider operation ID; it cannot silently create another external job. Track `SINK_EFFECT_RESERVED → SINK_EFFECT_STARTED → PROVIDER_ACCEPTED | PROVIDER_COMMITTED | PROVIDER_CANCELLED | PROVIDER_FAILED | EXTERNAL_EFFECT_UNKNOWN` with authenticated provider receipts. The operation is considered started only after a one-use `SINK_EFFECT_START` CAS against the shared gate revision immediately before network handoff. A reserved-but-not-started operation is fenced and cannot call the provider after FENCE_REQUESTED. A lost response after provider acceptance remains in flight/unknown; worker death, worker takeover or credential rotation does not clear it.

At FENCE_REQUESTED, no new remote `SINK_EFFECT_START` is admitted. Every pre-fence started remote operation must be queried/reconciled to a definitive terminal receipt, explicitly cancelled with provider confirmation, or covered by an idempotent provider fence/drain receipt proving that already accepted/queued work for the exact scope/epoch cannot later commit. If a provider accepted an asynchronous task but cannot query/cancel/fence it, retain `EXTERNAL_EFFECT_UNKNOWN`; revoking credentials, deleting a local token or terminating the submitter is not enough. L0, RETRACTION_COMPLETE or PURGE_COMPLETE is not claimed for that sink until no old-epoch provider effect can still execute. A remote provider that cannot prove this keeps the operation `FENCE_REQUESTED`/`EXTERNAL_EFFECT_UNKNOWN`; no L0 or completion claim is allowed. If an irreversible external effect committed before the fence, record `PROVIDER_COMMITTED` as fact; any compensation is a separate effect with its own operation identity/receipt and must not be reported as if the original effect were undone.

Publishers follow the `PUBLISH_CLAIM`/`PUBLISH_START` lifecycle defined above. They are mandatory participants in the FENCE_REQUESTED drain: no new claim/start may be admitted; each pre-request started attempt settles to PubAck/definitive failure or `DELIVERY_UNKNOWN` after verified session termination; L0 requires a signed per-publisher zero-in-flight receipt or verified disconnection. A message already accepted by JetStream but delivered late is rejected by the downstream sink's current epoch fence and cannot apply an effect. Before any consumer dereference/decryption or processor/model handoff, the consumer checks the current sink/RRL epoch for the exact typed scope. For a stale epoch, it commits a durable `STALE_EPOCH_REJECTED` inbox receipt bound to `(consumer_id, outbox_id, payload_digest, source_epoch)` and only then ACKs; it does not read or reveal the referenced source payload or apply the business effect. Same consumer/outbox/digest replay returns the same rejection receipt; changed digest is an integrity conflict. Queued outbox rows retain their original IDs for later tombstone/reconciliation and cannot re-authorize old effects. Each sink fence/drain receipt binds opaque scope token, typed action/purpose, epoch, sink identity, terminal operation/watermark and zero-in-flight effect count, authenticated by the sink; it contains no payload data.

**L1 — PostgreSQL writer fence.** Every P2/materialization transaction, including every initial factual MemoryItem/raw-event writer, must use one privileged DB function/API and one canonical subject-scope `scope_policy` row. Before opening the P2 transaction, the worker obtains the signed RRL `CLAIMED/IN_FLIGHT` permit receipt. The first authorization-sensitive database action inside P2 is `SELECT ... FOR SHARE` on that row; the privileged DB function locally verifies the receipt signature/key ID and its exact `permit_id`, operation K/P identity, subject-scope, grant ID, generation and expiry, then checks `ACTIVE` and the exact current PG generation. It does not call the RRL or any network service while holding the PostgreSQL transaction/row lock. The permit cannot be issued, claimed or extended after L0; its expiry is checked using trusted server/database time. The claim must already have won the RRL compare-and-swap against L0 before the P2 transaction begins. The writer then holds the row lock until P, MemoryItem, provenance and every required `O_projection` row commit or the transaction rolls back. The writer does not release the lock between validation and commit. A stale/unknown RRL signing key fails closed; key rotation preserves verify-only keys for all unexpired/replayable claim receipts.

After L0, the revoker obtains `FOR UPDATE` on the same row, writes `REVOKING(e+1)` and commits. This conflicts with all existing `FOR SHARE` P2 holders and waits for them to commit or roll back. That commit is L1. A writer acquiring the row after L1 sees `REVOKING/e+1` and rejects an old `e` permit; therefore no old-epoch P2 transaction can commit after L1. Direct INSERT/UPDATE privileges on protected raw/item/projection/outbox tables are denied to application and CLI roles; only the common privileged DB function may write them. An alternate writer path bypassing this row fence invalidates the guarantee.

An `ISSUED` permit by itself never allows a writer to start. A permit must first win the one-use RRL `ISSUED → CLAIMED/IN_FLIGHT` compare-and-swap while the scope is still `ACTIVE(e)`. That claim and L0 use the same linearizable per-scope state, so whichever commits first defines the admission order. If L0 wins, the permit is `FENCED` and cannot start P2. If claim wins before L0, it is admitted pre-fence work and may attempt P2 during the L0-to-L1 interval. It may commit before L1 only if the P2 transaction acquires `FOR SHARE` before the revoker obtains `FOR UPDATE`; even if that commit occurs after L0, the output is unservable/unpublishable and included in the stable post-L1 retraction set. If the revoker's `FOR UPDATE` is queued/acquired first, later shared-lock writers wait and then see `REVOKING/e+1` and abort. A pre-claimed worker paused before `FOR SHARE` that resumes after L1 fails the PG epoch check. After L1, the PG set of committed old-epoch P2 outputs is stable: every transaction that held `FOR SHARE` has committed or rolled back, and no new old-epoch transaction can pass the row fence.

Permit expiry is not a PostgreSQL transaction fence. A process paused while holding `FOR SHARE` can still resume and commit; the revoker must remain `FENCING` until the transaction commits/rolls back or its backend is terminated and PostgreSQL rollback is verified. Use bounded permit lifetime, DB statement/transaction/idle-in-transaction timeouts and revoker lock timeout for liveness, not as the safety proof. A paused process that has not acquired the row must re-enter the DB function after resume and is rejected by the PG epoch check. Track each permit by stable operation/P identity and reconcile it to a committed P2 receipt/outbox or a durable aborted/rejected/fenced receipt. After L1, every pre-L0 `CLAIMED/IN_FLIGHT` permit must resolve to one of those terminal outcomes; an unresolved or unreachable worker does not block the safety of the PG cutoff, but it does keep permit reconciliation/retraction completion pending. Never declare `PG_FENCED` merely because an application lease expired.

RRL `FENCE_REQUESTED` blocks new read admissions, new egress claims, publisher admissions and consumer-effect admissions for the exact subject-scope. A read whose admission linearized before `FENCE_REQUESTED` is not automatically allowed to release a response: without an already-admitted pre-request EGRESS_CLAIM it is cancelled. Every product read, cache hydration, ContextPack/model prompt, publisher and consumer effect must use a current linearizable RRL decision at its admission/effect point or an explicitly selected all-node acknowledged revocable-lease protocol; an unbounded cached ACTIVE token or a Watch event is never authorization.

An EGRESS_CLAIM admitted before `FENCE_REQUESTED` is tracked as in-flight and held by the serving gateway through the actual irreversible transport handoff. The gateway must complete the finite response/stream before L0 or abort it and verify transport/session closure. L0 cannot commit until all serving gateways have signed zero-in-flight drain acknowledgements or their active network/session paths have been forcibly terminated and that termination verified. A disconnected/unresponsive gateway that cannot provide drain proof keeps the operation in `FENCE_REQUESTED`; the system must not claim `FORGET_ACCEPTED`, `REVOCATION_ACCEPTED` or `SERVING_FENCED` merely because a timer expired or the node was marked unhealthy. After L0, no response byte or stream chunk may be handed to the client under the old epoch. Bytes handed to transport before L0 are pre-L0 disclosure and cannot be recalled; the product must never claim retroactive recall.

A short TTL alone only gives a bounded stale window and does not meet the immediate-deny contract. JetStream watches/events are propagation aids, not proof of current authorization. Every downstream effect sink with its own database must use its local `sink_effect_policy FOR SHARE` / revoker `FOR UPDATE` fence for the complete inbox+effect transaction. This is separate from the canonical Memory Core `scope_policy` row used by P2 L1. A third-party sink without an epoch fence remains `FENCE_REQUESTED` until an idempotent fence/drain receipt or verified credential/route shutdown proves no in-flight effect; do not claim no late external effect.

After L1, enumerate the stable affected set by exact grant ID/subject-scope/authority/epoch and provenance lineage, not by subject+predicate or payload hash. Persist a scan manifest/cursor or equivalent same-snapshot exhaustion proof for large descendant sets; do not mark enumeration complete until exhausted. Emit idempotent per-sink tombstone/retraction outbox records. A pre-L0 message arriving late is rejected at the consumer by current RRL generation and/or the sink's epoch fence. A third-party side effect already applied before the fence may be irreversible; record that terminal condition honestly.

#### RRL / PG / sink operation states

- `ACTIVE(e)`: new scoped permits and authorized serving are allowed; one-use permit claims and egress claims may be admitted.
- `FENCE_REQUESTED(e+1)`: authenticated deny request and stable operation receipt are durable; new read admissions, P2 permit ISSUE/CLAIM, EGRESS_CLAIM, PUBLISH_CLAIM and consumer-effect admissions are blocked. Existing pre-request egress claims, publish calls and sink effects are being drained/aborted at their serving/publisher/effect boundaries. The user-facing operation remains `FORGET_REQUESTED` / `REVOCATION_REQUESTED`; this is not yet L0 or `*_ACCEPTED`.
- `FENCING(e+1)`: L0 committed after all serving/egress gateways acknowledged drain, publishers settled/aborted pre-fence publish claims, and downstream effect sinks acknowledged drain/fence or were verifiably disconnected. No old-epoch response-release or publish claim and no new sink-effect admission remains usable; all unclaimed `ISSUED` permits are fenced. Pre-existing pre-L0 `CLAIMED/IN_FLIGHT` P2 operations may settle only before L1 and remain unservable. A read authorized before `FENCE_REQUESTED` is tracked as `IN_FLIGHT_READS_PRE_FENCE`; its response must be handed to transport during the drain, before L0, or be cancelled.
- `SERVING_FENCED(e+1)`: every serving/egress node has acknowledged the new epoch or has been removed from routing with its active connections terminated and verified; no pre-fence egress claim remains in flight and no response can be released under an old epoch. Bytes handed to a client before L0 are disclosed history and cannot be recalled.
- `EFFECTS_FENCED(e+1)`: every publisher has settled/aborted pre-fence publish claims and every downstream consumer/effect sink has drained pre-fence effects and committed its local sink-effect fence, or has been verifiably disconnected; no old-epoch outbox message can newly apply.
- `PG_FENCED(e+1)`: L1 committed; no old-epoch P2 can commit; stable old-epoch output set can be enumerated.
- `RETRACTION_ENUMERATING`: stable descendants are being enumerated and tombstone outboxes created.
- `RETRACTION_PENDING` / `PARTIALLY_PROPAGATED`: one or more required sinks have not yet acknowledged the new epoch/tombstone.
- `RETRACTION_COMPLETE`: every required sink has a successful terminal read-deny/tombstone receipt and current generation. This does not claim physical destruction from sinks whose policy retains protected records.
- `PURGE_PENDING` / `EXTERNAL_ACTION_REQUIRED`: physical purge or an irreversible external effect remains outstanding; never describe it as undone.
- `PURGE_COMPLETE`: every mandatory sink that is required and permitted to erase content has a successful deletion receipt, and restore/replay cannot resurrect it.
- `RECOVERY_INCOMPLETE`: RRL head, PG mirror, a sink epoch or a required receipt cannot be proven current; affected serving/writes/effects remain closed.

`FENCE_REQUESTED` means the typed deny request is durable and new read admissions, EGRESS_CLAIMs, PUBLISH_CLAIMs and downstream effect admissions are blocked while pre-request egress/publish/effect claims drain. L0 means every serving gateway has acknowledged zero in-flight egress claims, every publisher has acknowledged zero in-flight PUBLISH_CLAIMs, and every downstream effect sink has acknowledged its local fence (or is verifiably disconnected), then the deny intent is durably accepted; no new read admissions or post-L0 egress releases are authorized. `IN_FLIGHT_READS_PRE_FENCE` identifies egress claims admitted before FENCE_REQUESTED; their bytes must either be handed to transport before L0 or the stream must be cancelled/closed and confirmed. A response already handed to transport before L0 cannot be recalled. `SERVING_FENCED` means all gateways have acknowledged the new egress epoch or have been removed from routing with active sessions terminated and verified. L1 means the PostgreSQL writer cutoff is committed. User-facing `FORGET_ACCEPTED` / `REVOCATION_ACCEPTED` is not global completion. `RETRACTION_COMPLETE` is allowed only after every required sink has a successful terminal read-deny/tombstone receipt and current epoch; `PURGE_COMPLETE` is a separate stronger state requiring every mandatory physical deletion receipt and no-resurrection proof. A failed/unknown sink is not a successful terminal receipt.

On PostgreSQL PITR/failover restore, keep CURRENT serving, factual retrieval and projection closed for affected scopes. Read the independent RRL head and replay every missing operation into PostgreSQL and all downstream sink/cache/consumer checkpoints. Verify every serving/effect path is at least as new as the RRL head and no stale outbox can reapply a predecessor state. Only then reopen. A restored PG epoch lower than the RRL head is `RECOVERY_INCOMPLETE`, not an empty/clean state. If the RRL itself cannot prove its latest independently durable head, it also remains `RECOVERY_INCOMPLETE`. The RRL is deny-only; positive capture and ordinary factual truth still require their separate authenticated grant and canonical PostgreSQL receipts.

### 5.4 Required lost-ACK and ordering schedules

The implementation oracle must distinguish every durable commit from every transport acknowledgement. At minimum:

1. Crash before ingress COMMIT: no I4 receipt, no `O_ingress`, and no positive source ACK. Redelivery may retry the same K/`D_op` and S/`D_source`.
2. Ingress COMMIT succeeds, then the response/source ACK is lost: the same retry resolves the original I4 receipt. It does not insert a second raw event, change the original grant provenance or rerun capture under a newer grant.
3. An invalid source is rejected: persist a durable REJECTED/QUARANTINED terminal receipt first; only then give the upstream protocol its negative terminal response. Do not silently drop it.
4. Relay crashes before publishing O: the outbox row remains pending and is retried.
5. Relay publishes O and receives PubAck, then crashes before marking O published: it may publish O again. The consumer inbox must absorb duplicate delivery.
6. PubAck is lost: republish the same O. JetStream's finite duplicate window is not the final correctness fence.
7. Consumer crashes before its database transaction commits: no effect, no inbox receipt and no consumer ACK; redelivery retries.
8. Consumer commits inbox + database effect, then crashes before JetStream ACK: redelivery finds the same (consumer,O,digest) receipt, performs no second effect and then ACKs.
9. Consumer ACK before its database effect/inbox commit is forbidden; it can lose the effect permanently.
10. A changed payload under the same (consumer,O) is quarantined as an integrity conflict. Different consumers maintain independent inboxes.
11. An external side effect outside the consumer's PostgreSQL transaction requires a further consumer-side outbox/receipt and an idempotent downstream effect boundary. A database inbox alone cannot make an external side effect atomic.
12. For an order-sensitive partition, O publication and consumption obey the issuer/source predecessor sequence. A later source event may be accepted while a gap remains only under an explicit per-message-ACK source contract; cumulative ACK must not advance past the gap. A stale older delivery cannot overwrite a newer effect.

No single ACK means end-to-end completion. Source acceptance (I4), projection commit (P2), broker storage (PubAck), consumer database effect and any external sink effect each have distinct receipts and truthful terminal states.

## 6. Consent, revocation and no-resurrection

Authentication, source authenticity, capture consent and truth verification are separate gates.

A trusted grant binds the authenticated principal and issuer, the data subject or account being captured (including any verified delegating principal where applicable), project/tenant and namespace, allowed event/source class or source stream, exact permitted subject scope, purpose, capture mode, policy revision, validity interval and monotonic revocation generation. It is issued by an authoritative policy boundary; caller metadata, database service credentials, a connector signature alone or project membership cannot self-assert the subject's capture consent. Authenticity and capture authority are independent checks: a correctly authenticated source can still lack permission to capture or process a particular subject's data.

Every accepted raw event records the exact grant and policy revision used at acceptance. Projection checks the current revocation generation in the same transaction as the materialized MemoryItem and outbox. A stale queued event cannot materialize after revocation. Operation replay uses the original immutable `D_op` and acceptance receipt; it never replaces the source's original grant/policy epoch with current policy state or reprojects a historical event under a new grant.

Revocation must also fence output that was already projected. At L0, a linearizable RRL head check denies subsequent disclosure through ordinary retrieval, cache hydration, ContextPack/model prompts, relation traversal, summary retrieval and R1. A publisher/consumer must also check current RRL generation at the effect decision or hold a fully acknowledged revocable freshness lease; a stale watch or cached PG mirror alone is insufficient. Every P2 writer locks the canonical PG scope-policy row FOR SHARE through commit, while the revoker commits L1 by taking FOR UPDATE on that same row. An epoch-e P2 transaction may settle before L1 only if it acquired the shared lock first; it remains unservable/unpublishable after L0 and must be included in the stable post-L1 descendant scan. Once L1 commits, every old-epoch P2 transaction is rejected. A lease expiry alone is not proof that a paused PostgreSQL transaction rolled back. Every sink with a database uses an equivalent local scope-policy fence; a remote sink without one remains pending until its ordered tombstone/retraction is acknowledged. Every downstream consumer compares the event's source/grant generation with current RRL state at its effect point; carrying an epoch in the message without checking it is not a fence.

A typed, authenticated GRANT_REVOKE or USER_FORGET operation first commits L0 in the independent RRL with an immutable K/operation receipt, exact actor/target scope and new monotonic generation; then it commits the PostgreSQL L1 writer barrier and mirrors the RRL event into PostgreSQL/outbox. Delayed raw events, derived projections, summaries, relation events, outbox deliveries and R1 replay all carry the relevant grant/subject epoch and reject stale work. Re-consent is a new grant/generation; it does not retroactively authorize historical events from the previous grant. Restore must recover the newest RRL generation before enabling CURRENT serving.

A retraction/read-deny state is not physical erasure. Keep two explicit intents distinct:

- **Source-grant revocation** immediately ends permission for future source acceptance, projection and processing under that grant, and suppresses subsequent serving of every accepted object whose only current authorization derives from that revoked grant. Such objects may remain in protected retention/audit storage where policy or legal hold requires it, but are not factual retrieval evidence while the grant is revoked. Any independent authorization basis must be separately authenticated and explicitly cover the existing object; a new grant does not retroactively authorize old events by itself. Source-grant revocation does not silently imply that every previously accepted object has been physically erased.
- **User forget / data-subject retraction** creates a durable deletion/retraction intent for already accepted source events and all derived descendants (MemoryItems, summaries, assertions/relations, outbox publications, consumer copies and retained graph/cache outputs). It advances a monotonic tombstone generation and requires downstream retraction/invalidation receipts. An already-applied external effect may be irreversible; that sink must report the actual state and cannot be described as undone without proof.

No DELETED claim is allowed until every mandatory sink has a successful terminal deletion receipt and restore/replay cannot resurrect the content. Until then use truthful states such as `REVOCATION_ACCEPTED`, `FORGET_ACCEPTED`, `PG_FENCED`, `PARTIALLY_PROPAGATED`, `RETRACTION_PENDING`, `PURGE_PENDING`, `EXTERNAL_ACTION_REQUIRED` or `RECOVERY_INCOMPLETE`. RRL acceptance means immediate deny intent is durable, not that every sink has completed. COMPLETE requires every mandatory sink to confirm the new epoch/tombstone; a failed/unknown sink is not a successful terminal receipt. Where payload content may be removed under the applicable policy, keep only the minimal legally permitted non-content anti-replay tombstone and scoped receipt. Privacy/legal retention authority is a separate decision.

## 7. Candidate truth, relation truth and retrieval

### M0 — source event and MemoryItem projection

M0 accepts and projects source evidence. A raw event may be captured only with trusted principal/source authority and explicit current grant. The initial assertion remains RAW/UNVERIFIED unless an independent verifier/policy transition establishes a stronger state. Extraction must copy truth/trust/verification/lifecycle exactly; it cannot elevate a source by materializing it.

A projected candidate is not automatically a verified fact. Its retrieval envelope must preserve source class, source receipt, issuer/principal, subject/delegation binding, grant/purpose, provenance, truth/trust/verification states, derivation kind, timestamps, valid-time and revocation generation.

**Ordinary factual retrieval, ContextPack and model prompts must exclude M0 candidates and derived episode summaries unconditionally.** A label such as `unverified`, a valid signature or an existing projection receipt is not enough to turn them into factual support. The only permitted exception is a separate, explicitly requested and separately authorized restricted review context whose contract visibly marks every candidate/summary as unverified, identifies the exact source/provenance and purpose, and prevents trust/fact/relation promotion. If that dedicated review surface and prompt boundary do not exist, the candidate/summary is not shown to the model. Derived summaries remain non-evidence of the truth of their constituent claims; `claims_verified_by_summarizer=false` must survive storage, outbox, retrieval and presentation.

### M1 — canonical relation write

M1 is separate from M0. It consumes admitted sources and typed candidate relations, then applies:

- approved #358 cardinality (functional, inverse-functional, set-valued or UNKNOWN);
- qualifier and temporal interval semantics;
- source authority and conflict precedence;
- explicit correction/predecessor semantics;
- an immutable assertion identity A (assertion ID + incarnation + revision) linked to the semantic slot F and its accepted source evidence S;
- expected predecessor assertion A/revision and atomic serialization;
- durable event/history and replay receipt where the selected writer/consumer architecture requires it.

An inferred relation without sufficient evidence remains a hypothesis/candidate. No relation becomes canonical merely because the model extracted it or a MemoryItem exists. The first M1 implementation may write canonical D1 or D2 truth, but the authority, identity and lifecycle of those stores remain separate.

### G2 — coherent canonical read

The first product-serving graph/relation path should remain a bounded one-shot canonical SQL read, consistent with #304. For multi-query relation enrichment:

- use one explicitly owned PostgreSQL connection and one READ ONLY REPEATABLE READ transaction;
- start the transaction at the correct isolation before the first SELECT;
- read cards, relations, both endpoints, source/provenance and required authorization/currentness from the same coherent cut;
- exclude raw candidates whose source authorization/consent is held, revoked, quarantined or unknown; an M0 item is not admitted as verified support merely because it exists;
- re-check relation-level, endpoint, source and purpose authorization before output;
- impose bounded timeout, row, byte, frontier and query budgets;
- use deterministic ordering and continuation rules; a cap hit, missing page or unknown remaining-count state is PARTIAL/UNKNOWN, never COMPLETE;
- a coherent REPEATABLE READ snapshot proves consistency, not result completeness. For bounded relation enrichment, fetch at least `limit + 1` rows or an equivalent same-snapshot count/sentinel to determine `has_more`. If the extra row exists, return PARTIAL with a continuation only if the continuation contract is durable/defined; otherwise return PARTIAL/UNKNOWN. COMPLETE is permitted only when the same snapshot proves the result set was exhausted. Never infer COMPLETE merely because the LIMIT rows came from one coherent snapshot;
- do not create a retained process-local graph cache/cursor in this first path.

The current D2 ContextPack is bounded one-hop RELATION_ENRICHMENT, not BFS/full neighborhood, and its card/edge reads have not been shown to be one coherent G2 cut. A REPEATABLE READ transaction is a candidate correction, not a claim about current deployed behavior. READ COMMITTED multi-statement queries can observe different commits.

Passive recall, ContextPack construction, cache hit/miss, model presentation, delivery, ACK and WMA activation must not mutate durable access_count, last_accessed_at, strength, utility, trust, evidence, currentness or ranking. Any AcceptedUseEffect is a separate authenticated, exact-revision, idempotent K/`D_op` operation with its own durable receipt.

### G3 — optional retained R1 projection

Retained GraphGeneration/CSR publication is optional. Do not build or enable it simply because a CSR candidate exists. Require an evidenced repeated workload and whole-path benefit over canonical G2 reads, then the separate source-frontier, durable outbox/feed, contiguous cursor, complete commit-group, generation CAS, dirty-clear, pin/drain/reclaim, restart/restore and resource-admission proof. Until that is complete, canonical PostgreSQL remains the serving truth and fallback.

## 8. Separate technical/derived pathways

- Working-state continuity is a technical task handoff, not semantic memory. It may remain in its narrow task/project namespace only when the ExecCtl source/event identity and authority are established, with idempotent reconciliation between MemoryItem and TaskNode. It must never enter factual relation promotion or verified fact retrieval. A database service connection alone does not establish the author of a handoff.
- Episode summarization is a derived projection of already authorized episode sources. It remains scoped to the exact source signature/group, under one transaction and one consistent transaction advisory lock; it retains claims_verified_by_summarizer=false and source lineage. It is not proof of an underlying fact and cannot upgrade trust, create relation authority, ACL or supersede source assertions.
- Consolidator read-only exact-duplicate discovery may continue. Mutating compaction, archive or supersession is held until equivalence covers scope, source lineage, issuer, truth/trust/verification/lifecycle, qualifiers, valid-time, retention and deletion state, and the complete survivor/duplicate/history/outbox change is atomic or a proven durable saga. A helper that can partially commit is not an automatic memory-maintenance mechanism.
- Forget/revoke remains a separate privacy control. It must not be disabled with factual remember writes, but it may report only the state actually committed (for example REVOKED_FOR_USE or PURGE_PENDING). Physical DELETED requires all required sink receipts and no-resurrection recovery evidence.

## 9. User-visible automation contract

The user never sees or manages K, D, S, P, O, event offsets, partition watermarks, MemoryItem IDs, EdgeKeys, graph nodes, relation rows, CSR slots, compaction jobs or recovery cursors.

A trusted host/connector creates and retains the internal operation key before transmission, validates source identity and reuses it on retry. Amai then performs capture, validation, extraction, relation policy, indexing, compaction, outbox publication, repair, replay and recovery internally.

Human decisions are limited to:
- explicit source connection/enrollment, capture consent and permitted purpose;
- privacy/forget decisions;
- authority or trust decisions where source policy cannot decide;
- genuine semantic ambiguity, resolved through ordinary conversation rather than graph editing.

The system must explain uncertainty honestly without asking users to repair its internal graph. A user correction or new statement creates a new attributed source event; Amai determines the correct temporal/relation transition under policy and #358. It never silently overwrites or guesses.

## 10. Minimum vertical slice after separate implementation authorization

The first true trusted-ingress slice should be intentionally narrow:

1. One registered source/connector and one approved project/namespace/purpose grant.
2. A trusted host wrapper that persists K+`D_op` before first transmission and reuses it after timeout/restart.
3. One minimal independent RRL implementation with typed, actor-authorized GRANT_REVOKE and USER_FORGET operations, exact opaque subject/grant/scope tokens, stable K/D_op receipt, per-scope generation and independent durability/restore anchor. Implement `FENCE_REQUESTED` and linearizable per-scope gate mutation for ISSUE/CLAIM/EGRESS_CLAIM/PUBLISH_CLAIM; the exact shared gate revision is compare-and-mutated by each admission and by the fence request. It stores DB-unique permit_id and unique logical (K,P,scope,grant,epoch,kind) for P2 permits, unique egress_claim_id and logical (request/stream,scope,gateway,epoch,kind) for response handoffs, and unique publish_claim_id/logical (outbox_id,stream,publisher,scope,epoch) for publisher calls. Egress claims drain/abort and produce signed per-gateway zero-in-flight receipts; publish claims settle/abort with stable outbox IDs; both plus all effect-sink fences are required before L0 is accepted. P2 permits follow single-use ISSUED→CLAIMED/IN_FLIGHT→terminal receipts, with claim CAS serialized against FENCE_REQUESTED. It is deny-only and carries no source payload or positive access grant.
4. A PostgreSQL scope-policy row plus privileged write function: every P2 writer locks FOR SHARE through commit; revoker locks FOR UPDATE for L1; application/CLI roles cannot bypass the function with direct table DML. Add bounded permit/transaction/idle timeouts and deterministic lock order; timeout never promotes FENCING to PG_FENCED unless PostgreSQL confirms commit/rollback.
5. A PostgreSQL-first ingress transaction with unique K and S receipts, immutable raw event and a gap-aware source cursor only if the issuer contract supports it.
6. One projection kind with unique P, one MemoryItem, exact provenance and outbox in one transaction; commit-time consent/revocation fence.
7. One M1 assertion type with immutable A identity/revision and one accepted #358 cardinality/qualifier/temporal profile; no cross-domain D1/D2 identity conflation.
8. One outbox publisher to one durable JetStream stream with stable outbox IDs, unique one-use RRL PUBLISH_CLAIMs and signed zero-in-flight publisher drain receipts before L0; one explicit-ack durable consumer with a transactional DB inbox and an equivalent per-sink epoch fence. L0 waits for both publisher drain and every sink-effect fence; P2 writer cutoff remains the separate PostgreSQL L1.
9. First read path is canonical G2 under one coherent cut and same-snapshot completeness proof. Read authorization and final response release are separate; the gateway obtains a unique RRL EGRESS_CLAIM and holds its local egress critical section through transport handoff. FENCE_REQUESTED blocks new egress claims; L0/`FORGET_ACCEPTED` waits for signed per-gateway drain receipts proving zero active egress claims/streams, signed publisher zero-in-flight receipts and per-sink EFFECTS_FENCED receipts, or verified termination of unreachable nodes/providers. No response bytes/chunks or new sink effects are handed off after L0. All-node revocable freshness leases are an alternative only with equivalent acknowledged drain/invalidation proof. An already-released pre-L0 response is not represented as recalled.
10. An explicit recovery/fault corpus. No retained R1 graph publication in this first slice.

Acceptance must include at least:

- crash before ingress commit: no source ACK and no accepted receipt;
- ingress commit succeeds but response/source ACK is lost: same K/`D_op` + S/`D_source` replay returns the same receipt;
- same scoped K with a different `D_op`: conflict, no second effect;
- new K for same S and same `D_source`: original source receipt returned without replacing its grant/policy provenance;
- same S with different `D_source`: integrity conflict/quarantine, and any tentative new K receipt rolls back;
- identical payload bytes from different authenticated issuers/S identities remain distinct events;
- DB/RRL uniqueness enforces the stated K, S, partition-sequence, A/assertion-revision, P, O_ingress, O_projection, P2 permit_id/logical permit, egress_claim_id/logical egress claim, publish_claim_id/logical publish claim and consumer-inbox keys under concurrent multi-session calls;
- same A key + same assertion digest returns the original immutable assertion; same A key + different digest conflicts; a new A revision requires an authorized causal revision/predecessor CAS;
- same O_ingress/O_projection logical key + same digest returns the original outbox ID; same logical key + different digest conflicts; repeated relay publish reuses that ID;
- receipt/tombstone replay horizon survives the longest supported client retry, source replay, broker redrive, backup and restore horizon;
- rekeying from HMAC key version N to N+1 preserves same K/S/A/P/O comparisons using stored key version or verified alias; a key-version change alone never creates a new logical event;
- RRL rejects an unauthenticated USER_FORGET or GRANT_REVOKE, a delegate outside exact scope, a grant owner attempting to revoke a different grant, and same K with a different action/target; unrelated tenant/subject scopes remain ACTIVE;
- one-use permit claim and L0 CAS race: when CLAIM commits first, the operation has one durable pre-fence claim receipt; when L0 commits first, the ISSUED permit is fenced and claim is rejected; no stale ISSUED permit can be promoted after L0;
- same permit/K/P claim replay returns the original CLAIMED receipt; a different K/P/scope or second operation using the same permit conflicts; worker restart never mints a replacement permit for a CLAIMED operation;
- RRL CLAIM commits before L0 but the signed claim response is lost: retry after L0 by the same authenticated actor/K/permit returns the original pre-L0 CLAIMED receipt and does not create a new permit; the old claim is still subject to the PG L1 barrier. If L0 won the original CAS, retry returns the original FENCED result;
- RRL permit receipt is verifiable by PostgreSQL using its signed key ID/version without a network call in the locked P2 transaction; unknown or revoked key fails closed;
- RRL FENCE_REQUESTED atomically denies new ordinary read admissions, permit ISSUE/CLAIM, response-egress claims and PUBLISH_CLAIM for the exact subject-scope; L0 is not committed until all pre-request egress claims have been drained/aborted with gateway proof, all pre-request publishers have signed zero-in-flight receipts or verified disconnection, and all downstream effect sinks have committed local fence receipts or verified shutdown. A non-linearizable watch or stale replica cannot authorize access, and unrelated scopes remain active;
- FENCE_REQUESTED vs a concurrent egress CLAIM uses the same per-scope compare-and-mutate gate revision: if the egress claim wins first it is tracked and drained before L0; if FENCE_REQUESTED wins first the claim is rejected;
- same authenticated request/stream and gateway retry after a lost EGRESS_CLAIM response returns the original egress_claim_id/receipt; changed request, scope, epoch or gateway conflicts and cannot mint a replacement;
- a gateway drain acknowledgement with a nonzero in-flight claim, queued response or unclosed stream is rejected; L0 cannot commit until every egress_claim_id is EGRESS_RELEASED or EGRESS_ABORTED with verified transport closure;
- a serving gateway with an active streaming response at FENCE_REQUESTED either hands off all remaining chunks before L0 or cancels the stream and confirms transport closure; no post-L0 chunk may leave the gateway;
- FENCE_REQUESTED races a response-egress claim: claim-first is included in the drain set, fence-first rejects the claim; L0 waits until all admitted handoffs are complete or cancelled;
- an RRL FENCE_REQUESTED operation may be acknowledged as REQUESTED/PENDING, but not FORGET_ACCEPTED/REVOCATION_ACCEPTED, until every serving gateway returns signed zero-in-flight egress receipt, every publisher returns signed zero-in-flight PUBLISH_CLAIM receipt, and every effect sink returns a local fence/drain receipt or verified disconnection evidence;
- an egress claim remains IN_FLIGHT until the transport accepted the final response bytes; a stream remains IN_FLIGHT through its last chunk or until abort/connection closure is verified; a zero-count report that ignores queued chunks or pending socket flushes is invalid;
- gateway crashes/restarts during EGRESS_IN_FLIGHT: restart does not resurrect the old claim or cached ACTIVE epoch; the gateway remains out of serving until a linearizable RRL head check, current gateway epoch establishment and transport/session reconciliation complete; an unresolved old stream prevents drain/L0 until its path is terminated and verified;
- read authorization occurred before FENCE_REQUESTED but no egress claim was obtained: response is not released and the request is cancelled; if a pre-request egress claim existed, it must finish handoff or be cancelled before L0;
- a disconnected/unresponsive gateway cannot provide drain proof: remain FENCE_REQUESTED and do not report FORGET_ACCEPTED/REVOCATION_ACCEPTED; if the transport is forcibly terminated, verify termination before acknowledging drain;
- bytes handed to transport before L0 are classified as pre-L0 disclosure and cannot be recalled; a streaming response cannot emit any additional chunk after L0;
- every serving gateway acknowledges FENCE_REQUESTED and reports zero in-flight egress claims before L0; an unresponsive gateway is not considered drained merely because it was marked unhealthy. It must be removed from routing and its active network/session path terminated and verified, otherwise the operation remains FORGET_REQUESTED/REVOCATION_REQUESTED and L0 is not committed;
- after L0 each serving gateway acknowledges the current RRL egress epoch or is removed from routing with sessions terminated before SERVING_FENCED; a disconnected gateway cannot use an unbounded cached ACTIVE token;
- an ISSUED-but-unclaimed permit loses the race against L0 and cannot start P2 even before its wall-clock expiry; a CLAIMED operation wins the RRL CAS before L0 and is tracked as admitted pre-fence work;
- duplicate claim for the same permit/K/P returns the same signed claim receipt; same permit with different K/P/scope or a second use conflicts; CLAIMED is never silently recreated as a fresh permit after process restart;
- PostgreSQL verifies the RRL claim receipt signature and signing-key ID locally before P2; unknown/revoked key, wrong scope/epoch/K/P or expired receipt fails closed; no RRL/network call occurs while the P2 row lock is held;
- RRL signing-key rotation preserves the verify-only key/version for every unexpired or replayable permit receipt; rotation alone cannot invalidate an admitted claim or cause a new permit UUID;
- etcd (if selected) uses linearizable/quorum KV reads and compare transactions for permits/FENCING; a Watch event or serializable member-local read cannot authorize access; restore from an old etcd snapshot remains RECOVERY_INCOMPLETE until reconciled with an independent latest-head archive;
- RRL accepts only actor-authorized typed GRANT_REVOKE / USER_FORGET. The same K with a different action, target or subject conflicts; forget for one subject cannot deny another; unauthenticated callers cannot test whether a target exists;
- identical authorized USER_FORGET requests receive the same coarse REQUESTED receipt semantics whether the scope contains zero or many matching objects; no per-object IDs, descendant counts, sink inventory or object-existence-specific message is returned; asynchronous processing exposes only coarse states and no existence-dependent detail;
- an RRL tombstone acknowledged independently of PostgreSQL is replayed after PITR to a point before that tombstone; CURRENT serving and projection remain closed until PostgreSQL and every affected sink/cache/consumer checkpoint reaches the RRL head;
- two-order hostile schedule: a pre-L0 CLAIM obtains FOR SHARE before revoker FOR UPDATE and commits before L1 (invisible after L0 and included in retraction set); revoker obtains FOR UPDATE first and commits L1, then stale P2 resumes and is rejected;
- all P2 writers (initial create_memory_item and derived projection) lock the exact scope_policy row FOR SHARE before any authority-sensitive write and hold it through the complete P2 transaction; revoker locks FOR UPDATE; application/CLI roles cannot bypass the privileged DB write function;
- an ISSUED permit cannot be claimed after L0 even if unexpired; only a permit whose CLAIMED RRL receipt linearized before L0 is admitted pre-fence work. That claim may settle only if its DB FOR SHARE lock precedes L1; the same claimed permit after L1 fails the PG epoch check;
- the permit lifecycle state is terminally reconciled after L1: each pre-L0 claim maps to exactly one P2 receipt, ABORTED receipt or FENCED receipt; an unresolved worker keeps retraction reconciliation pending even though the PG stale-writer cutoff is safe;
- multi-scope P2/revocation lock ordering is deterministic; deadlock/serialization retry reuses the same K/P/O identities and never allocates a new logical effect;
- process pauses while holding FOR SHARE past application permit TTL: revoker remains FENCING, cannot report PG_FENCED, and completes only after PostgreSQL commits/rolls back/terminates that transaction; lease expiry alone never counts as rollback;
- a P2 transaction performs no network/RRL/NATS/external side effects while holding the policy-row lock; its DB function validates the signed RRL permit locally against the pinned key ID/version and PG scope epoch; unknown/revoked signing key fails closed. Transaction/statement/idle-in-transaction timeouts and revoker lock_timeout are bounded; timeout leaves FENCING pending;
- process pauses after ISSUED but before RRL CLAIM, L0 commits, process resumes: RRL claim CAS rejects the old permit before any P2 transaction begins;
- read authorization linearizes before L0 but response release is attempted after L0: the egress fence rejects release; if response release linearized before L0, record it as pre-L0 disclosure and make no recall claim;
- process pauses after a pre-L0 CLAIM but before FOR SHARE, L1 commits, process resumes: PG state/epoch check rejects it;
- process pauses after FOR SHARE: revoker remains FENCING until the transaction commits/rolls back/terminates and PostgreSQL confirms the row lock is released;
- P2 lock is held through the same transaction that writes P, MemoryItem, provenance and O_projection; direct CLI/SQL table writer cannot bypass restricted DB privilege/function boundary;
- RRL FENCING followed by PostgreSQL outage before L1: reads/effects stay denied, operation remains pending, PG barrier retries idempotently; RRL epoch is never rolled back;
- restoring the RRL itself from an older snapshot cannot lower its acknowledged generation: it recovers the latest independently retained/replicated append-only head or stays unavailable/RECOVERY_INCOMPLETE; no stale RRL restore may reopen a scope;
- RRL outage or stale generation checkpoint causes fail-closed behavior for affected scopes; no path treats missing RRL as generation zero or absence of tombstones;
- RRL's own read path uses quorum/linearizable head or fully acknowledged revocable leases; a simple TTL-only cache is not claimed to give immediate deny;
- RRL typed operation authenticates exact actor/target: USER_FORGET requires the subject or verified delegate; GRANT_REVOKE requires the exact grant owner/authorized revoker; a target outside the caller's scope is denied without existence disclosure;
- the canonical PG scope_policy row is per exact subject-scope, not per tenant; a grant-specific FENCING does not permanently suppress objects with independent verified authority or unrelated subjects;
- publisher or consumer receives an old O after L0: it is rejected by current RRL generation or the sink's epoch fence; a remote sink lacking an epoch fence keeps the operation pending until ordered retraction receipt;
- one-use PUBLISH_CLAIM race vs FENCE_REQUESTED: claim-first is tracked and drained before L0; fence-first rejects the publish call before network send;
- publish claim retries after a lost PubAck/response reuse the same publish_claim_id and outbox_id; changed stream/publisher/outbox identity conflicts and cannot mint a second logical publication;
- PUBLISH_CLAIM already in flight at FENCE_REQUESTED resolves to PubAck/definitive failure or confirmed publisher-session termination before L0; unknown transport outcome retains DELIVERY_UNKNOWN and the original outbox ID;
- a delayed/duplicate message accepted by JetStream before or during a transport ambiguity but delivered after L0 is rejected by the current consumer epoch fence and cannot mutate sink state; consumer commits a durable STALE_EPOCH_REJECTED inbox receipt before ACK, same outbox/digest replay returns the same rejection, changed digest conflicts; a queued outbox row cannot re-authorize it;
- a consumer with its own PostgreSQL effect locks its local sink_effect_policy row FOR SHARE through inbox+effect commit; its revoker uses FOR UPDATE to fence older generations and returns a durable zero-in-flight sink receipt before L0;
- a DB-backed sink with an effect transaction already holding sink_effect_policy FOR SHARE blocks its fence until commit/rollback; an effect attempting to start after FENCE_REQUESTED is denied;
- a remote sink without an idempotent fence/drain API remains REQUESTED until its effect credentials/route are disabled and all in-flight calls are verified terminated; no L0 or ACCEPTED status based only on a timeout;
- an already published JetStream message arriving after FENCE_REQUESTED/L0 is rejected by the sink epoch fence; no consumer business effect commits under the old epoch;
- L0 accepted only after serving, publisher and effect-sink drain receipts; L1 committed separately after canonical P2 row fence. UI state progresses through FORGET_REQUESTED/REVOCATION_REQUESTED, FENCE_REQUESTED, FORGET_ACCEPTED/REVOCATION_ACCEPTED, SERVING_FENCED, EFFECTS_FENCED, PG_FENCED, PARTIALLY_PROPAGATED/RETRACTION_PENDING, RETRACTION_COMPLETE and (only when physical erase is proven) PURGE_COMPLETE; failed/unknown gateway/publisher/sink cannot be labelled complete;
- retraction descendants are enumerated only after L1 and the stable post-L1 set is exhausted using a persisted manifest/cursor; partial scan cannot report RETRACTION_COMPLETE;
- a sink that retains protected audit material returns a terminal RETAINED_UNDISCLOSED receipt, not a physical-deletion receipt; PURGE_COMPLETE requires actual deletion receipts from all mandatory purge sinks;
- RRL entries are deny-only and contain no raw payload; an RRL principal cannot create positive grants, assertions, source events or relation facts;
- concurrent identical requests: one operation and source receipt, no read-then-write race;
- out-of-order source sequences: watermark does not skip a gap; separately assert highest-seen, highest-contiguous-durable-ingress and highest-contiguous-applied; cumulative source ACK does not pass a gap, and per-message ACK with holes is used only if the issuer contract permits it;
- source stream restart/sequence reset requires a new authenticated incarnation; a reused sequence in a new incarnation cannot collide with S or the old cursor;
- source ACK/consumer ACK lost at every boundary: I4 receipt resolves ingress retry; O is republished after a lost PubAck; a consumer DB effect committed before a lost broker ACK is deduplicated by its inbox;
- publisher out-of-order scheduling: an older O cannot overtake and overwrite a newer order-sensitive effect on the same partition;
- revoke after P2 commit: existing MemoryItem and descendants become ineligible for subsequent retrieval, cache hydration and graph generation use before physical purge completes;
- L0 occurs before a permit's RRL CLAIM: the claim fails and no P2 begins; a pre-L0 CLAIM is separately treated as admitted in-flight work, not as an unclaimed permit;
- a permit is claimed before L0 but the process pauses before P2: if L1 wins before the worker obtains FOR SHARE, resumed P2 is rejected; if P2 obtains FOR SHARE first, it is ordered before L1, stays hidden after L0 and must be included in the stable post-L1 retraction set;
- writer obtains FOR SHARE before L1: it may commit before L1, including during L0-to-L1; output stays undisclosable/unpublishable and is included in the post-L1 retraction set;
- revoker obtains FOR UPDATE and commits L1 before the writer locks the row: resumed old permit is rejected and no old-epoch P2 commits;
- concurrent projection and revoke obey the L0/L1 ordering above; no old-epoch P2 commits after L1 and no such output is served after L0;
- source revision without issuer-proven causal progression: held, not promoted;
- two independent issuers with the same payload and the same F remain distinct A assertions unless #358 explicitly admits evidence aggregation;
- same A uniqueness key + same canonical digest returns the original assertion; same key + changed digest is a conflict; new revision is append-only and must name the exact predecessor/expected revision;
- same O_ingress/O_projection logical key + same digest returns the original stable outbox_id; changed digest conflicts, and retry never creates a fresh logical O;
- an authentic issuer without the subject-specific capture grant cannot pass I1/I4; an authorized principal cannot delegate beyond the exact verified scope/purpose;
- SET_VALUED F permits multiple authorized A assertions to coexist; FUNCTIONAL / INVERSE_FUNCTIONAL F uses only the approved constrained direction and explicit correction policy; UNKNOWN F never guesses a predecessor or supersession;
- M1 correction references the exact predecessor A + expected revision; stale/wrong predecessor conflicts without partial mutation, and the previous A version remains in history;
- M0 projection alone never creates A, F membership, D1/D2 relation, or G2 serving truth;
- grant revoked before a worker obtains a pre-fence CLAIM: no claim and no P2; if a pre-L0 CLAIM already exists, it may settle only before L1, remains invisible after L0 and must be included in the stable post-L1 retraction set;
- unauthorized initial CLI/create_memory_item raw-fact insert is rejected before the MemoryItem/raw-envelope transaction; the separately authorized working-state task path cannot create raw-fact authority;
- direct writer that bypasses the scheduler/extractor still fails at the persistence boundary; a pause or shared worker facade alone is not the security test;
- projection commit fails: raw event remains accepted and retryable, with no partial item/provenance/outbox;
- projection commit succeeds but reply is lost: same P resolves the outcome without duplicate output;
- JetStream unavailable after PG commit: outbox remains pending and replayable;
- PubAck lost: publisher retries the same O;
- consumer DB commit succeeds but ACK is lost: redelivery has no second business effect;
- broker duplicate window expires: consumer inbox still prevents duplicate effect;
- consumer DB restore predating an already ACKed JetStream effect reconciles its inbox/checkpoint with broker cursor or replays retained canonical PG outbox before effects are marked complete;
- PostgreSQL failover/PITR after source ACK preserves the accepted I4 receipt under the declared RPO, or an independent durable source journal replays the same K/S before CURRENT serving;
- external side effect after consumer DB transaction commits uses a downstream outbox and destination idempotency/reconciliation; otherwise effect delivery is explicitly at-least-once;
- backup/restore or replay after a newer tombstone: no resurrected item, relation, summary or graph generation;
- source-grant revocation and user forget are separate typed events with exact grant vs exact subject scopes; a user forget is first durably accepted in the independent RRL, then sends ordered retraction/tombstone to already delivered sinks and each reports its actual terminal state; an irreversible external effect is never falsely marked undone;
- a grant-specific revoke temporarily fails closed only for its subject-scope, then preserves separately verified independent authority; unrelated subjects/tenants remain ACTIVE;
- HMAC/digest key rotation with lawfully deleted payload bytes either retains the scoped old verify-only key through replay horizon or retires the old source/operation epoch; an unverifiable replay is never treated as a fresh event;
- RRL permit-signing key rotation retains old verify-only public keys through every outstanding permit/replay horizon; a signed receipt from an unknown, expired or explicitly revoked key cannot authorize P2;
- raw payload retention follows source/purpose policy; transport/log/DLQ contain no raw source body; payload purge leaves only the minimum permitted scoped non-content anti-replay tombstone;
- an authentic connector with no valid grant for the exact data subject, project/namespace, source class or purpose cannot obtain I4; a valid subject grant with an unregistered/invalid issuer cannot obtain I4; delegation is accepted only when the delegation chain is verified;
- RRL append authority is tested independently: USER_FORGET requires the subject or verified delegate; GRANT_REVOKE requires the exact grant owner/authorized revoker; K/D_op binds actor, typed action and exact target scope;
- untrusted CLI/caller metadata cannot forge issuer, subject, grant, scope, purpose or verified state;
- source-origin event digests are immutable, keyed, domain-separated and scope-bound; low-entropy digests do not leak across tenants;
- JetStream, logs, metrics, tracing and DLQ contain only opaque references/minimal routing data, not raw personal source payload; access to the protected source store and deletion keys is scoped and audited;
- ordinary factual ContextPack/prompt never includes M0 candidates or episode summaries; a separate restricted review request preserves attribution, unverified status and ACL, and cannot be consumed as factual evidence;
- periodic and manual/CLI auto-extract callers share the same service-level authorization gate, and every initial writer of raw/eligible factual MemoryItems is guarded before it creates the initial MemoryItem or raw-event envelope;
- G2 `limit + 1` or equivalent same-snapshot sentinel detects truncation; bounded result cannot report COMPLETE while `has_more` is true or unknown.

Independent oracle tests must model accepted raw event and projection as separate commits; production copy-forward code cannot be its own oracle.

## 11. Current as-built status — not claims of completion

| Capability | Current finding | Status |
|---|---|---|
| Independent raw-event ingress from chat/connector | Not found in inspected production call paths | NOT_ESTABLISHED |
| Authenticated source registry / explicit capture receipt | Not found in inspected create_memory_item/CLI path | NOT_ESTABLISHED |
| Current CLI CreateItem actor binding | Generic writer does not verify end-user/operator principal or capture grant | NOT_AUTHENTICATED |
| Initial factual MemoryItem/raw-envelope write gate | `create_memory_item` creates both from caller input; a shared source-authority persistence gate is not established by the inspected path | NOT_IMPLEMENTED / NOT_VERIFIED |
| D1 auto-extract | Reprojects a subset of caller-created MemoryItem envelopes | IMPLEMENTED_AS_REPROJECTION |
| M0 authorized projection allowlist | No independently verified source class established | POLICY_DECISION_EMPTY; RUNTIME_ENFORCEMENT_NOT_IMPLEMENTED/NOT_VERIFIED |
| Periodic/CLI auto-extract pause | Periodic maintenance registration and CLI entry point exist; live service state was not observed | PAUSE_RECOMMENDED_NOT_CONFIRMED; LIVE_STATE_UNKNOWN |
| Caller-declared candidate exclusion from factual serving | Candidate labels/policies exist, but complete current retrieval-to-prompt exclusion was not demonstrated by this source audit | NOT_VERIFIED |
| Projection uniqueness | NOT EXISTS + advisory lock, no DB-enforced unique projection receipt | LOCK_DOMAIN_ONLY / GLOBAL_IDEMPOTENCY_NOT_ESTABLISHED |
| PostgreSQL ACK durability across failover/restore | Production replication/failover RPO and restore replay contract were not inspected | NOT_VERIFIED |
| Independent revocation recovery ledger | No separate monotonic deny-only ledger or restore anchor found in inspected implementation | NOT_IMPLEMENTED / NOT_VERIFIED |
| M1 canonical relation mutation | Separate D1/D2 stores exist; automatic authorized write pipeline not established here | NOT_ESTABLISHED |
| D2 MCP remember | Explicit one-shot path; guard-bypass defect may permit repeated current/active cards; no DB row audit | SOURCE_PATH_DEFECT / NO_AUTOMATIC_RETRY |
| G2 coherent relation read | Current D2 ContextPack one-hop only; no evidenced shared READ ONLY REPEATABLE READ cut for cards+edges or same-snapshot completeness sentinel | NOT_QUALIFIED |
| Passive read invariance | Current source paths include durable touch side effects | CORRECTION_REQUIRED |
| R1 retained GraphGeneration serving | No production runtime consumer established | NOT_WIRED |
| Forget physical erasure | Retraction/read-suppression is separate; all-sink purge receipts not established | PHYSICAL_PURGE_NOT_PROVEN |

The above is a static source/document finding. No DB rows were inspected. No duplicate MemoryCards were observed or established. No live service or deployed runtime state is asserted from source code alone. In particular, `POLICY_DECISION_EMPTY` is not proof of enforcement: the periodic worker is registered and the CLI can invoke it; this draft does not install a shared service guard, fence the initial `create_memory_item` write, or change scheduling. Until a separately authorized implementation and verification, actual projection blocking, initial raw-fact write blocking, complete candidate exclusion from factual prompts and live worker state remain UNKNOWN.

## 12. Decisions still open / gates unaffected

- #358 remains authoritative for relation cardinality, qualifier, temporal overlap, source precedence and correction ordering. Until adopted, UNKNOWN means no guessed supersession.
- Exact issuer/source registry, operator capability and user consent/grant lifecycle are not implemented by this note.
- RRL is a mandatory proposed recovery authority for acknowledged revocation/forget epochs; no implementation, independent replica/archive, freshness lease or restore proof exists in the inspected project state.
- Exact source event/revision ordering and whether a source has a contiguous sequence domain must be established per source; do not invent watermarks.
- Retention is source- and purpose-specific, policy-versioned and subject to data minimization. Raw personal payload belongs in the minimum necessary protected source store; it must not be copied into JetStream messages, ordinary logs, metrics, tracing or DLQ bodies. Transport events should carry opaque receipt/reference IDs and minimal routing metadata. Apply encryption at rest/in transit, key separation and scoped access audit. Digests for low-entropy or personal payloads must be keyed, domain-separated and scope-bound; do not emit a global plain content hash that enables dictionary/linkage attacks.
- K/S/A/P/O/consumer-inbox receipts and tombstones must not be purged while any supported client retry, source replay, delayed broker redrive, backup/PITR restore or consumer rebuild could present the corresponding identity again. Their retention horizon is at least the maximum of those supported horizons. After payload deletion, compact to the minimum legally permitted non-content anti-replay tombstone; if a replay horizon remains open-ended, retain the fence or retire the source/consumer epoch before purging it. No universal fixed duration is selected here.
- Source-grant revocation, user forget/retraction, per-sink purge completion and backup erasure are separate states; see §6.
- Current PostgreSQL deployment version/capabilities must be checked before using any version-specific INSERT/RETURNING syntax. Unique constraints are required as the integrity arbiter; a preflight SELECT is not.
- No technology dependency or external graph engine is selected.

AGOP Stage B / Graph Core Gate 3 / Stage C / POC-1 and other protected-operation states are unchanged. This design note grants no source, schema, DB, build, test, benchmark, VM, host, service, runtime or deployment permission.

## 13. Review status and sources

Cross-role inputs and review history:
- H1 Mira: source authority and privacy disposition, source-origin addendum, and exact review `3f0a4f5d-2bef-48de-aa3d-e69b6700fd73` of the first draft fingerprint. Verdict `MODIFY`; P1 findings included authority before S, direct-writer gate, post-P2 revocation, candidate prompt exclusion, consumer inbox and forget truthfulness.
- H2 Atlas: source-origin/SRE disposition, PostgreSQL-first design and precision addendum `bd323793-6533-46e3-ae31-e17490588053`; exact review `7fb1b222-3dfa-43aa-9ab4-89f997e909b3` of the first draft fingerprint. Verdict `MODIFY`; P1 findings included all-writer persistence gate, exact scoped K/S/P/O identities, partition/order, PostgreSQL failover/RPO, consumer DB restore, external effects and shared revocation fence.
- H3 Logos: raw-origin formal reconciliation `5fc7e0f4-6061-4abe-8317-673d496fa268`; PostgreSQL-first failure-schedule review `5b3cdf86-72af-44c7-bab2-be118371040d`; exact review `545e4db9-36ab-43ee-811b-ed22b1e6c1ca` of the first draft fingerprint. Verdict `MODIFY`; P1 findings included policy-empty vs enforcement-not-implemented, post-P2 revocation, issuer partition/incarnation/gap semantics and bounded G2 completeness. H3 review explicitly used only H0's summary/fingerprint, not a file read.

The first draft fingerprint `13c3c08efe18417b7bef7b0323d545fa4cb7fa8876bd583d617ea37cc065a276` received three `MODIFY` results. The bounded corrections are now incorporated into this revised workbench candidate; those prior reviews are inputs, not approval of the revised fingerprint. Exact-hash re-review of the revised candidate is pending. No adoption or implementation authority is implied.

Controlling internal inputs:
- architecture-renewal/304_GRAPH_CORE_WMA_IMPLEMENTATION_SEQUENCE_AND_ADMISSION_DECISION_20261205.md — first serving route is canonical one-shot SQL; retained R1 is conditional; passive retrieval is read-only for durable memory semantics; G2 needs a coherent cut.
- docs/AMAI_GLOBAL_MEMORY_ROADMAP.md — raw event append → extraction → policy/scope → verification/conflict → truth write → async indexing.
- docs/ARCHITECTURE.md — PostgreSQL canonical truth; NATS feed transport; Qdrant/SQLite derived.
- docs/OPERATIONS.md — separate authenticated principals, scope and source-event contracts.
- AGOP #12 — reproducible execution/manifest controls; no Stage B authorization granted.

External primary references for the chosen transport/database semantics:
- PostgreSQL INSERT / ON CONFLICT: https://www.postgresql.org/docs/19/sql-insert.html
- PostgreSQL transaction isolation: https://www.postgresql.org/docs/19/transaction-iso.html
- PostgreSQL explicit/advisory locks: https://www.postgresql.org/docs/19/explicit-locking.html
- NATS JetStream concepts and delivery semantics: https://docs.nats.io/concepts/jetstream
- NATS JetStream publishing and message-ID deduplication: https://docs.nats.io/using-nats/developer/develop_jetstream/model_deep_dive
- etcd 3.7 API guarantees (linearizable reads vs watch guarantees): https://etcd.io/docs/v3.7/learning/api_guarantees/
- etcd 3.7 transactions and compare-and-swap: https://etcd.io/docs/v3.7/learning/api/
- etcd 3.7 snapshot recovery: https://etcd.io/docs/v3.7/op-guide/recovery/

**Final label:** DESIGN DRAFT / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED. H0 retains final technical adjudication after H3's bounded formal cross-review; no Stage/Gate promotion is implied.

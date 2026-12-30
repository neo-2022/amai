# Статус реализации Amai
## Current Graph Core / Memory-WMA architecture reconciliation — 2026-12-17 — immutable R8 correction chain B73-B79

- Canonical engineering-document root: /home/art/amai-workbench; product source checkout: /home/art/agent-memory-index; B73-B79 were authored in isolated worktree /home/art/.devspace/worktrees/agent-memory-index-6ddcacbf and published to Workbench architecture-renewal/ as byte-identical files. No product source, schema, SQL, DB, service or runtime code was modified by this publication.
- Current additive design lineage: B73 SHA 97b88664072ff17cb7d3751ca0ff4c862d04809e5ae7149426a1187bfc20c700; B74 SHA 73113341bc394dc649035b9032b1c0c5276f66fcce2940ac8cfc36fb1eca4511; B75 SHA 370ae234ab6f53a0b5ab33fbf913229939c2ce653d098a2c0012979053a69a6e; B76 SHA 46533fc9fadbae6e6d35d1e4b13312a09b218940e7993410fcf7b7b2bad6ee33; B77 SHA 031faaa0ff80e4b45028471c9ad9b5af03bee7d8e54eb98ffdf0cbbbfb59332f; B78 SHA 398dbba06b07e94d618a7c793203b7306fe856a96a14e54a960083e172b40efb; B79 SHA 8e8cad93240fcc166e308364095f77db3ab8a0a1cadc0bf1363b076d0744de87. Each immutable file is stored under the matching architecture-renewal/92..98 filename; see the architecture-renewal README/CHECKPOINT and owner docket for exact sizes, line counts and review lineage.
- B75 H3 manual Stage-A review: ACCEPT-WITH-CORRECTIONS. B77 H1 exact-delivered-text security/privacy review: ACCEPT-WITH-CORRECTIONS. B78 H1 exact-delivered-text review: ACCEPT-WITH-CORRECTION. B79 exact payload has been delivered to H1 in two contiguous hash-verified parts; final H1 review pending. H2 B76 SRE/concurrency review pending under its existing BLOCKED #41 scope. H3 B77 PART1 remains queued/unpicked while H3 connection is expired; #332 remains BLOCKED/STRICT NO-RESUME. These are mailbox-only design inputs, not TaskCtl review_result, source audit, formal proof, test evidence, security sign-off or adoption.
- B79 adds (a) a requirement to prove the fallback aggregate itself non-isolating under repeated queries, differencing and cross-sink joins, suppressing even global output if isolating; and (b) distinct O32 lost-ACK/crash recovery interleavings for R reservation and cleanup-obligation writes, with same-operation reconciliation and no timeout-to-never-began inference. B79 remains PROPOSED / DESIGN ONLY / NOT ADOPTED / NOT FROZEN / TESTS NOT RUN / NO IMPLEMENTATION GO.
- POC-1 remains PRE-EXECUTION HOLD. Read-only host requalification on 2026-12-17 found no amai-stageb systemd unit, AppArmor profile inventory unreadable, no dedicated cgroup limits, no separate scratch quota evidence and an unconfined H0 shell (NoNewPrivs=0, Seccomp=0). QEMU is present but no guest was booted; tests/build were not run. Do not use DevSpace host fallback.
- The R8 correction chain does not promote the isolated R3 candidate into canonical product implementation. Canonical inventory still does not establish a runnable production Graph Core runtime. Resource budgets and R-owner / cleanup / policy authority facts remain UNKNOWN/OWNER_POLICY pending exact source and owner evidence.
- Gate status unchanged: Gate 3 NO-GO; Stage B unaccepted/unqualified; POC-1 HOLD; Stage C excluded; Crosswalk R2 D2 201-386 PARTIAL/BLOCKED/NOT READ. This is an architecture/documentation state update only, not implementation or acceptance evidence.


## Historical Graph Core / R3 assurance — 2026-12-10 — #446 snapshot (superseded by current 2026-12-17 R8 reconciliation)

- #446 immutable corrective successor: architecture-renewal/446_R3_CHILD_DISPATCH_EGRESS_DRAIN_AUTHENTICATED_ALLOCATOR_RECEIPTS_PRODUCER_FREEZE_AND_ABORT_ORDER_ERRATUM_20261210.md; SHA-256 6454b4bfd6d9fa0a86a73e8971ac12d66160b6fa39ec6e655a3a9894b1146ddb; 489L/44,538B/mode0600/nlink1/dev66306/inode113118950. H0 independently read all 489 lines to EOF and verified exact readback/PRE=POST; #444 stayed unchanged at SHA df1b5b6b1d374410482f35ed4ceb6d659d5e645162036d7b0d52c042b3ae5a98; H0 source/output leases released and path-specific ZERO_LOCK confirmed. PROPOSED / DESIGN ONLY / NOT ADOPTED.
- #446 closes the three conditional H1 #445 P2 gaps: separate descendant admission, actual sender egress and ultimate downstream terminality; authenticated allocator-fence receipt envelope with issuer/audience/key/trust/freshness/anti-replay; explicit global allocator sequence or per-producer typed namespaces with frozen set/prefixes/holes. It also integrates H3's acyclic preliminary cancellation-only intent -> local drain/receiver tombstone -> final common capacity ABORT -> durable local release/free-map; effect drain/revoke remains separate.
- H1 exact-hash child AMAI-20261210-ab7e115c is READY and assigned to H1 permanent role for claim under H1 own current TaskCtl session 9f3acffa-21ce-4bf0-8469-c37e9540c830. Sole input #446; sole output architecture-renewal/h1/447_H1_R3_446_CHILD_EGRESS_RECEIPT_TRUST_PRODUCER_ABORT_SECURITY_REVIEW_20261210.md. H1 notice 45d84205-40e1-494d-99ea-d04e59815f69 is queued; at latest TaskCtl check current H1 session pointer was idle. No claim, file read, report or verdict is assumed yet.
- H2 message-only SRE challenge 0f8630f4-e02e-40c2-825d-9154baa08cb1 and H3 message-only formal challenge 01c61b0a-5a16-4e86-84fd-fb960eba3a58 are queued. Their scope is #446 only; H2 #41/#322/seven pins and H3 #331/#328/#332 quarantine remain untouched. H2's #444 abort-order cross-check af382bef-bbc8-4e19-8930-333e75cb99bc and H3 second-pass formal c7c3ec76-81a8-4854-9549-661e495ceaa6 are received/ACKed; they confirm preliminary common cancel intent is authorization for local fences only, never final ABORT/release, and local receipt/control capacity is needed in each owner domain.
- R3 owner docket extends through OD-174; all R3-OD-01..174 remain OPEN / OWNER_UNKNOWN / NOT_PROVEN. H2 #41 remains BLOCKED/e3/g1/rev600; external TaskCtl not_linked and exact lease/read-ledger state UNKNOWN. H3 #332 remains BLOCKED/e1/g1/rev313/17-of-43/strict NO RESUME; historical read extent and GLOBAL_OLD_WRITER_DRAIN remain UNKNOWN/NOT_PROVEN.
- Graph Core + Memory/WMA remains primary. #431–#446 are design-only R3 side-chain work, not product implementation progress. No source/schema/tests/proof manifest/benchmark/VM/DB/runtime/service/deploy change. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Historical Graph Core / R3 assurance — 2026-12-10 — #442 proposed; H1 exact-hash review in progress at that checkpoint

- #442 immutable candidate: architecture-renewal/442_R3_ABORT_FENCE_HANDSHAKE_TERMINAL_CAPACITY_EFFECT_MANIFEST_AND_STREAM_EMISSION_ERRATUM_20261210.md; SHA-256 1d1ac1c62dbafdf06c3714b1a9f744a50fdabfd2f900f3b03c876c932f6772bd; 363L/39,425B/mode0600/nlink1/dev66306/inode113118872. H0 independently read full source to EOF; PRE=POST exact; #440/#441 unchanged; H0 exact leases released and path-specific ZERO_LOCK verified. PROPOSED / DESIGN ONLY / NOT ADOPTED.
- #442 Model A abort lifecycle: ABORT_FENCE_REQUESTED closes new PrepareId generation; every participant serializes TryReserve against durable local InstallReserveFence and drains all old-generation HELD/PREPARING/ALLOCATING/async calls; exact ABORT_FENCE_INSTALLED ACK only when each operation is durable HELD/charged or cancelled/proven unable to allocate; final common ABORT_RESERVATIONS waits for complete frozen participant ACK set; each local RELEASED_DURABLE precedes physical reuse. Model B one-use common permits requires complete issue/claim/charge/void drain; Model C copied generation without local fence/commit CAS is unsafe.
- #442 defines TerminalCapacityManifestRoot and non-borrowable generation-bound physical CapacityTokens across common quorum, participants, every promotion-eligible replica/volume, provider send/child journals, ultimate receivers and required stream gateways; WAL/index/metadata/replication/COW/compaction/recovery/control overhead included. CapacityToken is distinct from Authority/Fence token and invalidated by physical generation change. DownstreamEffectManifestRoot enumerates child/fan-out requests and receiver terminal receipts before CANCELLED_NO_EFFECT. StreamEmissionFenceV1 establishes per-gateway no-new-app-to-transport-handoff after full gateway ACKs; already-buffered transport bytes are not recallable.
- H1 exact-hash TaskCtl child AMAI-20261210-3a4f98c7 is IN_PROGRESS under H1 own current session 9f3acffa-21ce-4bf0-8469-c37e9540c830. Sole input #442; sole report target architecture-renewal/h1/443_H1_R3_442_ABORT_FENCE_CAPACITY_EFFECT_MANIFEST_STREAM_SECURITY_REVIEW_20261210.md. H1 notification 879b451f-db5a-4f5b-aa26-5301a8bcc9c1 delivered; H1 checkpoint rev717 active and externalTaskRef verified to this TaskCtl child, owner/session verified and consistent. Exact H1 #442 READ lease/report write/readback/release state is checked separately; no H1 verdict yet.
- H2 message-only SRE challenge ce675084-70fe-4a21-8a28-dee130374631 and H3 message-only formal/oracle challenge 73d358df-9254-46f9-922e-4f2b777931ba queued. No H2 #41/#322/seven pins or H3 #331/#328/#332 quarantine paths may be touched.
- Owner/evidence docket extends through R3-OD-145; all R3-OD-01..145 remain OPEN / OWNER_UNKNOWN / NOT_PROVEN. H2 #41 remains BLOCKED/e3/g1/rev600; external TaskCtl not_linked and exact lease/read-ledger state UNKNOWN. H3 #332 remains BLOCKED/e1/g1/rev313/17-of-43/strict NO RESUME; historical protected read extent and GLOBAL_OLD_WRITER_DRAIN remain UNKNOWN/NOT_PROVEN.
- Graph Core + Memory/WMA remains primary. #431–#442 are design-only R3 side-chain work, not product implementation progress. No source/schema/tests/proof manifest/benchmark/VM/DB/runtime/service/deploy change. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.




## Historical Graph Core / R3 assurance — 2026-12-10 — #440 H1 exact review complete; H2/H3 follow-up challenges active

- #440 immutable candidate: architecture-renewal/440_R3_FORK_SAFE_TX_OUTCOME_JOINT_MEMBERSHIP_SINK_FENCE_DURABLE_RESERVATION_AND_STREAM_REVOKE_ERRATUM_20261210.md; SHA-256 7b6477fda69ba01d96bfe62ee652187a48d8a62e0b62b2ce7833d1dbb36b5c4e; 400L/42,119B/mode0600/nlink1/dev66306/inode113118871. H0 independently read full source to EOF; PRE=POST exact; H0 leases released and path-specific ZERO_LOCK verified. #438/#439 inputs unchanged. PROPOSED / DESIGN ONLY / NOT ADOPTED.
- H1 exact-hash report #441: architecture-renewal/h1/441_H1_R3_440_FORK_MEMBERSHIP_SINK_RESERVATION_STREAM_SECURITY_REVIEW_20261210.md; SHA-256 48f8a045908faa3bc6355ea030d318a9e484a106dbc67f46e6927dc523b84199; 206L/34,941B/mode0600/nlink1/dev66306/inode113118873. TaskCtl AMAI-20261210-32b332f8 DONE after H0 independently read #440/#441 to EOF, verified exact PRE=POST fingerprints/metadata and both paths' ZERO_LOCK. TaskCtl pass is report/execution/scope/custody quality only; H1 technical MODIFY P0=0/P1=1 conditional/P2=2 conditional/P3=1 conditional remains. #440 is not adopted; no security sign-off or runtime claim.
- H1 findings: P1 requires an explicit StreamEmissionFence/receipt serialized against common HOLD at the actual outbound handoff; P2 requires independently receipted TerminalCapacityReservation across common quorum, participants and promotion-eligible replicas before fan-out; P2 requires a frozen DownstreamEffectManifestRoot covering every accepted child request and terminal receipt before CANCELLED_NO_EFFECT; P3 clarifies three terminal dispositions plus nonterminal TX_COMMIT_UNKNOWN. PostgreSQL/SQS comparator attribution passed H1's official URL check.
- H2 message-only #440 SRE response a880a133-0f06-40c2-a5d4-b6b3095059b2; H0 ACK 07bd0b40-eccb-4c0b-bd1c-df2229c2a4f1. Conditional P0 concerns: adopted quorum prefix/branch ancestry and old-primary fencing for async divergent suffix; native DB leader must be allowed for control-plane recovery while protected gate stays quarantined; provider request already sent remains UNKNOWN until ultimate receiver same-ID terminal result; physical reserves must cover common quorum/WAL and every promotion-eligible participant/replica volume incarnation; stream guarantee is no new egress handoff after all gateway HOLD ACKs, not recall of TCP/kernel/client-buffered bytes.
- H3 message-only #440 hand-derived response f6f0a787-090d-4e79-80f3-485e7a2c9bd0; H0 ACK f01b06de-d8fd-434c-a415-7f8f74e5080c. It independently derives P0-class conditional schedules for quorum-certified adopted branch vs divergent suffix, DB native election/control-plane vs protected gate, ultimate receiver as last irreversible boundary, crash-safe reserve/RELEASED WAL ordering and stream partial-write ambiguity. No solver/Lean execution or proof claim.
- H3 follow-up partial-order map 14707ab5-5f47-4667-b9f9-0f5c4a8c7698 separates common C, DB D, participant O_i, receiver R and egress E; a cross-domain receipt does not serialize the domains. It identified a conditional P0 stale-HELD-after-common-ABORT race: local TryReserve may read RESERVE_INTENT, then commit HELD after common ABORT_RESERVATIONS. Candidate response is ABORT_FENCE_REQUESTED/new coordinator generation, participant-local durable fences and ABORT_FENCE_INSTALLED receipts, final common ABORT, then local RELEASED; an equivalent participant CAS is acceptable only if it rejects all old/in-flight generations at the actual HELD commit boundary. This remains hand-derived and is NOT ADOPTED pending H2 SRE cross-check 2ccf1e40-ed58-439b-a350-4ea01b520e9e.
- H2 follow-up challenge 181bb5c1-9063-4734-9a29-ee4268fa3808 asks for physical reserve topology/failure matrix (common quorum, participant, replica/volume, provider egress, ultimate receiver, stream gateway). H3 follow-up 3f2d5ee6-81dd-4c8d-8eda-72004c286545 asks for a linearization/partial-order map of common, DB, provider, reservation, restore and stream boundaries. Both are message-only; replies pending.
- Owner/evidence docket extends through R3-OD-141; all R3-OD-01..141 remain OPEN / OWNER_UNKNOWN / NOT_PROVEN. H2 #41 remains BLOCKED/e3/g1/rev600; external TaskCtl not_linked and exact lease/read-ledger state UNKNOWN. H3 #332 remains BLOCKED/e1/g1/rev313/17-of-43/strict NO RESUME; historical read extent UNKNOWN and external GLOBAL_OLD_WRITER_DRAIN remains UNKNOWN/NOT_PROVEN.
- Graph Core + Memory/WMA remains primary. #431–#440 are design-only R3 side-chain work, not product implementation progress. No source/schema/tests/proof manifest/benchmark/VM/DB/runtime/service/deploy change. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Historical R3 #438 status — 2026-12-10 — superseded by #440 live section

- #438 immutable corrective candidate: architecture-renewal/438_R3_TX_COMMIT_UNKNOWN_DUAL_MEMBERSHIP_PROVIDER_WORKER_FENCE_AND_RESERVATION_RECOVERY_ERRATUM_20261210.md; SHA-256 6f372fbf95472fb0051216158798731abff0826dc1700d68a50616538476368a; 428L/39,463B/mode0600/nlink1. H0 independently read full file to EOF and verified exact readback; #436 remained unchanged; both H0 exact leases released and path-specific ZERO_LOCK confirmed. PROPOSED / DESIGN ONLY / NOT ADOPTED.
- #438 addresses five gap groups: TX_COMMIT_UNKNOWN across failover/lost COMMIT ACK; dual membership of common ParticipantManifestRoot/MembershipEpoch and DB-native quorum config/term/timeline; provider fencing of queued/dequeued/callback/retry workers; durable ReserveIntent/PrepareId and ABORT_RESERVATIONS with participant abort credits/stale coordinator fence; RestoreReady(H) separated from actual operation-boundary authorization.
- H1 exact-hash child AMAI-20261210-2cc2e3b2 is IN_PROGRESS under H1 own current TaskCtl session 9f3acffa-21ce-4bf0-8469-c37e9540c830. Sole input #438; sole report target architecture-renewal/h1/439_H1_R3_438_SECURITY_PRIVACY_ASSURANCE_20261210.md. H1 currently holds the exact READ ONLY source lease; report target was still absent at latest check. H0 awaits H1 full read/POST/report/lease release and will independently verify the report before report-quality TaskCtl adjudication. This review is static only; no implementation/security sign-off.
- H2 message-only SRE challenge 429c9f7c-0b1c-492e-b022-1fe1b81a2116 received as message 3fe0b9b3-0669-4eaa-8311-282c4ab6ff8f; H0 ACK 0777acfa-26c8-40f3-8c04-4950a4778714. Conditional P0 concerns: absent TxId on a forked successor timeline is not ABORT until winning quorum lineage and old-primary fencing are proven; common/DB membership needs an explicit joint transition and DB-side promotion gate; local tombstones cannot revoke already-sent provider requests; reserve common ABORT capacity before participant fan-out and persist local RELEASED before capacity reuse. P1 concerns include partial-intent capacity hoarding/fairness and per-chunk stream currentness.
- H3 message-only formal/oracle challenge 9ec8e7a5-3bef-4e6c-9954-fb01b80ec9d8 received as message 266cf247-fb6b-4170-b39f-068218f1b03f; H0 ACK b053ca36-19b6-41bf-ad44-030d9ff9f615. Hand-derived only, no solver/Lean execution. It independently confirms conditional P0 assumptions: recoverable TxId-to-commit-record proof on the adopted timeline; explicit joint-consensus/common-membership transition token; provider fence at actual irreversible sink boundary; pre-reserved common ABORT and local durable release credits; per-operation and per-stream revalidation after RestoreReady(H) and later HOLD(H+1). Both role responses are design inputs only, not TaskCtl results or formal proof.
- Corrected #334 identity: TaskCtl AMAI-20261203-df8b2376 is H2's analytical tensor/decomposition-cost/SRE report only; report-quality PASS did not prove external JVPS/DevSpace sink fencing or global process/FD drain. No separate canonical global writer-fence task named #334 was found. The old H3 #332 blocker reference is stale/overloaded; actual external GLOBAL_OLD_WRITER_DRAIN remains UNKNOWN/NOT_PROVEN. H3 acknowledged the correction in message b220dbb0-2907-4a76-a855-4d830c6a4dfe.
- Owner docket extends through R3-OD-125; all R3-OD-01..125 remain OPEN / OWNER_UNKNOWN / NOT_PROVEN. H2 #41 remains BLOCKED/e3/g1/rev600; external TaskCtl not_linked and exact lease/read-ledger state UNKNOWN. H3 #332 remains BLOCKED/e1/g1/rev313/17-of-43/strict NO RESUME; historical read extent UNKNOWN and external global writer/process/FD/sink drain UNKNOWN.
- Graph Core + Memory/WMA remains primary. #431–#438 are design-only R3 side-chain work, not product implementation progress. No source/schema/tests/proof manifest/benchmark/VM/DB/runtime/service/deploy change. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Historical Graph Core / R3 assurance — 2026-12-10 — #436 proposed / independent review pending at that checkpoint

- #431 immutable common-fence composition: SHA-256 `812c5e830a5d4d5453eacbd9e037e814ff9683fb33d8143731c104c479633101` (344L/33,790B); H0 self-read PRE=POST. One AuthorityCurrentnessFenceLogV1 remains the sole proposed cross-owner order; R6 DispatchFenceLogV1 is a view.
- #432 conditional-commit/recovery successor: SHA-256 `804d3bbe2dc87cf9ac4f7f5276318d75cf705440933225606de3bb339a59b635` (415L/37,970B); PREPARED_ALL inert; COMMIT conditional against exact prepare/head/source/home/grant state; downstream EffectId idempotency or UNKNOWN; recovery/compaction lifecycle.
- #433 sink-fence/snapshot/control-reserve successor: SHA-256 `b5d85f14457ea8d5233758f902d8882e4fd48cb95cef5d4de2041847cb79a776` (292L/28,042B); durable Hold apply before sink ACK; BeginEffect/fence same sink CAS; SnapshotVector and pre-reserved owner terminal capacity.
- #434 closed-world route/source fence/effect drain successor: SHA-256 `cbb9f4c04365d21373c04580d4a30e10a7d4d08bd2fd8bd9553f0d98a266d01f` (375L/36,136B); ParticipantManifestRoot/SinkIngressRegistry, SourceWriteFence, separate admission cutoff vs effect drain, causal SnapshotVector and per-owner reserve.
- #435 DB commit-fence/provider/replica successor: SHA-256 `fabb4b2870b8d44cde536d043c1a027d8ca3c3465b9e2a8dc05d333697b86b21` (313L/30,841B); actual DB COMMIT fencing, old transactions/session drain, provider Cancel-vs-Execute terminal receipts, per-replica physical reserve and promotion guard.
- #436 latest immutable proposal: `architecture-renewal/436_R3_HOLD_PENDING_REPLICA_REJOIN_PROVIDER_OUTCOME_AND_FRESH_RESTORE_HEAD_ERRATUM_20261210.md`, SHA-256 `f0fa2be1d9229316fbfd8c76d811108223726b98b091a0b7c7c74f1f4a338c04` (300L/28,048B). H0 full self-read PRE=POST; exact lease released. It explicitly separates COMMON_HOLD_COMMITTED/HOLD_PENDING from SOURCE_DB_FENCE_COMMITTED/SOURCE_WRITERS_DRAINED/SOURCE_REPLICA_SET_FENCED/SOURCE_FENCE_ACKED; defines DB shared/exclusive or commit-time conflict; quarantines offline replicas until membership rejoin/fence/reserve/tail; distinguishes provider SUCCEEDED/FAILED_NO_EFFECT/CANCELLED_NO_EFFECT/PARTIAL_EFFECT/COMPENSATION_REQUIRED/UNKNOWN; requires provider idempotency expiry no-blind-retry and fresh-head H restore catch-up.
- #435 cross-role message-only reviews: H1 7fa0fa1c (P0=0/P1=1 conditional/P2=4/P3=1), H2 cf5b8a96 and H3 fa6e89f0 agree on commit-time DB fence, HOLD_PENDING, old sessions/prepared tx, offline replica promotion, provider terminality/partial effect and fresh-head restore. H0 ACKs 3b18ac8c, 220f8329 and 2e5a0092 stored.
- #436 independent message-only review requests pending: H1 4682fea7-78d0-4c52-b611-ef7f8799eee2; H2 3a0b6c92-6e9b-4dae-a879-436784238cd5; H3 bae5a918-4513-48c7-8fb8-af6d1394c9a8. No exact-hash agent audit, TaskCtl review_result, implementation review, owner approval or security sign-off has occurred.
- Owner docket extends to R3-OD-111..115; all R3-OD-01..115 remain OPEN / OWNER_UNKNOWN / NOT_PROVEN. H1 checkpoint rev708/no active task pointer; H2 #41 BLOCKED/e3/g1/rev600; H3 #332 BLOCKED/e1/g1/rev313/17-of-43/strict NO RESUME.
- Parent Graph First TaskCtl AMAI-20261111-8091f46a remains IN_PROGRESS under same H0 owner/session, attempt 492. Graph Core + Memory/WMA remains primary; #431–#436 are design-only R3 side-chain artifacts, not product implementation progress.
- No R3 implementation/schema/tests/proof manifest/benchmark/VM/DB/runtime/service/deploy. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.
## Live Graph Core / R3 assurance — 2026-12-10 — #419 adjudicated / #421 H1 review queued

- #407 H1 MODIFY P0=0/P1=0/P2=1/P3=2; H0 #408 accepts three findings; TaskCtl ba8c654c DONE after report/scope/custody-only PASS; checkpoint rev690 completed.
- #409 H1 MODIFY P0=0/P1=0/P2=1/P3=1; H0 #411 accepts two findings; TaskCtl 5cfb03bc DONE after report/scope/custody-only PASS; checkpoint rev693 completed.
- #410 H1 MODIFY P0=0/P1=0/P2=1/P3=0; H0 #412 accepts sink-egress revocation/linearization; TaskCtl c5b23730 DONE after report/scope/custody-only PASS; checkpoint rev696 completed.
- #413 H1 MODIFY P0=0/P1=0/P2=1/P3=1; H0 #414 accepts parent grant consume/revoke and aged-lane principal quantum; TaskCtl 67b7664b DONE after report/scope/custody-only PASS; checkpoint rev699 completed.
- #415 H1 review_result 3d615ba4-e899-4977-a8d9-845c29cbab10 MODIFY P0=0/P1=0/P2=1/P3=2; H0 #416 accepts three findings. TaskCtl faca6c18 DONE after report/scope/custody-only PASS; checkpoint rev701 completed/consistent. #415 stays MODIFY / NOT ADOPTED.
- H0 #416 SHA 8e51720a8e1f13da5022bc505b8b8a9a6dcd46f3d15d523172796a45b40b3efe (177 LF/26,597B/0600), technical adjudication only. H0 #418 SHA 59f89807292e37b0b25cfbafc0903ebd8ff3baf51d989a5e74001f68033e5d2b (163 LF/22,232B/0600) accepts all three H1 findings on #417; #417 remains MODIFY / NOT ADOPTED.
- New immutable #417: architecture-renewal/417_R3_SINGLE_ISSUER_PARENT_AUTHORIZATION_AND_VECTOR_CREDIT_FAIRNESS_ERRATUM_20261210.md; SHA a78ddd57abadb99af86b24520b4627a6c4c71e94564377c3c18e2d4fe33daef9; 321 LF/33,192B/mode0600. DESIGN ONLY / NOT ADOPTED. It adds a single service-adapter permit issuer, non-spendable parent receipt, quorum/term consume/revoke, distinct effect commit, immutable operation/attempt identity, per-dimension fairness credits, precommitted control-plane RAM distinct from durable IO/network, Profile P root lifecycle and explicit cross-service ReadSet.
- H0 #420 SHA d1939258a3409c963ec2de75abec4d91588ece13cae0172d362daf1655bcc099 (159 LF/23,526B/0600) accepts three H1 findings on #419: post-consume CancelAuthorization/IssuePermit serialization; shared cross-principal conflict component; per-principal retained-occupancy ceiling as owner decision. #419 remains MODIFY / NOT ADOPTED. H1 TaskCtl 5ce1fbf3 DONE, checkpoint rev705 completed/consistent; admin PASS is report/scope/custody only.
- Immutable #421 SHA 005c454fce2448b76d99c7684755b0fe0c20f9838ae110fe3eb02c82fa507c6f (391 LF/33,595B/0600/nlink1/dev66306/inode113139969/mtime 2026-12-10 02:05:08.666161183 +0300), DESIGN ONLY / NOT ADOPTED; H0 full read PRE=POST and ZERO_LOCK. H1 TaskCtl AMAI-20261210-57b0136a READY/unowned; H1 note 8e38c64e delivered but not yet claimed (currentTask=null, checkpoint rev705 completed/consistent). Exact path ZERO_LOCK. H0 does not access #421 while H1 review is assigned.
- Owner/evidence docket SHA de09c2d42c6d6ebf3f47433589a298113aba9a9f8fa980c672c7b330988c6463 (698 LF/103,873B/mode0600) records 70 OPEN owner/evidence decisions. Owners and numeric resource/fairness/quorum/retention values remain OWNER_UNKNOWN/NOT_MEASURED.
- H2 #421 full resource advisory 97e55616 received; H0 ACK 3867e5d3 queued; H2 recommends durable pre-consume AdmissionIntent profile A for bounded recovery, with separate RAM/WAL/parent quorum/network/issuer/sink journals and bounded cancel queue. Volatile B is fail-closed but may retain orphan quota indefinitely. H3 #421 formal/oracle request f314d4e4 delivered; response pending. #41 remains BLOCKED/rev600; #332 remains strict NO RESUME/17-of-43.
- No R3 implementation/schema/tests/proof manifest, benchmark, VM, DB/runtime, service or deploy. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C excluded; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.


## Historical Graph Core/R3 snapshot — 2026-12-09 — #407 / #409

- H1 exact-hash review_result on immutable #405: `7959be80-5c8e-4851-b88c-19b5ced9115c`, MODIFY P0=0/P1=0/P2=3/P3=3. H1 PRE=POST, complete 516/516 read and ZERO_LOCK confirmed; TaskCtl `AMAI-20261209-cabeab73` DONE after H0 report/scope/custody-only PASS. H1 checkpoint rev687 is completed; external TaskCtl state done and cross-system consistency consistent. This is not a technical pass or security sign-off.
- H0 adjudication #406: SHA `eb6183c8ec473c2b192381df51aab8297a12e5901afb8f6ea7dcf5c4f25e3aa5`, 167 LF/19,622B/mode0600. H0 accepts all six H1 findings on #405: EdgeKey retention classification/erasure; trust root/credential lifecycle and independent verifier; atomic hierarchical WorkVector/AllocationVector transaction; source-scope/fairness; telemetry privacy/retention; namespace/lineage cardinality and orthogonal publication/reference state. #405 stays immutable MODIFY/NOT ADOPTED.
- New immutable #407: `architecture-renewal/407_R3_PRIVACY_TRUST_RESERVATION_FAIRNESS_LINEAGE_ERRATUM_20261209.md`, SHA `7f3096f0f627d53447da1dbbe076c83d8b2b4bdd32f4bfd0046d966d3fc58451`, 386 LF/30,928B/mode0600. It is DESIGN ONLY / NOT ADOPTED / NOT IMPLEMENTATION AUTHORITY. It explicitly separates CPU-only process-local Profile P from external-holder Profile X, adds owner-governed identity material/erasure modes, a versioned trust registry and independent verifier, global ReservationTransactionId coordinator, source-bound round-robin fairness, source telemetry ACL/retention and immutable one-to-one GraphNamespaceId/CatalogLineageId with orthogonal publication/reference state.
- H1 #407 exact-hash review_result `5ddfe63b-4283-4c35-ab77-ba2ca4d51939` is MODIFY P0=0/P1=0/P2=1/P3=2. Exact PRE=POST/ZERO_LOCK independently verified by H0. H0 adjudication #408 SHA `f631196f5bbfd8661faf1f616fe5435950af17e7c96a64e05f9e96552c7a168e` accepts all three findings. TaskCtl `AMAI-20261209-ba8c654c` DONE after report/scope/custody-only PASS; H1 checkpoint rev690 completed and cross-system consistency consistent. #407 remains immutable MODIFY/NOT ADOPTED.
- New immutable #409 `architecture-renewal/409_R3_TRUST_BUDGETROOT_IDENTITY_WITNESS_HOLDER_FAIRNESS_CAS_ERRATUM_20261209.md`, SHA `7d54aaca1c73e3c6ff753fab57326758edc328b116f4f6a5a0efe2ddc04c29a0`, 489 LF/41,283B/mode0600. DESIGN ONLY / NOT ADOPTED / NOT IMPLEMENTATION AUTHORITY. It incorporates H1/H2/H3 conditional findings: verifier anti-rollback watermark, EdgeIdentityWitness authority lifecycle, policy revision binding to telemetry artifacts, atomic immutable BudgetRoot and parent/child conservation, charge-before-prefetch/allocator capacity, Profile P process-instance terminality, close/freeze holder epoch, anti-Sybil fairness/vector-infeasible semantics and composite CatalogLifecycleRoot CAS.
- H1 exact-hash child `AMAI-20261209-5cfb03bc` is READY/unowned. H1 prior #ba8c654c child is terminal DONE; checkpoint rev690 completed; cross-system consistency consistent. H0 notice `400dcbd3-17a3-4399-9fa4-95b5da3b8958` is queued, delivery/claim not confirmed. Exact #409 PRE is pinned in TaskCtl: SHA `7d54aaca...`, 489 LF/41,283B/mode0600/dev66306/inode113139957/nlink1. H0 does not access #409 during H1 review.
- Additive owner/evidence docket `notes/GRAPH_CORE_R3_OWNER_DECISION_EVIDENCE_DELTA_20261209.md`, SHA `780afd3a91a432473957ec1f6b302a3c5858d8a140e1f03653a0a7096df12208` (249 LF/31,975B/0600), contains 21 OPEN decisions and closure evidence for identity/witness, TrustRegistry watermark, global parent grants, BudgetRoot, physical charging, Profile P/X, holder epoch, fairness, telemetry revision/differencing, namespace and CandidateRefSet. Accountable owners remain unassigned; numeric budgets remain OWNER_UNKNOWN/NOT_MEASURED.
- H2 advisory `d8a6a20f-7b28-4c82-bf1c-e7f9b642bde7` and H3 advisory `f9adb7e8-6633-4b7d-8745-2f5485766fed` are message-only design inputs, not TaskCtl review_results or proofs. H2 #41 remains BLOCKED/rev600. H3 #332 remains strict NO RESUME/17-of-43. New message-only #409 cross-review requests are queued: H2 `d0e4d571-4def-4f73-b646-ba1d021710da`, H3 `71327ad1-9e4f-47f6-93c8-e728b9aa9996`.
- R1/R2 remain frozen/MODIFY/NOT ADOPTED. No R3 source/tests/proof manifest. Unit tests NOT RUN; benchmark/VM/DB/runtime NOT RUN; Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 lines 201–386 remain PARTIAL/BLOCKED/NOT READ. H2 #41 remains BLOCKED/rev600; H3 #332 remains strict NO RESUME/17-of-43. Historical SOS remains OPEN/UNKNOWN.

## Historical architecture reconciliation — 2026-12-09 — integrated R3 normative correction contract

- **New immutable H0 contract:** `architecture-renewal/400_R3_NORMATIVE_CORRECTION_CONTRACT_AFTER_H1_ASSURANCE_20261209.md`, SHA-256 `2397d9af0be772e0e97d202c32b32a8324c0c803f0798acb7d82c9d3a050b0d4` (388 LF / 41,178B / mode0600). It incorporates H1 #413 findings with explicit branch-DAG identities, BaseId-scoped LocalEdgeId, single process-wide AmaiResourceGovernor, multi-process budget partition/shared reservation authority, five domain/six lifecycle boundary contract, named owner-map requirement and complete API no-mutation test matrix. It also integrates H2's message-only resource/SRE suggestions on immutable chunk indexes, cursor-based journal reads, no full-prefix COW clones and physical copy/allocation accounting (message `a6e6ef86-c88c-43da-9ffc-2b70a2ce3104`; design input only).
- **H1 #413 review lifecycle:** review_result `6d39f71e-15f1-4af6-b649-fe6f2ee4dd67`, MODIFY P0=0/P1=1/P2=3/P3=2; exact PRE=POST and ZERO_LOCK confirmed. TaskCtl `AMAI-20261209-413c012f` DONE after H0 `PASS_REPORT_EXECUTION_SCOPE_CUSTODY_QUALITY_ONLY`; H1 checkpoint rev672 completed. This pass is report-quality only, not approval of #398 or R3.
- **H1 #400 assurance:** review_result `a4a64a3d-6cf7-4438-a932-fd24b1f1794f`, technical verdict MODIFY P0=0/P1=0/P2=3/P3=2. Exact PRE=POST and H1 ZERO_LOCK confirmed; one-file scope only. TaskCtl `AMAI-20261209-88f9490e` DONE after H0 `PASS_REPORT_EXECUTION_SCOPE_CUSTODY_QUALITY_ONLY`; H1 checkpoint rev675 completed. H0 PASS accepts report execution/scope/custody only, not the technical design or security sign-off.
- **R3 status:** H0 #402 (SHA `8544ea5ecf1d4e813754c40778a0d72d2ddf3f38a4c01223955c6adf4854bb9e`) accepts all five H1 findings on #400. H1 exact-hash review_result `15cc1c9e-8b55-4c60-a24b-e3328651685b` on #403 returned MODIFY P0=0/P1=0/P2=1/P3=2; PRE=POST and ZERO_LOCK confirmed, TaskCtl `AMAI-20261209-a57eca1a` DONE after H0 report/scope/custody-only PASS, H1 checkpoint rev679 completed/consistent. H0 technical adjudication #404 (SHA `b68e1ffc19353203ad9d57b3cbca967aa9b72f2ca460dfc9548d285fac542f45`, 195 LF/21,729B/mode0600) accepts all three remaining findings: lineage-wide checked identity sequencer and CAS-loser lifecycle; full cursor-bound WorkBudget scope; mandatory fixed-width SourceRef baseline. #403 remains immutable MODIFY/NOT ADOPTED. New immutable successor #405 (`architecture-renewal/405_R3_LINEAGE_SEQUENCER_VECTOR_BUDGET_HOLDER_DRAIN_AND_FAIR_COMPACTION_ERRATUM_20261209.md`, SHA `1e967d6b36469257c28ce22bdb533af893cf0568382749da391ad9a484ad6caf`, 516 LF/49,191B/mode0600) integrates #404 and H2 message-only SRE advisory `44e5583a-d0f9-4264-af03-7da63afe5419`: single lineage-wide checked sequencer and atomic GraphGeneration/Head CAS; candidate/entry/catalog reservation lifecycle; 32-byte namespace-owned SourceRef; full cursor WorkBudgetScope + one-use grants; hierarchical WorkVector/AllocationVector pre-reservation; fair bounded per-source compaction; full ProcessIncarnation/holder manifest including GPU/DMA; independent receipts/drain fence; pinned-catalog allocation and recovery headroom. H1 child TaskCtl `AMAI-20261209-cabeab73` is IN_PROGRESS under H1 session `84edae31-62e7-497e-b626-59b43caf0786`; checkpoint rev683 confirms the sole #405 file was fully read (516/516 LF), exact PRE=POST across all pinned metadata, H1 READ ONLY lease released and path-specific ZERO_LOCK confirmed, with no modification. H1 is now doing the bounded static synthesis and checking the five cited official upstream sources. No review_result/findings yet; do not edit #405 during this review. R1/R2 remain frozen/MODIFY/NOT ADOPTED. No R3 source/tests/proof manifest. Unit tests NOT RUN; benchmark/VM/DB/runtime NOT RUN; Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED.
- **H2/H3:** H2 #41 BLOCKED. H2 blocker memo `f3d5b68f-beb7-4093-a40f-939eb8a7f227` confirms missing exact-incarnation Release/inspect API and independent authenticated ZERO_LOCK; typed contract proposal `42747ecb-6cd8-4980-8aec-b4c13ca2a7fe` is design-only and not an implementation. H2 status `c86f07f3-fa52-4eed-a74b-104f8ee5f0d4` confirms its AWC checkpoint `taskId` attempt was rejected and `externalTaskRef` retry stopped by platform safety before MCP handler; no checkpoint mutation, H2 rev600/blocked/stateConflict=false. H0 prohibits further checkpoint/release retries. H0 platform-integration analysis is recorded in `architecture-renewal/401_TASKCTL_AWC_CHECKPOINT_AND_EXACT_LEASE_CUSTODY_INTEGRATION_GAP_H0_20261209.md`, SHA `129384b77d4fff76eae31294e914b017432b35a45ab2fa08f89085e83a761859` (205 LF/17,376B/0600): TaskCtl/AWC checkpoint adapter, exact-incarnation lease custody API and independent ZERO_LOCK verifier are three distinct platform capabilities still missing. No wrapper or permission was modified. H3 #332 remains BLOCKED/e1/g1/17-of-43/strict NO RESUME; GLOBAL_OLD_WRITER_DRAIN UNKNOWN.

## Prior live review reconciliation — 2026-12-09 — H1 R2 report adjudicated; R3 correction set

- **Immutable H0 adjudication:** `architecture-renewal/398_H1_R2_REVIEW_H0_ADJUDICATION_AND_R3_CORRECTION_REQUIREMENTS_20261209.md`, SHA-256 `008dd254ab6c2aeb2222bb07136ff81d53d9249a3dc6816046cd0e7b6d0985c8` (159 LF / 16,593B / 0600). H0 independently verified all five H1 findings. Verdict for R2: `MODIFY / NOT ADOPTED`, H1 counts P0=0/P1=1/P2=2/P3=2.
- **Blocking R3 work:** preserve a distinct JournalLineageId across replay/publish/export; remove duplicate full EdgeKey payload ownership across CSR/index structures; add pre-reserved compaction scratch and pinned-retired-generation admission/backpressure; add direct cross-namespace negative tests; correct namespace-preservation and process-local handle durability wording. R2 files remain frozen; no fix has been applied to the reviewed hash.
- **H1 TaskCtl closeout:** linked review_result message `6be03921-5336-45be-905c-7b1715d34d8a` was delivered and received, with exact PRE=POST and H1 ZERO_LOCK. Because this was a TaskCtl-owned task rather than an AWC task-assignment, the mailbox metadata has `resultExecutionLinkStatus=unlinked` at the AWC layer; canonical TaskCtl remains authoritative. H1 finished its own card `AMAI-20261209-d36f92f3`; H0 recorded `architect-review pass` for report execution/scope/custody quality ONLY; TaskCtl is DONE and H1 checkpoint rev668 is completed. This does not accept the technical design or confer security sign-off.
- **New H1 design review:** TaskCtl `AMAI-20261209-413c012f` is IN_PROGRESS under H1's own account/session. Its sole input is immutable correction spec `architecture-renewal/398_H1_R2_REVIEW_H0_ADJUDICATION_AND_R3_CORRECTION_REQUIREMENTS_20261209.md`, SHA `008dd254ab6c2aeb2222bb07136ff81d53d9249a3dc6816046cd0e7b6d0985c8`, 16,593B/159LF/mode0600. H1 checkpoint rev670 confirms exact PRE; source content was not yet read at that checkpoint. The H1 READ lease is active; H0 does not inspect or edit #398 during review.
- **H2/H3 coordination:** H2 #41 remains BLOCKED; exact-incarnation Release/inspect route and independent authenticated ZERO_LOCK remain unavailable. H0 sent a blocker-memo-only request (message `a214ccfc-e775-444a-82e3-00438bcb71ba`, queued), no bypass or read. H3 #332 remains BLOCKED/e1/g1/17-of-43/strict NO RESUME and `GLOBAL_OLD_WRITER_DRAIN=UNKNOWN`; H0 sent a hold reminder (message `e5946dab-97e9-40af-9fdf-a4a3754455f8`, queued), no RESUME or protected access.
- **Evidence/gates:** compile/rustfmt only; R1's 21 tests and R2's 26 authored tests NOT RUN; benchmark/VM NOT RUN; proof-runner manifest/profile/trust root/three approvals absent. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED. R3 remains a correction plan, not an implementation authorization.

## Prior H0 reconciliation — 2026-12-09 — R2 in-memory candidate boundary and WMA dependency order

- **New immutable H0 synthesis:** `architecture-renewal/397_GRAPH_CORE_R2_IN_MEMORY_CANDIDATE_BOUNDARY_AND_MVP_PROMOTION_GATES_H0_20261209.md`, SHA-256 `5a0032d914ed9ce525bbde39a9130e51bb208576c4b8b9773be8380c2583440d` (185 LF / 21,983B / 0600). It compares the current R2 source pair against frozen DOD R2, typed-contract R8, report R3 and the integration decision register. No controlling baseline was edited; Crosswalk R2 D2 201–386 remains unread/blocked.
- **Architecture boundary:** R2 is an in-memory data-structure candidate, not an adopted production Graph Core projection. Three paths remain separate: isolated in-memory candidate evaluation; SQL-only turn-bounded WMA after 0C; retained projection-backed WMA only after 0D-B durable feed/cursor/snapshot/resource/recovery gates. No production retrieval or WMA path is claimed.
- **Current gates:** R2 remains candidate-only; H1 exact-hash security review TaskCtl `AMAI-20261209-d36f92f3` is IN_PROGRESS under H1, source PRE verified at checkpoint rev664, source reads/POST/report pending. H1 holds the four exact READ leases; H0 does not inspect them. H2 #41 BLOCKED; H3 #332 BLOCKED/17-of-43/strict NO RESUME. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED.

## Live reconciliation — 2026-12-09 19:41 MSK — R2 candidate compile and independent H1 review active

- **Immutable source fingerprints:** `src/lib.rs` SHA-256 `f9350b77ce7e64eca6d92a33550d22f24c48764a3e5a280d608b82ae45128945` (475B/12LF/0600); `src/graph_core_mvp_r2.rs` SHA-256 `38d6756de97a324de1141cd4bda3e419add8aded58c61dbebdddb3e33d4e009f` (141,619B/3,725LF/0600); `src/graph_core_mvp_r1.rs` remains unchanged at SHA-256 `5b0034f59181bb9714f72fbe56d3c441603cb42721016bdfdff50dfd3e61d453` (83,069B/2,263LF/0600). R0 `src/graph_core.rs` remains a separate historical source. R2 is an immutable successor candidate; no adoption or production retrieval/CLI integration is claimed.
- **R2 candidate delta since R1:** immutable Arc-linked sealed delta chunks with per-chunk source/key indexes and bounded mutable tail; namespace-carrying `VertexKey`/`EdgeKey`; physical-work counters and limits for CSR slots, delta index probes/tombstones, sort/merge comparisons, opened BFS rows, workspace and logical result payloads; a budgeted outgoing-row API with streaming base+delta merge; fail-closed replay checks for semantic Add/Remove/tombstone/key-reuse constraints. The prior R1 source file was not edited.
- **Static/format/build evidence:** `rustfmt --edition 2024 --check src/lib.rs src/graph_core_mvp_r2.rs` PASS. Canonical `PATH="$HOME/.cargo/bin:$PATH" ./scripts/agent_preflight.sh --json` completed successfully after the last source changes; latest build log `state/logs/amai_debug_build_1796833849.log` contains no Rust errors, and `target/debug/amai` was regenerated at 2026-12-09 19:30:53 +0300 (940,294,848 bytes). An intermediate E0106 lifetime error was corrected before the successful preflight. This is package/debug compilation evidence only.
- **Tests and proof:** R1's 21 tests remain NOT RUN; R2 budget/replay regression tests are source-authored but NOT RUN and were not type-checked through `cfg(test)`. The canonical proof-runner manifest remains empty; private profile/trust root and three distinct signed approvals remain absent. No direct `cargo test` or other test-runner bypass was used. Benchmark and VM qualification NOT RUN.
- **Independent review:** H1 TaskCtl child `AMAI-20261209-d36f92f3` is IN_PROGRESS under H1's own account/session. Exact allowlist is `src/lib.rs`, `src/graph_core_mvp_r2.rs`, `docs/GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md`, and `docs/IMPLEMENTATION_GATES.md` (status/gate reference only). H1 checkpoint rev665 now confirms full read of exactly four allowlisted paths with exact PRE=POST fingerprints. The remaining H1 steps are release of those four READ leases, path-specific ZERO_LOCK verification, one linked review_result and TaskCtl finish. The four leases remain active at the latest H0 check; source is frozen and no review verdict has been received yet.
- **Residual engineering gaps:** no global unique-allocation/pinned-generation admission or proven reclamation/backpressure; no bounded/streaming compaction peak-memory contract; no durable cross-process journal/restore; no PostgreSQL coherent cut/source-authority/tenant ACL/currentness admission; no WMA integration or production serving route. These remain OPEN/UNKNOWN, not inferred from compilation.
- **Gate ruling:** R1 remains `MODIFY` / NOT ADOPTED under H1's prior exact-hash report. R2 is candidate-only and not security/formal approved. Gate 3 NO-GO; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED. This source/build activity does not close Stage B or authorize product adoption, runtime, DB, service, deploy, benchmark or VM qualification.

## Live reconciliation — 2026-12-09 17:59 MSK — H1 R1 review adjudicated; successor required

- **Exact source remains unchanged:** `src/lib.rs` SHA-256 `de789af8e5f2ea9cf4bb4b73dd6369c835e65ee4b224aecd2e3d5b989ec1b421` (255B/7LF/0600) selects `src/graph_core_mvp_r1.rs` SHA-256 `5b0034f59181bb9714f72fbe56d3c441603cb42721016bdfdff50dfd3e61d453` (83,069B/2,263LF/0600). Historical R0 `src/graph_core.rs` SHA-256 `4cb74fa26624e8ad8b1259231187e717bf55b2868edeb633c372964466e8fe80` remains unchanged. H1 PRE=POST and H0 independent PRE=POST are exact across both files; H1 and H0 each released their own READ leases and both path-specific ZERO_LOCK checks were clean.
- **H1 exact-hash report:** TaskCtl child `AMAI-20261209-55959a11` is DONE after H0 `architect-review pass` for report execution/scope/custody quality ONLY. Sole linked `review_result` `25c27466-b13e-4636-8189-0439f7ac8561` verdict is `MODIFY P0=0/P1=0/P2=4/P3=3`; technical findings remain open, R1 is NOT ADOPTED, and this is not security sign-off or formal verification. H1's checkpoint rev660 still needs its own post-TaskCtl completion transition; H0 asked H1 to synchronize it under its own session. The result is `resultExecutionLinkStatus=unlinked` with no AWC executorGeneration/assignmentEpoch, so the formal AWC `agent_review_task_result` integration is not eligible; canonical TaskCtl closeout is authoritative. Normal `agent_ack_message` is not present in this runtime surface; no alternative ACK route is claimed.
- **Accepted H1 P2 findings:** (1) `DeltaOverlay`/`GraphGeneration` deep cloning in `with_delta`, `journal()`, and `GraphStore::publish` causes O(n²) cumulative delta-prefix copy cost and pinned-generation amplification; (2) `DeltaAdditionCursor` scans the global EdgeKey additions index for every source row while only emitted edges are charged, creating up to O(V·D) uncharged index probes; (3) public `ScalarGraph`/`SegmentedCsr`/`GraphGeneration::outgoing()` materialize rows, and `compact()`/`to_scalar_graph()` materialize full-graph intermediate copies while old pins may retain the prior generation; (4) public `VertexKey`/`EdgeKey` are raw u128 wrappers with no namespace in the handle, so same-valued keys/EdgeRecords can be passed across GraphNamespaceId boundaries without rejection.
- **Accepted H1 P3 findings:** (1) public `GraphStore::new` re-roots any supplied `GraphGeneration` under a new StoreId/HeadId, including an older retained snapshot; this is not same-store CAS failure but means it is not rollback/restore protection; (2) `max_overlay_bytes` is an estimated logical per-overlay cap that excludes BTree node/allocator/slack bytes, copied prefixes, snapshots, pins and global/compaction peak; only the records Vec has `try_reserve_exact`; (3) the high-degree budget test uses `ScalarGraph`, not actual CSR/GraphGeneration, and the 21 test cases are not run.
- **H0 independent work-budget refinement:** `max_edges_examined` currently charges only live `EdgeView`s delivered to the visitor. It does not charge `DeltaAdditionCursor` index probes, physical CSR records skipped by tombstones, or cursor lookahead loads before the callback checks the ceiling. Therefore it is not a hard physical-work bound. R2 needs explicit counters and limits for physical base records, delta index probes, tombstone checks, merge comparisons, output/result bytes and rows opened; budget check must happen before cursor advancement/read.
- **R2 engineering direction:** freeze R1 and implement a new immutable successor: candidate-private bounded tail + Arc-shared immutable sealed journal chunks (not Arc<Vec> + make_mut), chunk-local `EdgeKey -> journal ordinal` and `(source, EdgeKey)` row indexes, exact StoreId/GraphNamespaceId/BaseId/expected-parent-HeadId binding and one immutable Head CAS; preserve complete retired-key history and prefix anchor through compaction. Add retained-generation/unique-allocation and compaction-overlap admission; streaming CSR compaction; bounded public traversal/materialization APIs; scoped key handles that carry namespace. Use deterministic sibling-candidate/append-vs-compaction/pinned-reader and source-concentrated-delta workloads. H3 note `fc7ee33d-cb57-4feb-b986-a705494239f1` is design-only input; H2 delta-copy resource response remains pending.
- **Build/test boundary:** current R1 still compiles (canonical agent_preflight exit0; latest `state/logs/amai_debug_build_1796825859.log`, compile_error_count=0; rustfmt check PASS). 21 tests are authored but NOT RUN; proof-runner manifest is empty, profile directory and root trust root absent, and no three distinct signed approvals exist. No benchmark or VM run occurred. Do not run direct `cargo test`.
- **Gate ruling:** R1 has a completed independent review but remains `MODIFY` and is not adopted. No PG coherent cut, source-authority/tenant/ACL/currentness admission, WMA, durable restore/journal, global allocator admission/backpressure, production retrieval integration, Stage B acceptance or Gate 3 closure is claimed. Gate 3 NO-GO; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED.

## Live reconciliation — 2026-12-09 17:28 MSK — proof-runner environment and review custody

- **Canonical test-runner environment:** static inspection found both the private disposable profile directory `~/.config/amai/proof-runner/profiles` and the OS-owned trust root `/etc/amai/proof-runner/trusted-keys` are absent. The runner also needs a root-owned trust index with three distinct public-key roles, a private profile whose `manifest_sha256` pins the exact manifest, a bounded `network_profile=none` sandbox/cgroup profile, and three current signatures (H0 acceptance, security-gate PASS, owner APPROVED) tied to exact source-tree/scope/profile digests. None is created or substituted by H0. Therefore even after H1 review and a test manifest draft, test execution remains blocked until the security/platform owner provisions the trust root and profile and the three authorities issue real signed approvals.
- **H1 R1 review custody:** TaskCtl `AMAI-20261209-55959a11` is IN_PROGRESS/owner-session verified under H1. H1 holds READ ONLY leases for exactly `src/lib.rs` and `src/graph_core_mvp_r1.rs`; however checkpoint rev657 still says PRE fingerprint is the next action, and PRE/read/POST/review_result are not confirmed. H0 does not open or modify either leased file. R0 review TaskCtl #762 is DONE; R0's technical findings remain resolved only by the R1 candidate, pending independent R1 review.
- **R1 additional resource risk surfaced for H1:** `GraphGeneration::with_delta` currently clones `DeltaOverlay`; `DeltaOverlay` owns a `Vec<DeltaRecord>` and BTree indexes. Although the Add payload is no longer duplicated between journal and one generation's index, each successive candidate may still deep-copy the existing journal prefix. H0 sent H1 one additional exact-scope review lens on O(n²) cumulative candidate-copy cost and retained pinned-generation memory amplification. No source change is made during H1 READ leases.
- **Current ruling:** R1 remains the active compiled in-memory MVP candidate (see the 17:24 entry below); 21 unit tests remain authored but NOT RUN; benchmark and VM qualification NOT RUN. Gate 3 NO-GO, POC-1 PRE-EXECUTION HOLD and Stage C EXCLUDED remain unchanged.

## Live reconciliation — 2026-12-09 17:24 MSK — Graph Core MVP R1 compiles

- **Active product source:** `src/lib.rs` SHA-256 `de789af8e5f2ea9cf4bb4b73dd6369c835e65ee4b224aecd2e3d5b989ec1b421` (255B/mode0600) now selects `#[path = "graph_core_mvp_r1.rs"] pub mod graph_core`. New active module `src/graph_core_mvp_r1.rs` SHA-256 `5b0034f59181bb9714f72fbe56d3c441603cb42721016bdfdff50dfd3e61d453` (83,069B/2,263LF/mode0600). Original reviewed R0 remains untouched at `src/graph_core.rs` SHA-256 `4cb74fa26624e8ad8b1259231187e717bf55b2868edeb633c372964466e8fe80` (49,543B); it is retained as historical immutable baseline, not the active module.
- **R1 changes:** E0382 fixed without cloning EdgeRecord; BFS uses streaming CSR row cursors/visitors with independent vertex, edge-inspection and frontier-entry budgets plus work counters; typed opaque `StoreId`, `HeadId`, `GraphNamespaceId`, `BaseId` separate publication authority, head lineage, stable-key namespace and exact CSR base; candidate publication checks StoreId and exact predecessor; `GraphStore::new` creates a fresh root/head even from a clone; scalar import starts a new key namespace while compaction carries retired EdgeKey history; replay accepts only a process-local opaque full-prefix `DeltaJournal` bound to exact namespace/base; delta Add payload is owned by one journal record vector and overlay index stores only `EdgeKey -> journal ordinal`; operation and estimated-byte budgets fail closed; Debug redacts stable identifiers and provenance digests.
- **R1 tests authored:** 21 `#[test]` cases/scenarios cover SoA/CSR parallel edges, scalar-vs-CSR traversal, delta and tombstone semantics, replay/compaction, retired-key preservation, store-clone isolation, stale candidate publication, wrong namespace/base/gapped replay, reader pins, concurrent writers, byte/operation budget rejection, redacted diagnostics and high-degree streaming BFS/frontier budgets. These are source-present only; test module has not been compiled or executed through the canonical proof runner.
- **Build/static evidence:** `~/.cargo/bin/rustfmt --edition 2024 --check src/lib.rs src/graph_core_mvp_r1.rs` PASS. Canonical `PATH="$HOME/.cargo/bin:$PATH" ./scripts/agent_preflight.sh --json` exit 0. Its latest debug build log is `state/logs/amai_debug_build_1796825859.log`, with zero Rust compile errors; existing unused-code warnings remain. This is a package/debug build of the active library source, not a test run, benchmark, VM run or runtime-serving acceptance.
- **Test-runner hold:** `config/proof_runner_manifest.toml` still has an empty `[entrypoints]`. `scripts/canonical_proof_runner.py` requires an exact source-tree/scope/profile binding and three fresh root-trust-verified approvals (chief architect acceptance, independent security-gate receipt, owner authorization). The private profile directory and OS trust root are also absent (see 17:28 entry). No approvals are fabricated and no direct `cargo test` bypass is permitted. Tests remain NOT RUN.
- **Independent R1 review:** H1 exact-hash TaskCtl child `AMAI-20261209-55959a11` is IN_PROGRESS under H1's verified owner/session. H1 has acquired its two exact READ ONLY leases; checkpoint PRE/read/POST/review_result remain pending at this snapshot. Exact allowlist is only `src/lib.rs` + `src/graph_core_mvp_r1.rs` and hashes above. H0 released its R1 write leases before requesting the review.
- **Cross-role inputs:** H1 R0 review `MODIFY P1=1/P2=5` was independently adjudicated by H0; all five P2 and the P1 compile defect were accepted as change requests. H2 resource/consistency notes were accepted as design-only; H3 formal schedules and namespace/head identity analysis were accepted as design-only. petgraph iterator/visitor APIs were researched as a comparator pattern only; no third-party dependency is added. H2 #41 remains BLOCKED/e3/g1; H3 #332 remains BLOCKED/e1/g1/17-of-43/strict NO RESUME.
- **Current ruling:** Graph Core MVP R1 source has been written and the active Rust library target now **compiles**. Unit tests are authored but NOT RUN; no benchmark or controlled VM run occurred; no PostgreSQL source-cut, ACL/currentness admission, WMA, whole-Amai resource governor, durable journal/restore, production serving integration or Stage B acceptance is claimed. Gate 3 remains NO-GO, POC-1 PRE-EXECUTION HOLD, Stage C EXCLUDED. R0 remains immutable; R1 is not adopted until H1 review and the required test/qualification chain.

## Live reconciliation — 2026-12-09 16:42 MSK — first canonical compile preflight

- **Compile gate:** обязательный `PATH="$HOME/.cargo/bin:$PATH" ./scripts/agent_preflight.sh --json` прошёл через `amai_exec bootstrap` до штатной попытки обновить debug binary, но сборка **FAILED**: Rust E0382 в `src/graph_core.rs:430`; `EdgeRecord edge` перемещается в closure `.map(|source_ordinal| (source_ordinal, edge))` на L429, затем `edge.source` используется для `GraphError::UnknownVertex` на L430. Предлагаемое минимальное исправление после закрытия H1 custody: сохранить `let source = edge.source` до перемещения и использовать `source` в `UnknownVertex(source)`; не клонировать весь EdgeRecord. Это пока diagnosis по compiler output, исходники не изменены.
- **Execution boundary:** `agent_preflight.sh` вызывает штатный `amai_exec bootstrap`, который автоматически запускает `cargo build --quiet`, когда debug/release binary устарел. Это штатный compile preflight, а не unit/integration test или proof-runner bypass. `cargo test` не запускался. `config/proof_runner_manifest.toml` остаётся без enabled entrypoints; canonical runner требует точные source/scope/profile hashes и три свежие root-trust-verified approvals (H0 acceptance, security-gate receipt, owner authorization). Не создавать их фиктивно и не обходить `scripts/test_isolated.sh` / `canonical_proof_runner.py`.
- **Source immutability and review:** `src/lib.rs` remains SHA-256 `380c2aa3302d5119186d75afd71223e09830bde367f09588f06e952eaa1f861d`; `src/graph_core.rs` remains SHA-256 `4cb74fa26624e8ad8b1259231187e717bf55b2868edeb633c372964466e8fe80`. H1 TaskCtl `AMAI-20261209-762f4783` is IN_PROGRESS under H1's own verified account/session, but no exact READ ONLY leases or PRE/read/POST/review_result have been confirmed. H0 sent the source-only review scope correction and compile diagnostic; it remains a mailbox-driven handoff, not evidence that H1 read the files. H0 has not opened or changed either allowlisted source file after H1 assignment.
- **Independent design inputs:** H2 note `fd951e97` accepted design-only: single-owner delta journal payload, `EdgeKey -> journal ordinal/state` overlay index, byte+operation budgets, pre-reservation, retired-generation/compaction-peak accounting, typed backpressure and counters. H3 notes `c340e508` and `a7daa481` accepted design-only: one immutable Head pointer publication for whole batches; strict contiguous journal prefix; key-history preservation; exact generation-scoped ordinal maps; `GraphId/StoreId` + incarnation/`HeadId` + journal digest/restore floor only when durable/multi-process modes are introduced. Neither note is formal proof or source review. H2 #41 remains BLOCKED/e3/g1; H3 #332 remains BLOCKED/e1/g1/17-of-43/strict NO RESUME.
- **Current ruling:** Graph Core source MVP is now **written but does not compile**; the 12 unit tests are authored but not executed; no benchmark or VM run occurred. Gate 3 remains NO-GO, POC-1 PRE-EXECUTION HOLD and Stage C EXCLUDED. This is progress in implementation, not a passed Stage B or Gate 3 milestone.

## Live reconciliation — 2026-12-09 15:26 MSK — initial Graph Core MVP source slice

- **Owner direction:** H0 начал первый минимальный product-owned in-memory Graph Core MVP slice по прямому указанию владельца от 2026-12-09. Это означает, что фраза ниже `Stage B implementation NOT STARTED` более не описывает факт наличия исходного кода; она не означает приёмку Stage B или Gate 3.
- **Новые исходники:** `src/lib.rs` SHA-256 `380c2aa3302d5119186d75afd71223e09830bde367f09588f06e952eaa1f861d` (375 bytes, mode 0600); `src/graph_core.rs` SHA-256 `4cb74fa26624e8ad8b1259231187e717bf55b2868edeb633c372964466e8fe80` (49,543 bytes, mode 0600). Только эти два новых untracked файла; существующие пользовательские/агентские изменения не сбрасывались и не переписывались.
- **Реализованный in-memory контур:** независимый deterministic scalar reference graph; typed stable `VertexKey` / `EdgeKey`; hot/cold SoA columns; immutable segmented forward CSR; bounded contiguous delta journal с additions и tombstones; compaction в новую CSR base с переносом истории использованных EdgeKey; immutable generations, exact in-process reader pins и head publication CAS с проверкой lineage. Это data-structure MVP, не serving path и не canonical truth.
- **Тесты написаны, но НЕ ЗАПУЩЕНЫ:** в `src/graph_core.rs` добавлено 12 unit tests для parallel-edge identity, scalar-vs-CSR traversal, delta/tombstone semantics, sequence/capacity rejection, key non-reuse across compaction, journal replay, pinned-reader immutability, concurrent writer CAS, unrelated-candidate rejection, bounds и deterministic 64-graph sweep. `rustfmt --edition 2024 --check` PASS; `cargo metadata --offline --no-deps` обнаружил новый library target. `cargo build`/`cargo test` не запускались: canonical proof-runner manifest `config/proof_runner_manifest.toml` намеренно пуст, разрешённых entrypoints/approval bundle нет. Обходить runner прямым `cargo test` запрещено.
- **Жёсткие границы текущего slice:** нет PostgreSQL G2 coherent source cut, source-authority/tenant/ACL/currentness admission, vertex mutation, reverse CSR, persistent journal/checkpoint, межпроцессного writer fence, durable publication receipt, WMA, whole-Amai resource admission, production CLI/retrieval integration или доказанной reclamation/backpressure. Generation pin здесь — только process-local `Arc`; это не OS/replica/backup drain proof. Performance benchmarks и измерения не выполнены; никакие числовые Graph/WMA SLO не утверждаются.
- **Независимый review:** H1 TaskCtl `AMAI-20261209-762f4783` READY/unowned, exact-hash two-file security/privacy review запрошен; H1 ещё не claimed, PRE/read/POST/review_result отсутствуют. Исходники заморожены на hashes выше; H0 освободил свои exact file leases. H2 #41 остаётся BLOCKED/e3/g1; H3 #332 остаётся BLOCKED/e1/g1/17-of-43/strict NO RESUME. H2 resource и H3 formal mailbox-вопросы — только design-only input, не formal review и не снятие блокировок.
- **VM boundary:** staged Ubuntu 26.10 base image matches its signed SHA256SUMS entry and detached GPG signature verifies with Canonical UEC Image Automatic Signing Key fingerprint `D2EB44626FDDC30B513D5BB71A5D6C4C7DB87C81`. Это подтверждает base image entry, но не полный target bundle: seed ISO, OVMF vars, qcow2 overlay и qualification script не покрыты тем же manifest. Overlay имеет 20 GiB virtual size; host hard aggregate storage quota и independent reaper/drain proof не установлены. Guest script проверяет guest cgroup, но не host QEMU containment. VM не запускалась.
- **Gate ruling:** Gate 3 остаётся NO-GO; POC-1 остаётся PRE-EXECUTION HOLD; Stage C EXCLUDED; G0/OD-R4 owner evidence OPEN/OWNER_UNKNOWN. Текущее корректное состояние — **MVP source slice started / not compiled / not tested / not VM-run / not benchmarked / not integrated / not accepted**. Ни Gate 3, ни Stage B acceptance, ни production/security sign-off credit не заявляется.

## Live reconciliation — 2026-12-09 09:52 MSK

- **H0 continuity:** canonical parent `AMAI-20261111-8091f46a` remains IN_PROGRESS under permanent H0 role/account; current TaskCtl owner/session/current-connection validation is consistent. H0 receive-first mailbox/SOS immediately before this update returned `received=false`; no new inbound SOS/ordinary message was received. Historical separate SOS aggregate remains OPEN/UNKNOWN and must not be resolved by inference.
- **#392 review closed:** immutable candidate SHA-256 `312f6383077893bc98a52b22399a6c9b033cd3f2209fdfb8d587db0cf6829b64`, 92,669B/738LF/mode0600/dev66306/inode113139937/nlink1. H1 result MODIFY P0=0/P1=0/P2=4/P3=3; TaskCtl `AMAI-20261209-2c160cb3` DONE. H0 accepted report scope/quality only; no security sign-off or adoption.
- **#393 review closed:** immutable candidate SHA-256 `e07e512d4f0380a7151dbd9197f78efdd34905e14f6bab6cc2ffbef4589f5e63`, 56,021B/579LF/mode0600/dev66306/inode113139938/nlink1/mtime unchanged. H1 result `760088a2-60f3-415a-a42f-79e0ca5e46b8` MODIFY P0=0/P1=0/P2=4/P3=3; detailed review `61773e6a-f3de-4084-8d74-8be85a1e9a3d`; exact PRE=POST and H1 lease released. TaskCtl `AMAI-20261209-05857208` DONE; H1 checkpoint rev632 completed. H0 `architect-review pass` is only execution/report-quality acceptance; #393 remains immutable/not technically adopted. H1 did not read #392 or inherited #381 runtime/privacy/source implementation in its #393 sole-file review; #381 implementation remains NOT_VERIFIABLE from that review.
- **#394 candidate frozen for H1 review:** `architecture-renewal/394_GRAPH_CORE_G0_VERIFICATION_DIGESTS_ATTEMPT_CAS_FRESHNESS_AND_DISPATCH_CLOSURE_ERRATUM_H0_20261209.md`, SHA-256 `1c8f46db15463591412dd56d56e287e46f15dafef98c73ba25596685e5b90730`, 41,252B/500LF/mode0600/dev66306/inode113139940/nlink1/mtime `2026-12-09 09:49:09.268935464 +0300`. It corrects all seven H1 #393 findings: exact stream/head-set JCS+SHA preimages and sorting/empty semantics; at-most-one successful admission per attempt CAS; shared FreshnessEvaluation-v1; signed dispatch-ledger close and producer fence; typed appraisal enum; mandatory input/normalized digests; pre-registered timing-statistical acceptance profile. It is DESIGN ONLY / PROPOSED / NOT_ADOPTED / NOT_IMPLEMENTED / NOT_TESTED.
- **H1 #394 review active:** TaskCtl `AMAI-20261209-ffbc3b19` is IN_PROGRESS under H1's own verified permanent account/session; provider owner/session/current-connection validation is `consistent`. H1 correctly stopped before read while an H0 write lease was active, then self-unblocked after H0 released it. H1 now owns the exact exclusive READ ONLY lease. Checkpoint rev637 confirms full PRE=TaskCtl marker: SHA `1c8f46db15463591412dd56d56e287e46f15dafef98c73ba25596685e5b90730`, 41,252B/500LF/mode0600/dev66306/inode113139940/nlink1/mtime `2026-12-09 09:49:09.268935464 +0300`. H1's next action is sole-file read and POST under the same lease; content read/POST/review result are not yet confirmed. H0 sent status message `11cbdcd9-a533-4c5e-bd26-f80d4cba44ba` to proceed; it is currently queued. Keep #394 frozen while H1 owns the lease.
- **H2 anti-rollback cross-review:** message `f71ed62a-e9c4-4e89-a3ca-fa7c4404a1d9` was incorporated design-only in #393: linearizable Admission Registry CAS, independent quorum-witnessed rollback/fork checkpoint and optional device TPM sub-anchor. H2 #41 remains BLOCKED; no protected H2 file/lease changed.
- **H3 / #332:** remains BLOCKED/e1/g1/17-of-43, `GLOBAL_OLD_WRITER_DRAIN=UNKNOWN`, strict NO RESUME. Required owner evidence remains a scope/epoch-complete old-writer generation census; per-generation terminal ACK including recovery workers; sink-side read-back proof of monotonically enforced fencing; and a provenance-bound project/task/scope/epoch/time evidence snapshot. Do not infer no writers or counts.
- **Gate and scope boundaries:** G0/OD-R4 owner evidence OPEN/OWNER_UNKNOWN; Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN. No product implementation/DB/SQL/test/build/benchmark/VM/host/service/runtime/deploy action; no G0/Gate/Stage B credit.

## Earlier live reconciliation — 2026-12-09 09:36 MSK

- **H0 continuity:** parent `AMAI-20261111-8091f46a` remains IN_PROGRESS under the permanent H0 role/account; TaskCtl owner/session/current-connection validation is consistent. H0 receive-first inbox/SOS immediately before this update returned `received=false`; no new inbound SOS/ordinary mail was delivered. Historic separate SOS aggregate remains OPEN/UNKNOWN and must not be resolved by inference.
- **#392 review closed:** immutable candidate SHA-256 `312f6383077893bc98a52b22399a6c9b033cd3f2209fdfb8d587db0cf6829b64`, 92,669B/738LF/mode0600/dev66306/inode113139937/nlink1. H1 canonical review result MODIFY P0=0/P1=0/P2=4/P3=3; H1 TaskCtl `AMAI-20261209-2c160cb3` DONE and checkpoint rev625 completed; H0 architect-review PASS applies only to review execution/report quality. #392 remains immutable and is not adopted.
- **#393 H1 custody:** canonical sole target `architecture-renewal/393_GRAPH_CORE_G0_CHALLENGE_FRESHNESS_VERIFICATION_HEAD_ENVELOPE_SCHEMAS_AND_PRIVACY_ERRATUM_H0_20261209.md`, SHA-256 `e07e512d4f0380a7151dbd9197f78efdd34905e14f6bab6cc2ffbef4589f5e63`, 56,021B/579LF/mode0600/dev66306/inode113139938/nlink1/mtime `2026-12-09 09:20:40.671727345 +0300`. H1 TaskCtl `AMAI-20261209-05857208` IN_PROGRESS under H1's own verified account/session; provider current-connection consistency confirmed. H1 checkpoint rev629 records exact PRE/read/POST custody complete for the sole target. H1 is preparing one canonical review_result; its exact exclusive READ ONLY lease remains active until H1 finishes the task and releases it.
- **H2 anti-rollback cross-review:** received message `f71ed62a-e9c4-4e89-a3ca-fa7c4404a1d9`; H2 did not inspect #392 or alter #41/leases. Its design-only result separates linearizable Admission Registry CAS/one-use consume, independent quorum-witnessed checkpoint for rollback/fork freshness and decision inclusion, and optional per-device TPM sub-anchor. H0 incorporated the role split into #393; no service, owner, backend or dependency is selected. H2 #41 remains BLOCKED.
- **Duplicate candidate quarantine:** the H0 parallel scratch was moved to `notes/H0_PARALLEL_DRAFT_393_NOT_CANONICAL_20261209.md` and marked NOT CANONICAL; it is not part of H1's TaskCtl allowlist and must not be mixed into #393 findings.
- **H3 / #332:** remains BLOCKED/e1/g1/17-of-43, `GLOBAL_OLD_WRITER_DRAIN=UNKNOWN`, strict NO RESUME. Required evidence is an owner-authoritative complete old-writer generation census; terminal ACKs for every generation including recovery workers; sink-side read-back proof of monotonically enforced old-generation fencing; and one provenance-bound project/task/scope/epoch/time snapshot. No supported owner-bound Gate Attestation endpoint is confirmed. No writer absence/count may be inferred.
- **Product/gate status:** #393 DESIGN ONLY / PROPOSED / NOT_ADOPTED / NOT_IMPLEMENTED / NOT_TESTED. Inherited #381 runtime/privacy/source implementation remains NOT_VERIFIABLE from these sole-file reviews. G0/OD-R4 owner evidence OPEN/OWNER_UNKNOWN; Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN. No product implementation/DB/SQL/test/build/benchmark/VM/host/service/runtime/deploy change.


## Live reconciliation — 2026-12-09 09:29 MSK

- **H0 continuity:** canonical parent `AMAI-20261111-8091f46a` remains IN_PROGRESS under H0 permanent role/account; current TaskCtl session `aa019139-2b9e-45f6-ad6c-e733debf2263` is owner/session/current-connection verified. H0 receive-first mailbox delivered H3 status-only update `95bde3b5-ba60-439c-b9f7-d2d253659421`; no SOS event was delivered. Historic separate SOS aggregate remains OPEN/UNKNOWN and must not be resolved by inference.
- **#392 review closed:** immutable candidate revision0.3 SHA-256 `312f6383077893bc98a52b22399a6c9b033cd3f2209fdfb8d587db0cf6829b64`, 92,669B/738LF/mode0600/dev66306/inode113139937/nlink1/mtime `2026-12-09 08:37:49.864555436 +0300`. H1 sole-file result `734bb219-5ca2-41d4-9b04-c16d486b61c1`: MODIFY P0=0/P1=0/P2=4/P3=3, exact PRE=POST. H0 independently repeated PRE/read/POST. TaskCtl `AMAI-20261209-2c160cb3` DONE; H0 accepted report scope/quality only, not technical design or security sign-off. #392 remains immutable.
- **#393 canonical review IN_PROGRESS:** H1 existing TaskCtl `AMAI-20261209-05857208` under its own verified current account/session; canonical sole-file target is `architecture-renewal/393_GRAPH_CORE_G0_CHALLENGE_FRESHNESS_VERIFICATION_HEAD_ENVELOPE_SCHEMAS_AND_PRIVACY_ERRATUM_H0_20261209.md`, SHA `e07e512d4f0380a7151dbd9197f78efdd34905e14f6bab6cc2ffbef4589f5e63`, 56,021B/579LF/mode0600/dev66306/inode113139938/nlink1/mtime+ctime `2026-12-09 09:20:40.671727345 +0300`. H1 holds the exclusive READ ONLY lease. H1 PRE/read/POST/review result is pending. A separate H0 parallel draft with a different filename exists but is NOT the canonical review scope and is not to be mixed into H1 findings.
- **#393 technical scope:** design-only response to all seven H1 #392 findings: strict interval time freshness; anti-rollback anchored VerificationRecord heads; fully specified candidate COSE context/wire mapping (DSSE comparison only); per-type receipt schemas/predicates/parents; OperationIntent normalization; privacy no-existence-oracle and side-channel contract; field-level numeric/time constraints. No source owner, clock, key registry, trust-anchor backend, algorithm, dependency, product schema/API/DB/runtime selected. No product implementation or G0/Gate/Stage B credit.
- **H3 / #332:** remains BLOCKED/e1/g1/17-of-43, `GLOBAL_OLD_WRITER_DRAIN=UNKNOWN`, strict NO RESUME. H3 status-only update confirms missing proof of (1) scope/epoch-complete owner-authoritative old-writer generation census; (2) terminal ACK for every old generation including recovery workers; (3) sink-side read-back proof that each irreversible sink monotonically enforces old-generation fence independent of lease expiry/restart/redelivery; (4) provenance-bound snapshot binding project/task/scope/fence epoch/time. No supported owner-bound Gate Attestation endpoint is confirmed. Do not infer absence of writers or any count. H3 did not read protected content or change #332.
- **H2:** public-source research on rollback-resistant anchor alternatives and crash ordering pending. H2 #41 remains BLOCKED; no #322, H2 protected files/leases, ReleaseExact or ZERO_LOCK action.
- **Product/gate status:** #393 DESIGN ONLY / PROPOSED / NOT_ADOPTED / NOT_IMPLEMENTED / NOT_TESTED. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; G0/OD-R4 owner evidence OPEN/OWNER_UNKNOWN; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ; ODD-01…08 OPEN/NOT_AUTHORIZED/NOT_RUN. No product source/schema/SQL/DB/test/build/benchmark/VM/host/service/runtime/deploy change.

## Earlier live reconciliation — 2026-12-09 09:03 MSK

- **H0 continuity:** canonical parent `AMAI-20261111-8091f46a` remains IN_PROGRESS under H0 permanent role/account; current TaskCtl session `aa019139-2b9e-45f6-ad6c-e733debf2263` is owner/session/current-connection verified. H0 inbox receive-first returned `received=false`; no new SOS or ordinary mail was delivered. Historic separate SOS aggregate remains OPEN/UNKNOWN and must not be resolved by inference.
- **#392 / exact PRE correction:** candidate revision 0.3 current file fingerprint is SHA-256 `312f6383077893bc98a52b22399a6c9b033cd3f2209fdfb8d587db0cf6829b64`, 92,669 bytes / 738 LF / mode0600 / dev66306 / inode113139937 / nlink1 / mtime `2026-12-09 08:37:49.864555436 +0300`. Stale initial review-card PRE was `c39914d4…`/88,488B/727LF because H0 edited the artifact after creating the card. H1 caught the mismatch before reading; that fail-closed action is correct. H0 added the H0-only TaskCtl `refresh-pre-read-scope` guarded transition, refreshed the exact PRE marker on the same H1 TaskCtl ID without direct SQL, and added isolated lifecycle regression coverage. H1 explicitly unblocked its own task and acquired its own exclusive READ ONLY lease. H1 checkpoint rev623 still lists fresh PRE as next action; no content read, POST or review result is claimed until H1 reports exact custody.
- **Coordination safety:** `tools/taskctl.sh` now has a narrow `refresh-pre-read-scope` path restricted to current H0 parent/session, exact #392 path/H0 lease, H1 current account/session, blocked pre-read mismatch, exact old marker and file identity; it preserves H1 owner/status and requires explicit H1 unblock. `COORDINATION.md` documents the process. `bash -n` passed for both changed shell files; `./tools/proof_coordination_lifecycle.sh` passed after final edits. The workbench root is not a Git repository; no Git diff/commit claim. These are coordination/tooling changes, not product implementation.
- **H3 / #332:** status-only message `ace2ec90-bd7e-42d1-a9ae-cc6335f40b2a` confirms BLOCKED/e1/g1/17-of-43, `GLOBAL_OLD_WRITER_DRAIN=UNKNOWN`, strict NO RESUME. H3 opened no protected material. Exact writer inventory/count remains unknown; do not infer that no old writers exist. Unblock needs owner-signed complete writer-generation inventory, per-generation terminal/fence evidence with irreversible-sink enforcement, immutable custody/quarantine manifest and a supported project-scoped Gate Attestation path bound to `amai`/#332/e1/g1. Current H3 checkpoint is not linked to TaskCtl; its AWC state and external TaskCtl state must not be conflated. No protected files, #331/#328 quarantine, H3 leases or task state were touched.
- **H2 / trust-anchor cross-review:** H0 requested a public-source-only comparison of owner-controlled linearizable registry, hardware monotonic anchor and transparency log+freshness witness, plus crash/replay ordering and TUF/DSSE/COSE boundaries. H2 #41 remains BLOCKED; no #322, H2 leases, ReleaseExact or ZERO_LOCK action. Response pending.
- **Product/gate status:** #392 remains design-only / proposed / NOT_ADOPTED / NOT_IMPLEMENTED / NOT_TESTED. No product schema/API/DB/SQL/source/test/build/benchmark/VM/host/service/runtime/deploy change. G0/OD-R4 owner evidence remains OPEN/OWNER_UNKNOWN; Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ; ODD-01…08 OPEN/NOT_AUTHORIZED/NOT_RUN.

## Earlier live reconciliation — 2026-12-09 08:55 MSK

- **Archive recovery and live continuity:** exact Capture identity remains Amai/H0; the specified archive was read in messageIndex order (28 messages) with completed-message SHA-256/UTF-8 length verification. H0 receive-first inbox/SOS returned `received=false`; no new SOS or ordinary mail was delivered. Historic separate SOS aggregate remains OPEN/UNKNOWN and is not ACKed/resolved by inference.
- **H0 authority:** parent `AMAI-20261111-8091f46a` is IN_PROGRESS under the same permanent H0 role/account; current TaskCtl owner/session/current-connection validation is `consistent`. H0 AWC checkpoint revision 25 records the current parent and #392 PRE-mismatch reconciliation.
- **#392 candidate:** current on-disk revision 0.3 at `architecture-renewal/392_GRAPH_CORE_G0_SIGNED_RECEIPT_CHALLENGE_INVENTORY_AND_HASH_CHAIN_ERRATUM_H0_20261209.md`; SHA-256 `312f6383077893bc98a52b22399a6c9b033cd3f2209fdfb8d587db0cf6829b64`; 738 LF / 92,669 bytes / mode0600 / nlink1 / dev66306 / inode113139937 / mtime `2026-12-09 08:37:49.864555436 +0300`. This replaces the stale initial hash pinned in the first H1 card. The H1 PRE mismatch was caught before reading; H0 independently verified only the file fingerprint. The content delta has not yet been reviewed or adjudicated.
- **H1 / #392:** TaskCtl `AMAI-20261209-2c160cb3` is IN_PROGRESS under H1's own permanent role/account/session; provider owner/session/current-connection verification is `consistent`. The guarded TaskCtl `refresh-pre-read-scope` updated the exact candidate fingerprint; H1 unblocked its own task. An exclusive H1 READ ONLY lease on the exact #392 path is active. H1 checkpoint rev623 still lists fresh PRE as next, so H0 does not infer a content read or POST until H1 records them.
- **H2 / H3:** H2 #41 remains BLOCKED without ReleaseExact/InspectExact and independent authenticated physical ZERO_LOCK. H3 #332 remains strict NO RESUME. H0 did not touch protected H2/H3 files or leases. Crosswalk R2 D2 201–386 remains PARTIAL/BLOCKED/NOT READ.
- **Design and gates:** #392 is a design-only candidate, NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED. Receipt/signature profile, owners, authority roots, source/sink rosters, signer/currentness providers and runtime dependencies remain unselected or OWNER_UNKNOWN. No source/schema/SQL/DB/test/build/benchmark/VM/host/service/runtime/deploy action. G0/OD-R4 remain OPEN/OWNER_UNKNOWN; Gate3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded.

## Earlier live reconciliation — 2026-12-09 08:44 MSK

## Earlier live reconciliation — 2026-12-09 08:05 MSK

- **Authority and task source:** canonical TaskCtl remains the execution/ownership source of truth; project roster and AWC checkpoints are separate projections. H0 permanent role remains Орин. Parent AMAI-20261111-8091f46a is IN_PROGRESS under H0 session 133ccd97-6a24-48cb-b309-fef4f15514ea. The owner-slot was released only long enough to create child work and was reclaimed by the same H0 role/session.
- **H1 / completed review #308:** TaskCtl AMAI-20261209-308efd03 DONE. H1 checkpoint rev569 completed/consistent; exact inputs #359/#367/#368/#369 self-released. Result a1c2dad7-8ea1-4236-9786-3af0729f25a4: MODIFY P0=0/P1=0/P2=2/P3=2. H0 issued immutable #374 / AR-0164; report accepted for scope/quality only.
- **H1 / completed post-audit #298:** TaskCtl AMAI-20261209-2982c9a4 DONE. H1 result bf283658-e303-41ab-b8a6-edfc9c9ed1b2: ACCEPT P0=0/P1=0/P2=0/P3=0. H1 checkpoint rev573 completed/consistent, exact #374 lease released. No security sign-off implied.
- **H1 / completed post-audit #969:** TaskCtl AMAI-20261209-9689ed3b DONE after H0 architect-review. H1 result e7255f4c-10e8-477b-8fd6-4e7c42d8aa70: MODIFY P0=0/P1=0/P2=0/P3=1. Exact #375 PRE/POST matched SHA 84967efe91dd98785d894b80dd60235d04439bf98ca81b2c47e5c67d97439007; H1 checkpoint rev578 completed/consistent; lease released. H0 issued #377 for omitted random selection in #375 §2 item2.
- **H1 / completed review #2fb7:** TaskCtl AMAI-20261209-2fb7f096 DONE. H1 result 040bd3f4-6c4f-4f2d-9178-8ea8862a8cbd: MODIFY P0=0/P1=0/P2=0/P3=1; exact #376 PRE/POST matched SHA 810b0a3efa0d82794f41b3f4c8df1e03077c8177c479282aaf86fceedac1d3d6. H1 checkpoint rev584 completed/consistent. P3 identified overloaded execution_status. H0 issued #378; no security sign-off or source-lineage validation claimed.
- **H1 / completed post-audit #f7:** TaskCtl AMAI-20261209-f7be0e94 DONE. H1 result ca4d6e65-0e4e-4cad-979d-85637c98d40d: MODIFY P0=0/P1=0/P2=1/P3=1. Exact #378 PRE/POST matched SHA cb011b2e76de576ff216f5464102a9eea0534ddca8c77705b4190b505b9a4003; H1 checkpoint rev591 completed/consistent; exact lease released. P2: #378 matrix forbade ABORTED/INTERRUPTED/INFRASTRUCTURE_FAILED after mid-run authorization withdrawal. P3: target FAIL conflated target-invariant falsification with negative-control non-rejection. H0 accepted report scope/quality and issued #380; no Gate/security sign-off.
- **#375/#377 / Roughtime:** immutable #375 refines #367's freshness candidate with two complete sequences in same selected order, nonce chain and all-pairs causal interval check. RFC10049 §8.2 calls repeat “necessary” (not uppercase MUST); pairwise interval check is MUST; §5.1.2 nonce indistinguishability is SHOULD; RFC10049 is Experimental. Immutable #377 / AR-0166 SHA 10e41cd565bbd39345b7131e73fa281acb34984f65df182f9e5738ecbdd6d7af requires random selection of at least three servers from the exact pinned list before pass one and exact reuse of the same selected order in pass two. #375/#377 remain PLANNED/NOT RUN; no Amai time service/dependency/owner selected.
- **#376/#378/#380/#381 / G0 control-family and outcome schema:** immutable #376 / AR-0167 SHA 810b0a3efa0d82794f41b3f4c8df1e03077c8177c479282aaf86fceedac1d3d6 records #359 §5.1 normalization rules; #335 base remains 96 unique controls at that revision, with #338 GC-CP=6, #341 WMA=34, #342 EDGE=34 kept as separate local counts. Immutable #378 / AR-0168 SHA cb011b2e76de576ff216f5464102a9eea0534ddca8c77705b4190b505b9a4003 splits planning_status, authorization_status, execution_state and execution_outcome. H1 #f7 P2/P3 led to immutable #380 / AR-0170 SHA c6f1eacb740d291db55417af3ac2199e48fd0ef07b5fc8a82f9e5d1cbd2bec93 (199L/16,259B/mode0600/nlink1): future rows separate immutable authorization admission from live authorization_currentness; a mid-run withdrawal may be recorded as audited ABORTED/INTERRUPTED/INFRASTRUCTURE_FAILED + NOT_EVALUATED while forbidding future old-epoch effects. A revoke after all required effect/terminal boundaries committed does not retroactively revoke a completed attempt if ordered receipts prove that order. Target execution_outcome is separated from harness_validation and negative_control_status; invalid harness/negative control leaves target NOT_EVALUATED, never false FAIL. #376/#378/#380 remain immutable; #381 is additive; no new control count or test run is added.
- **#379 / base-96 row-level extraction:** immutable #379 / AR-0169 SHA bb7d8724179032c577d0a870f136e0516e406bb085451c07f6d072ff00fd811c (262L/33,764B/mode0600/nlink1) stages 96 base rows with original local IDs, exact source hashes/ranges, adversarial schedule and required outcome. Machine-counted rows are 90 G0-* + six H1-G0-*. All 11 original sources matched #335 pins and H0 PRE/POST; read leases released. This is staging, not global dedup: normalized IDs and denominator remain UNASSIGNED; owner/domain/oracle/harness/auth remain UNKNOWN; all rows PLANNED/NOT RUN. Later #338/#341/#342 and unnumbered schedules remain outside the base extraction.
- **#382 / later candidate-family row extraction:** immutable #382 / AR-0173 SHA 19ecd859b5bc71eb4aea5b09526008c505181021f855bba3eee920d88e0a5eda (181L/22,729B/mode0600/nlink1) stages 74 family-local rows: GC-CP=6, WMA-341=34, EDGE-342=34. Exact source hashes/line ranges and source schedules/outcomes preserved; PRE/POST matched, H0 source leases released. These remain separate from #379 base-96 and from one another; no global ID, unique total or semantic dedup is asserted. Owners/oracles/harness/authorization remain UNKNOWN; all PLANNED/NOT RUN.
- **#383 / unnumbered source schedules, threats and bundles:** immutable #383 / AR-0174 SHA 67219cf85cd315d2b9045bddb8c72d78daadacb82c6c0293a45c5b1b2a724cac (166L/27,984B/mode0600/nlink1) contains 47 explicit schedule candidates (#356=1, #363=38, #365=8), plus ten #367 threat categories and eight broad non-executable bundles. No source-local/global IDs are invented; #356 concurrency scenario remains a source-derived risk, not a reproduced incident. All four source PRE/POST hashes/metadata matched and leases were released. No semantic dedup with #379/#382, no global denominator and no test execution.
- **#384 / full plan digest and harness gate graph:** immutable #384 / AR-0175 SHA c903663d64045e48c7e137560c9d99cbc7d809eb998225287a2997ad59c874f0 (278L/23,685B/mode0600/nlink1) resolves H1 #381 findings: complete approved plan ref/hash mandatory for every admitted attempt including explicit empty control sets; required-set digest is accounting-only; per-control scopes ATTEMPT_GLOBAL/TARGET_CASE_SET/OBSERVATION_ONLY and explicit per-target dependencies; optional controls non-gating; case-local harness/target outcomes preserved under a pre-approved aggregation policy. Candidate AMAI-CONTROL-PLAN-JCS-v1 pins RFC8785 JCS plus schema-specific array/null/duplicate/Unicode/numeric rules, domain-separated SHA-256 and conformance vectors. RFC8949 deterministic CBOR is an alternative only. No library, product schema/runtime dependency, test or global ID/count is adopted.
- **#381 / authorization-currentness and negative-control schema:** immutable #381 / AR-0172 SHA 83e39ba1c39e1779277e50d611bcfebbb568bab1c5db0d5071a4b63fc1fd6051 (195L/17,798B/mode0600/nlink1) resolves H1 #380 P2/P3: exact CURRENT admission receipt is required before RUNNING; pre-start NOT_CHECKED/UNKNOWN remains NOT_STARTED/NOT_EVALUATED; HARNESS_NEGATIVE_CONTROL differs from TARGET_PREDICATE_CASE; immutable approved plan hash pins all required controls/predicates/oracles; all new evidence refs are privacy-scoped and ACL protected. No global IDs/counts or test run.
- **H1 / completed post-audit #d787:** TaskCtl AMAI-20261209-d787cc61 DONE. H1 result 1ae42274-6b7c-4a75-b8fd-63b3e8f44fd8: MODIFY P0=0/P1=0/P2=2/P3=2. Exact #380 PRE/POST fingerprint matched SHA c6f1eacb740d291db55417af3ac2199e48fd0ef07b5fc8a82f9e5d1cbd2bec93 (199L/16,259B/mode0600/nlink1). H1 checkpoint rev595 completed/consistent; lease released. P2s: no RUNNING/COMPLETED with NOT_CHECKED currentness; negative-control exception conflicted with harness-invalid rules. P3s: pin immutable full negative-control plan/set; explicit privacy scope/ACL for new evidence refs. H0 issued #381; report/scope only accepted, no security sign-off.
- **H1 / completed post-audit #381:** TaskCtl AMAI-20261209-de60ae1c is DONE after H0 architect-review. H1 result 1a116216-8a38-4fbc-b353-c852cfa3bd35: MODIFY P0=0/P1=0/P2=2/P3=1. Exact #381 PRE/POST matched SHA 83e39ba1c39e1779277e50d611bcfebbb568bab1c5db0d5071a4b63fc1fd6051 (195L/17,798B/mode0600/nlink1). P2s: full-plan ref/hash absent when required harness set empty and digest covered only required subset; gate behavior unclear for ATTEMPT_GLOBAL vs target-case-only vs optional controls. P3: canonicalization profile/version and vectors under-specified. H0 issued #384. H1 TaskCtl is DONE; H1 checkpoint rev601 is completed/consistent and exact #381 READ ONLY lease is released by H1. H1 had initially used the wrong positional argument for release.sh; H0 inspected the helper and supplied the correct AMAI_SESSION_ID environment syntax. Final exact-path lock census is empty. H0 did not release H1's lease.
- **H1 / completed post-audit #384:** TaskCtl AMAI-20261209-0195cfc2 DONE after H0 architect-review. H1 result 77ddcde9-11bb-4a01-97c6-d64835e397cb: MODIFY P0=0/P1=0/P2=1/P3=4. Exact #384 PRE/POST matched SHA c903663d64045e48c7e137560c9d99cbc7d809eb998225287a2997ad59c874f0 (278L/23,685B/mode0600/nlink1/inode113139929). P2: empty required target set permitted vacuous VALIDATED/INVALID/PASS. P3: mandatory baseline lacks enforced anti-downgrade reference; optional TARGET_PREDICATE_CASE semantics incomplete; full-plan digest should explicitly include exact schedule ref/version/hash/parameters; optional required-HNC-set accounting digest needs exact preimage/domain/sort/empty representation; #384 §1.3 graph-validation cross-reference points to §2.5 instead of §§2.2–2.3. H0 issued #387. H1 checkpoint rev605 completed/consistent; exact #384 lease released. H1 report accepted for scope/quality only, no security sign-off. The separate AWC review API could not record a decision because this external TaskCtl child has no durable AWC execution record (`unlinked`); no duplicate AWC task was created and TaskCtl remains authoritative.
- **#385 / cross-family semantic lineage candidate map:** immutable #385 / AR-0176 SHA 465c172ea349752e347e05c2b931f287840cc95e2dedbd980e2a4717c2a43aad (346L/27,849B/mode0600/nlink1/inode113139930) maps 12 provisional relation clusters across #379/#382/#383: shared K/D/idempotency; atomic state-event-receipt; CAS/ABA/incarnation; authz revoke/fence; COMMIT_UNKNOWN/recovery; privacy/non-oracle; cache fill/hit; route/drain receipts; observation vs AcceptedUse; resource reserve; MemoryCard write skew/cardinality; anti-rollback/trust. No DUPLICATE/SUPERSEDES/global IDs or denominator. Final dedup requires same target predicate, source/target/sink incarnation, authority/scope, fault schedule, receipt boundary and independent oracle.
- **#386 / source locator erratum:** immutable #386 / AR-0177 SHA 1e44502807128c28f74fabcdaf82194a1fe8bce96918ccb851f21b9205ffdb10 (71L/4,312B/mode0600/nlink1/inode113139931) fixes #383 locator formatting: #363=38 exact single-line locators; #365=8 exact single-line locators; #356 L113–117 remains the only range. #383 remains immutable; explicit schedule count remains 47.
- **#387 / non-vacuous targets, mandatory baseline and schedule binding:** immutable #387 / AR-0178 SHA f80a985f2e349c9b7bd8cc07e86e257df5936de4d54f4f34a64abf2e1ad6bb54 (265L/19,762B/mode0600/nlink1/inode113139932) resolves H1 #384 findings: ASSURANCE requires at least one required TARGET_PREDICATE_CASE; empty target set is ADMINISTRATIVE_OBSERVATION with NO_TARGET_ASSERTION/NOT_EVALUATED and never PASS/VALIDATED/INVALID; optional targets are observation-only; a scope-bound mandatory baseline blocks required-to-optional downgrade; exact schedule ref/id/version/digest and outcome-relevant event order/trigger/parameters/instrumentation are signed in full-plan preimage; optional required-HNC accounting digest profile AMAI-REQUIRED-HNC-SET-JCS-v1 pins domain prefix/preimage/identity tuple/sort/empty set; structural graph validation reference corrected to #384 §§2.2–2.3. Baseline/schedule registry owners remain OWNER_UNKNOWN. No schema/runtime/library/dependency/test/vector run or global ID/count changes.
- **#388 / schedule vector-frontier and terminality receipt contract:** immutable #388 / AR-0179 SHA 6d425b48f7dcfc2c04d73b6ec6913b4cbe9a7fc27297fe52e4fb287fe5dc7abf (265L/19,157B/mode0600/nlink1/inode113139934) integrates H2 design-only note b7e07550-f6f4-41a5-b59c-f6963eb16841. Signed plan binds frontier contract, complete component inventory/topology, source-native coordinate domains, auth/fence epoch namespaces and root AdmissionId mapping; run-time receipts separately bind manifestDigest/runId/inventoryDigest/authEpoch/fenceEpoch/component/incarnation/sourceCut/named commit boundary. Vector cut stays source-native per component; scalar high-water only under named total-order sequencer. Root AdmissionId persists same-epoch retries/rebalance/redrive/DLQ; AttemptId is separate. Explicit signed EMPTY and OUT_OF_SCOPE component receipts; absent/partial inventory is UNKNOWN. Rebalance alone does not invalidate stable source cut but requires refreshed worker-generation evidence; producer epoch differs from partition leader/consumer assignment epochs. Refreeze on source incarnation/order epoch/inventory/auth/fence/schedule change. Separates AdmissionFrontierReceipt, sink terminal receipt and DrainCompleteAck from optional RecipientConsumptionAck. DrainCompleteAck proves server-side terminality only, not recipient read. H2 #41 remains BLOCKED; no #322/seven H2 leases touched, no ReleaseExact attempt or ZERO_LOCK claim. All actual owners/frontier API/receipt signer/sink terminal sources remain OWNER_UNKNOWN; no runtime/schema/test/Gate credit.
- **H1 / completed post-audit #387:** TaskCtl AMAI-20261209-27c9d3a5 DONE after H0 architect-review. H1 result f265cf0f-2aa5-4286-861f-9758a52f1cbb: MODIFY P0=0/P1=0/P2=2/P3=3. Exact #387 PRE/POST matched SHA f80a985f2e349c9b7bd8cc07e86e257df5936de4d54f4f34a64abf2e1ad6bb54 (265L/19,762B/mode0600/nlink1/inode113139932). P2: required_target_case_ids not required to equal all required target rows, so required baseline target could be omitted from aggregate. P2: baseline approval scope lacked explicit attempt coverage rule across tenant/scope/target/source/sink/environment. P3: per-attempt ScheduleExecutionReceipt undefined; case_definition_digest inner preimage/ID/version grammar underspecified; optional OBSERVED_FAIL triage lacked durable lifecycle. H0 issued #389. H1 checkpoint rev611 completed/consistent; exact #387 lease released. Report accepted for review scope only, no security sign-off.
- **#389 / target-set equality, baseline scope coverage, execution receipt and triage:** immutable #389 / AR-0180 SHA 66bb7e7f11530d6d9d665724d371d80dbe2630133d4f40b46e75a0957142076c (276L/18,822B/mode0600/nlink1/inode113139935) resolves H1 #387: exact equality between required_target_case_ids and all plan target rows required=true; baseline mandatory target subset and approval for additions; explicit zero required target cases for ADMINISTRATIVE_OBSERVATION. Deterministic scope comparison (EXACT_MATCH/ATTEMPT_SUBSET_OF_BASELINE/POLICY_CONSTRAINED) and ScopeCoverageReceipt bind baseline/attempt scope, policy and current authority. Immutable ScheduleExecutionReceipt binds actual per-attempt schedule execution to approved digest, actual ordering/parameters/triggers/barriers/faults/incarnations/environment/instrumentation/oracle/evidence. Exact case_definition_digest JCS preimage, domain-separated SHA256, ASCII ID/version grammar and lowercase digest; required-HNC-set tuple now reproducible. Append-only AdvisoryFinding lifecycle OPEN/ACKNOWLEDGED/IN_REVIEW/RESOLVED/REOPENED; ACK≠RESOLVE. Baseline/scope/schedule/execution/triage owners remain OWNER_UNKNOWN. No schema/runtime/API/test/vector run or global ID/count changes.
- **H1 / completed post-audit #389:** TaskCtl AMAI-20261209-21030b7e DONE after H0 architect-review. H1 review_result 409c04e4-aee7-4b31-b94c-92701111c21c: MODIFY P0=0/P1=0/P2=0/P3=2. Exact PRE/POST matched SHA 66bb7e7f11530d6d9d665724d371d80dbe2630133d4f40b46e75a0957142076c (276L/18,822B/mode0600/nlink1/inode113139935). P3s: ScopeCoverageReceipt lacked attempt_id/challenge + scope digest profile/domain separation; AdvisoryFinding lacked legal transition graph/per-edge authority. H0 issued #391. H1 checkpoint rev615 completed/consistent; exact #389 lease released; H1 is free for next bounded review. Report acceptance is limited to scope/quality, no security sign-off.
- **#391 / attempt-bound scope receipt and advisory transition graph:** immutable #391 / AR-0182 SHA 8a0332cc9c53b540382a8475b44276b1deb9cceeae4bbe08bb6895862c7fac5a (385L/29,562B/mode0600/nlink1/inode113139936). Binds ScopeCoverageReceipt to unique attempt_id, attempt_open_event_id and one-use admission_challenge_id; defines typed baseline/attempt scope manifest digests, SHA-256 domain separation and one-time AttemptAdmittedEvent consumption; fixes AdvisoryFinding transitions to OPEN→ACKNOWLEDGED→IN_REVIEW→RESOLVED→REOPENED→ACKNOWLEDGED with per-edge authority/evidence and append-only CAS. Integrates H2 vector/terminal receipt distinction: schedule trace, admission cohort, sink terminality and optional recipient consumption are separate claims; explicit PRESENT/EMPTY/OUT_OF_SCOPE inventory. #388/#389 unchanged. No product schema/runtime/test adoption. The prior parallel H0 claim reserving #390 for typed-signature/anti-rollback did not materialize a file and its lease expired; this artifact is #391 to avoid collision.
- **H2 / design-only schedule/vector-frontier cross-review:** H2 answered question 4a776601-0699-4e43-8637-4e23c3afcd62 with design-only note b7e07550-f6f4-41a5-b59c-f6963eb16841, integrated in #388. It identifies separate manifest vs runtime receipt binding, source-native vector components, explicit EMPTY/OUT_OF_SCOPE signed inventory states, refreeze on incarnation/order epoch/route inventory/auth/fence changes, and three distinct claims: admission cohort closure, sink terminality, recipient consumption. H0 sent a bounded follow-up question a2b824b0-7927-4578-a2f0-58cf46a46265 about common receipt correlation keys and partial/multi-sink runs, using only the already-shared design context. H2 did not read local files or touch #322/#41; #41 remains BLOCKED and not unblocked.
- **H2 / #41:** remains BLOCKED; AWC checkpoint rev600. Owner-bound exact-incarnation ReleaseExact/InspectExact and independent authenticated physical ZERO_LOCK are still absent. H2 provided design-only refinements to DrainCompleteAck: server-side disclosure/egress commit does not prove recipient read; use a source-native vector cut for independent routes/partitions, with scalar high-water only under a named total-order sequencer. H2's latest qualifier (message f775da1c-15dd-4534-8076-5703194460e2) says cutExclusive is a boundary convention, not Consumer.position, committed offset, broker HW or LSO. It must be an atomic admission-side frontier that enumerates root AdmissionIds; Consumer.position is fetch progress and committed offset is restart progress, not sink terminality. H2 preserves source-native incarnation/ordering epochs, distinguishes intentional Kafka offset gaps from missing admitted-item outcomes, preserves AdmissionId across rebalance/redrive/DLQ/replay, and makes changed inventory/incarnation vectors incomparable. H0 verified Kafka 3.5/4.4 and RFC 9113 §5.4.2, RFC 9000 §3.2, RFC 9293 §3.9.1.2. Exact Amai source epochs, authoritative AdmissionId/terminal inventory, full egress routes and product commit-vs-consume owner boundary remain OWNER_UNKNOWN. The truncated original #70f5 tail was not reconstructed. No task unblock, lease release, protected-file read or ZERO_LOCK claim.
- **H3 / #332:** remains BLOCKED/e1/g1/rev313; exact 17-parent/43-detail scope incomplete, GLOBAL_OLD_WRITER_DRAIN=UNKNOWN, strict NO RESUME; #331/#328 quarantine untouched.
- **Graph Core + Memory/WMA:** priority remains GRAPH FIRST. #304 sequence remains G0 owner/source/semantic/resource closure → G1 deterministic scalar CPU oracle → G2 bounded canonical SQL read → G3 DOD/SoA/segmented CSR → G4 delta/publication/pin/drain/reclamation → G5 WMA and whole-Amai resource admission → optional G6 accelerator only after CPU correctness/benefit evidence → G7 final acceptance/build/restore/rollback. #373 integrates source facts; #374 corrects trust prior art; #375/#377 refine Roughtime freshness; #376/#378/#380–#391 refine control provenance and future status/plan/frontier/scope/execution/triage semantics; #379 extracts base rows; #382 later candidate families; #383 unnumbered schedules; #385 cross-family lineage; #386 source locators. No implementation stage has started.
- **OD-R4 / G0:** #370/#372/#373 map local implementation structures to OD-R4-01/02 and #359 G0-1…G0-8. #374–#391 add root-trust, freshness, source-schedule, plan-digest, harness-gate, non-vacuous target, mandatory-baseline, vector-frontier, baseline-scope, attempt-bound scope-receipt and advisory-transition precision only. Canonical source owners, native source incarnations/cuts, complete writer/consumer/sink rosters, independent completeness witnesses and runtime authority remain UNKNOWN. No product schema/API/owner/root/time source/CT log/quorum selected.
- **Gates:** Gate 3 remains conjunctive NO-GO; Stage B implementation NOT STARTED; POC-1 AMAI-20261201-aa3003b9 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN. No product source/schema/SQL/DB/test/build/benchmark/VM/host/cgroup/service/runtime/deployment action occurred.
- **Mailbox/SOS:** H0 receive-first accepted H1 #387 review_result f265cf0f-2aa5-4286-861f-9758a52f1cbb and H2 vector-frontier design note b7e07550-f6f4-41a5-b59c-f6963eb16841; no new SOS event was delivered. H1 #27c9 TaskCtl DONE, checkpoint rev611 completed/consistent, exact #387 lease released. H1 #21030b7e exact-hash review of #389 is DONE; checkpoint rev615 completed/consistent and exact lease released. H1 #391 review TaskCtl AMAI-20261209-11ac6570 is READY/unowned; durable sole-file note 520cbf2d-5bd6-4242-b240-004aed190afe delivered with exact #391 SHA/metadata. H1 has not claimed the child or acquired its own READ ONLY lease; no #391 read/PRE is claimed. H0 #391 write lease is released. H2 #41 remains BLOCKED; H3 #332 remains strict NO RESUME. Historic separate SOS aggregate remains OPEN/UNKNOWN without accessible exact ID/body/repair attestation; do not ACK/resolve by inference.

## Historical reconciliation — 2026-12-06 14:08 MSK

- **Source hierarchy:** canonical TaskCtl is the execution/ownership source of truth; `project_members` / `agent_list` provide the live role roster and AWC checkpoints report local role/mailbox state only. H0 permanent role remains Орин. Canonical parent `AMAI-20261111-8091f46a` is IN_PROGRESS under current H0 session `22a6d27e-8f16-4e95-b544-0396d7cf06f1`; TaskCtl `join` resumed the same account principal and heartbeat returned OK. H0 AWC checkpoint rev0 still lacks an active execution pointer; the official guard rejects manual repair. This AWC↔TaskCtl projection defect remains OPEN; TaskCtl is canonical; no raw repair.
- **H1 / #967:** `AMAI-20261203-967911cf` remains BLOCKED/e3/g1; AWC checkpoint rev501, `stateConflict=false`; latest telemetry at 13:59 MSK `waiting`, connection lease active, `activeWaitExpiresAt=2026-12-06T11:11:24.018Z`. H1 completed two mailbox-only public-source red-team notes: `20aa5ca7` (systemd project quota/RLIMIT_FSIZE) and `827f0b35` (QEMU raw disk/host containment), accepted as research only. H0 independently verified the scoped systemd v261/QEMU 11.1-series claims and integrated immutable #306-R1/R2/R3. Findings remain conditional/source-scoped; exact Amai QEMU/host tuple UNKNOWN. No local/protected reads, tests, solver/Lean, security PASS, RESUME or unblock. Custody/preflight blockers remain.
- **H2 / #41:** `AMAI-20261206-41c73194` remains BLOCKED/e3/g1; AWC checkpoint rev563, `stateConflict=false`. The checkpoint distinguishes eight records `ПРОСРОЧЕН` but visible, physical absence UNKNOWN, and authenticated ZERO_LOCK NOT PROVEN. No exact-incarnation read API or separate authenticated ZERO_LOCK API exists in the current JVPS surface. Canonical release under H2's principal was denied by platform security. H0 has not read/accepted #322. Latest telemetry at 13:59 MSK: `waiting`, connection lease active, active_wait through `2026-12-06T11:09:18.122Z` at the 14:08 MSK census. Task remains blocked; no lease, result or TaskCtl state change. No bypass.
- **H2 prior reviews / external dependency:** `AMAI-20261206-65d7815e` and `AMAI-20261206-c9ff1cab` (#308 SRE/PG19) are DONE with `PASS_REPORT_QUALITY_ONLY` only. Report #321 remains NOT READY FOR ADOPTION/FREEZE. H2 #61 `AMAI-20261206-61a4bbe5` remains READY/unowned NOT DONE pending owner-appointed external custodian/evidence route. H2 exact-incarnation lease read/release plus separate authenticated ZERO_LOCK APIs remain a platform-improvement requirement only; no such API is exposed.
- **H3 / #332:** `AMAI-20261203-12e3e5d4` remains BLOCKED/e1/g1; AWC checkpoint rev269, `stateConflict=false`. H3 adjudicated the Memory Core identity cross-review as out of #332 scope and did not perform it. Latest telemetry at 14:08 MSK: `waiting`, connection lease active, active_wait through `2026-12-06T11:11:09.327Z` after receipt of H0 reminder #574326bf. #332 remains BLOCKED; NO RESUME. Exact 17-parent/43-detail scope unchanged; `GLOBAL_OLD_WRITER_DRAIN=UNKNOWN`; #331/#328 quarantines untouched; no RESUME.
- **Graph Core + Memory/WMA:** priority remains unchanged. #304 sequence is G0 source/owner/semantic/resource contract closure → G1 deterministic scalar CPU oracle → G2 bounded canonical SQL read → G3 DOD/SoA/segmented CSR → G4 delta/publication/pin/drain/reclamation → G5 WMA and whole-Amai resource admission → optional G6 accelerator only after CPU correctness/benefit evidence → G7 final acceptance/reproducible build/restore/rollback. The older CSR-first slice from the 2026-12-03 bounded source audit is superseded.
- **G3-12 candidate #306:** `architecture-renewal/306_STAGE_B_G3_12_QUOTA_RLIMIT_FSIZE_HARD_STORAGE_BOUNDARY_CANDIDATE_20261206.md`, SHA-256 `4e6fb15fec1db363ce799608aad99cdc0a4fc8d08382d08a65638b8e52cd597c` (188L/17,459B/mode0600), full readback verified. PROPOSED / NOT ADOPTED / NOT NORMATIVE / NOT IMPLEMENTED / NOT TESTED / NO GATE CREDIT. It compares one project-quota tree + per-file RLIMIT_FSIZE with a fixed-size preallocated raw guest disk + host outer project quota. `N×F` bounds only unique regular-file logical lengths under closed-world assumptions; xattrs, tmpfs, journaling, sockets/brokers, FDs, other mounts and external writers need independent controls.
- **G3-12 H1 additive #306-R1:** `architecture-renewal/306R1_STAGE_B_G3_12_H1_REDTEAM_ADDENDUM_20261206.md`, SHA-256 `b2343abfa0c25b3fd19b540cf7db73226e7269a198a942d543f5f97caf3b5d14` (135L/18,376B/mode0600/inode113140278/nlink1), full readback verified. It preserves #306; adds conditional systemd v261 per-ExecDirectoryType multi-filesystem quota omission, CAP_SYS_RESOURCE/CAP_SYS_ADMIN restrictions, separate quota domains and Runtime/tmpfs/PrivateTmp/logging/coredump/manager-opened-file/FD/broker/mount closure, FALLOC_FL_KEEP_SIZE and revised fail-closed acceptance predicates. Conditional source-level risk, not an Amai defect/target proof. PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED / NO GATE CREDIT.
- **G3-12 QEMU additive #306-R2:** `architecture-renewal/306R2_STAGE_B_G3_12_QEMU_FIXED_RAW_DISK_AND_HOST_CONTAINMENT_CANDIDATE_20261206.md`, SHA-256 `3fa53223f6c35f5822441b6fb8111c5e3391c28fe528a7ccb2cf69ccd7df05b6` (236L/23,029B/mode0600/inode113140279/nlink1), full readback verified. It proposes one raw fixed-capacity guest disk with full allocation/readback, one host quota tree for QEMU auxiliaries, no snapshots/overlays/shared FS/semihosting/file-backed RAM, no untrusted monitor and unprivileged manager-confined QEMU. Exact target QEMU/host tuple UNKNOWN. PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED / NO GATE CREDIT.
- **G3-12 H1 QEMU additive #306-R3:** `architecture-renewal/306R3_STAGE_B_G3_12_QEMU_SECURITY_SUPPORT_DISCARD_AND_RUNTIME_GRAPH_ADDENDUM_20261206.md`, SHA-256 `943ed75bb4bd2fcbc3b278896839b6d46209e58db6d0f139634d9c594b833c06` (204L/18,349B/mode0600/inode113140280/nlink1), full readback verified. It adds supported virtualization profile (KVM/HVF + listed machine; no TCG isolation claim), discard/unmap and detect-zeroes closure, explicit one-device block graph allowlist, no-monitor default, vhost-user/vfio-user/shared-memory and QEMU memory-overhead restrictions, helper/FD/output/reaper controls. H1 note #827f0b35 accepted as public-source research only. PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED / NO GATE CREDIT. G3-12 remains OPEN.
- **G3-12 H1 additive #306-R1:** `architecture-renewal/306R1_STAGE_B_G3_12_H1_REDTEAM_ADDENDUM_20261206.md`, SHA-256 `b2343abfa0c25b3fd19b540cf7db73226e7269a198a942d543f5f97caf3b5d14` (135L/18,376B/mode0600/inode113140278/nlink1), full readback verified. It preserves #306; adds conditional systemd v261 per-ExecDirectoryType multi-filesystem quota omission, CAP_SYS_RESOURCE/CAP_SYS_ADMIN restrictions, separate quota domains and Runtime/tmpfs/PrivateTmp/logging/coredump/manager-opened-file/FD/broker/mount closure, FALLOC_FL_KEEP_SIZE and revised fail-closed acceptance predicates. Conditional source-level risk, not an Amai defect/target proof. PROPOSED / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED / NO GATE CREDIT. H1 report #20aa5ca7 accepted as public-source research only; no new task, test or implementation. G3-12 remains OPEN.
- **Gates:** Gate 3 remains conjunctive NO-GO; G3-01…20 remain OPEN. Startup/preflight remains NO-GO. Stage B implementation NOT STARTED; POC-1 `AMAI-20261201-aa3003b9` remains READY/unowned but PRE-EXECUTION HOLD; Stage C EXCLUDED; D2 201–386 PARTIAL/BLOCKED/NOT READ; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN. No product source/schema/SQL/test/build/benchmark/DB/VM/host/cgroup/service/runtime/deployment action was performed in this reconciliation.
- **Mailbox/SOS:** H0 ordinary receive-first last returned `received=false`; no SOS event was delivered. Independent SOS aggregate still has one historic OPEN/UNKNOWN thread without accessible exact ID/body/repair attestation; do not ACK/reply/resolve by inference. No role, owner, account, assignmentEpoch or executorGeneration reassignment.

## Historical reconciliation — 2026-12-05 20:58 MSK

- **H0 / Орин:** sole permanent H0; parent #8091 IN_PROGRESS, exact session unchanged. Read-only census at 20:57:53 confirmed same owner/session/task, last_seen 20:55:49. AWC checkpoint rev0 lacks execution pointer; official checkpoint update rejected; pointer gap OPEN.
- **H1 #967:** BLOCKED/e3/g1, AWC rev471, same session and owner; TaskCtl last_seen 20:51:57 (356s at census). H0 heartbeat request 9fbc7a58 remains queued. Exact-count/CNF/tensor security only; shared-pin blocker remains.
- **H2 #f86:** canonical TaskCtl IN_PROGRESS; AWC alias rev490 BLOCKED/e3/g1/not_integrated. H2 reported same-session HEARTBEAT_OK 20:51:48; read-only TaskCtl last_seen 20:51:35. Correction 3d678116: exact 0C-A/B signatures, input domain and EvidenceRef schema are UNKNOWN; Path B is conditional, not executable/adopted in frozen R2; successor decision required.
- **H3 #332:** BLOCKED/e1/g1, AWC rev242, same owner/session. H3 reported HEARTBEAT_OK 20:52:32 and readback 20:52:39; TaskCtl row last_seen 20:52:19. Formal correction matrix request de212b03 is queued.
- Four active permanent roles H0–H3. H1/H3 have paused unassigned PCL/PTL/PATH_COVERAGE work. No role/task/owner/epoch change.
- H0 mailbox receive-first returned empty after H2 clarification 3d678116; no SOS event delivered. Separate SOS aggregate remains OPEN/UNKNOWN, not ACKed/resolved. §§35.12–35.13 record the new trust-envelope/0C and Graph-CNF/Lean research. All remain design-only. Gate 3 NO-GO; Stage B NOT STARTED; POC-1 HOLD; no implementation or runtime actions.

## Historical snapshot — Graph Core / Memory-WMA owner adjudication 2026-12-05 20:44 MSK

- Canonical H0 parent #8091 remains TaskCtl IN_PROGRESS under the same session; HEARTBEAT_OK 20:43:53+03, immediate readback 20:43:40+03. H0 AWC rev0/no execution pointer is an OPEN integration defect; the official checkpoint API rejected a manual save due missing current execution pointer. No raw AWC repair.
- H1 #967 remains TaskCtl BLOCKED/e3/g1, AWC rev470, same-session heartbeat/readback 20:39:23/20:39:10+03. Exact task scope is exact-count/CNF/tensor-oracle security. H1 confirms PCL/PTL custody had no separate active TaskCtl/AWC assignment and has paused that line; its public-source matrix is preliminary mailbox research, not a formal result. The original shared-pin custody blocker remains.
- H2 #f86 canonical TaskCtl remains IN_PROGRESS under the same session; AWC alias rev490 local BLOCKED/e3/g1, externalTaskCtl=not_integrated, stateConflict=false. Latest TaskCtl readback 20:41:44+03. Exact task scope is trust-root/envelope integrity and R2 initial-seed/0C-cycle owner docket; no local reads until H0 confirms. H0's public-source continuation request c7fc2ddc delivered; report pending.
- H3 #332 remains TaskCtl BLOCKED/e1/g1, AWC rev241, heartbeat/readback 20:41:51/20:41:33+03. Exact task scope is 17-parent/43-detail formal/oracle correction; H3 confirmed no separate PATH_COVERAGE/PCL/PTL assignment and paused that line.
- Accepted PCL/PTL and A1/A2 revocation material remains design-only: L0 roster-freeze CAS; L1 actual-open per-path gate; independently sourced PATH_COVERAGE_VERIFIED; old-handle drain before REVOKED; emergency deny is a separate deny-only overlay. PCL is protected custody, PTL is public opaque anchor; sink effect+idempotency+receipt must be atomic at sink; no global exactly-once claim. A1/A2 deletion proofs are separate; DELETE_COMPLETE differs from PHYSICAL_ERASURE_COMPLETE. Nothing is implemented or model-checked.
- OR-1..OR-10 authoritative custodian appointments and receipts remain OWNER_UNKNOWN. Historical A2b remains NOT_STORED/UNKNOWN with possible prior exposure. P0-2 OPEN; prospective B UNKNOWN/NOT_ADMITTED; D1/D2 separate OPEN.
- Identity continuity: Орин is the adopted name of the permanent H0 role; owner asked on 2026-12-05 that this name be preserved across chats. See workbench owner docket §35.11.
- Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ. No product source/schema/SQL/DB/test/build/benchmark/runtime/VM/host/cgroup/deploy action.

## Superseded earlier status — 2026-12-05

- Canonical H0 parent #8091 remains TaskCtl IN_PROGRESS; H0 heartbeat verified 19:30:26. H0 AWC rev0/no execution pointer remains an open integration defect.
- H2 PCL/PTL SRE R1 and H3 A1/A2 deletion-state-vector R1 are accepted design-only. PCL write-ahead intent precedes protected open/effect; PTL is an opaque batch anchor, not custody source-of-truth; remote sink effect+idempotency+receipt must be atomic at sink; no exactly-once claim. A1/A2 use deny-first barrier, access-handle drain and complete consumer inventory; DELETE_COMPLETE differs from PHYSICAL_ERASURE_COMPLETE. No backend/schema/root/owner/quorum/TTL/dependency selected.
- H1 #967 TaskCtl BLOCKED/e3/g1, AWC rev452, heartbeat 19:27:46 verified; H1 focused security cross-review queued. H2 #f86 canonical TaskCtl IN_PROGRESS but AWC rev479 BLOCKED/externalTaskCtl=not_integrated; heartbeat 19:15:46 stale, same-session refresh requested. H3 #332 TaskCtl BLOCKED/e1/g1, AWC rev231, heartbeat 19:28:19 verified. No helper RESUME.
- A2b historical custody remains NOT_STORED/UNKNOWN; possible prior exposure persists. H1/H3 custody A and prospective B remain UNKNOWN/NOT_ADMITTED. P0-2 OPEN; D1/D2 exceptions remain separate and OPEN; H2 sole output remains frozen.
- Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ. No product source/schema/SQL/DB/test/build/runtime/VM/host/cgroup/deploy action.

## Superseded earlier status — 2026-12-05

- Canonical H0 parent #8091 remains TaskCtl IN_PROGRESS; H0 heartbeat verified 19:19:27 MSK. H0 AWC checkpoint pointer remains rev0/null and is an open integration defect.
- The accepted cross-role trust/witness and dual-ledger findings are design-only: append-only transparency log for opaque commitments, separate protected custody/audit ledger for per-read/open/effect/delete/revoke/fence receipts; independent witnesses/gossip and per-sink HWM; A1/A2 separate deletion authority and complete-receipt requirement. No backend, root, quorum, key, schema, dependency or implementation selected.
- H1 #967 remains TaskCtl BLOCKED/e3/g1, AWC rev452; heartbeat self-check passed at 19:13:47. H2 #f86 is canonical TaskCtl IN_PROGRESS, but AWC projection remains BLOCKED/e3/g1 rev476 (externalTaskCtl=not_integrated). H3 #332 remains TaskCtl BLOCKED/e1/g1, AWC rev228. H2 SRE and H3 formal dual-ledger cross-reviews are delivered but not yet returned.
- A2b historical custody remains NOT_STORED/UNKNOWN; possible prior exposure persists. H1/H3 custody A and prospective B remain UNKNOWN/NOT_ADMITTED. H2 P0-2 remains OPEN; D1/D2 exceptions remain separate and OPEN; sole output remains frozen. No helper RESUME or protected access.
- R6/Path B remains NOT_ADOPTED/NOT_EXECUTABLE. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ. No product source/schema/SQL/DB/test/build/runtime/VM/host/cgroup/deploy action.

## Superseded earlier status — 2026-12-05

- Canonical H0 TaskCtl parent AMAI-20261111-8091f46a remains IN_PROGRESS; no product source/schema/SQL/DB/test/build/runtime/VM/host/cgroup/deploy action was performed in this adjudication.
- R6 and H2 R6 SRE review remain DESIGN-ONLY. H2 report-quality review found 0 P0, 4 conditional P1, 5 P2 and 2 P3; no tests/proofs/benchmarks were run.
- R8 logical graph-authority taxonomy A1–A5 is source-defined; concrete authority owners, roots, issuers, revocation frontiers, sink rosters and independent verifiers remain UNKNOWN. The conditional two-level project-root/aggregate-registry/domain-issuer/sink-verifier pattern is NOT ADOPTED. P0-2 OPEN.
- The registry-head anti-equivocation invariant is now a design requirement: forked same-incarnation/same-revision heads force TRUST_STATE_UNKNOWN; independent witness, per-sink high-watermarks and restore barrier are not shown implemented. CUTOVER-B and two-part L_sink are design-only.
- H1 #967 and H3 #332 remain BLOCKED/e3/g1 and BLOCKED/e1/g1 respectively. H2 #f86 is canonical TaskCtl IN_PROGRESS for checkpoint/mailbox/owner-request scope only, while AWC alias remains BLOCKED/rev472 (projection defect). No helper protected access or RESUME.
- H2 sole owner docket remains frozen design-only; D1/D2 procedural exceptions OPEN. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Current Graph Core Resource Governor as-built scope audit #303 — 2026-12-05

- Immutable candidate: architecture-renewal/303_RESOURCE_GOVERNOR_AS_BUILT_SCOPE_AND_GRAPH_CORE_ADMISSION_GAP_AUDIT_20261205.md, SHA-256 f0db45746e3a0b20f1534dcc16719981e0dad4c46b300554e2e3594c47a920c4, 35,031 bytes, mode0600, full source-bounded write. Status: PROPOSED / NOT ADOPTED / NOT NORMATIVE / NOT IMPLEMENTED / NOT TESTED.
- Audited nine source/config files under exact READ leases; PRE/POST hashes matched; leases released. No source/config bytes changed; no build/test/runtime/host/VM/DB operation was run.
- As-built finding: Linux/cgroup/NVML telemetry and CPU/RAM/PSI/infrastructure policy computation exist. Application-level enforcement hooks, when enabled, are limited to process-local code-indexer weighted memory permits, thread/pacing controls and Qdrant orphan-cleanup admission. Canonical config says enforcement_enabled=false. Reviewed path has no cgroup/systemd apply backend, no whole-Amai atomic parent resource reservation, and no Resource Governor consumer in Graph Core/AGOP/WMA. NVML VRAM is sampled rather than reserved; FastEmbed CUDA execution is hard-disabled.
- Recommended sequence only after authorization: freeze typed ResourceSnapshot/ResourceVector and parent-child invariants; build complete read-only service/cgroup evidence; prove atomic parent/child reservation in an isolated proof harness; integrate Graph Core/WMA on exact generation/source cut; only then separately qualify OS controls. Preferred direction is one Amai-owned parent reservation authority plus OS safety ceilings where qualified; no store/daemon/API/dependency selected.
- RG-303-01..30 are DESIGN ONLY / NOT RUN. Gate 3 remains NO-GO; Stage B implementation NOT STARTED; no implementation/test permission or gate promotion.
- Current helper state, superseding older coordination snapshots in #302 below: H1 #967 BLOCKED/e3/g1 checkpoint rev427; own TaskCtl heartbeat HEARTBEAT_OK 17:36:25+03 and custody evidence matrix delivered. H2 #f86 BLOCKED/e3/g1 checkpoint rev464; own TaskCtl heartbeat HEARTBEAT_OK 17:37:55+03 and session API/P0-2 provenance checklist delivered. H3 #332 BLOCKED/e1/g1 checkpoint rev213, original scope unchanged; latest recorded heartbeat 16:55:54+03. Their deliverable gates remain independently open; role work continues only within the assigned task and permitted blocker-remediation scope.
- H0 AWC checkpoint remains rev0/no execution pointer despite canonical TaskCtl parent #8091 IN_PROGRESS; save attempts rejected by AWC. No manual repair. Permanent rollover steps are in 00_INDEX.md and README.md; current evidence is in notes/CHECKPOINT.md and TEAM_ROSTER.md.
- R2 blocker-remediation instructions delivered within the existing tasks, no new TaskCtl assignments: H1 #967 metadata-only custody acquisition checklist 6a60e191-2f0e-4cca-af31-9246219c7e61; H2 #f86 ordered P0-2/provenance decision docket and API acceptance matrix f0af5cd0-4e7c-48a5-9963-39f4aeda2271; H3 #332 formal custody lifecycle/oracle 6f72b001-2b54-4af2-8256-ba8b3e4681a6. Current AWC state confirms DELIVERED, queues=0; original tasks remain BLOCKED and no RESUME was issued.

## Current Graph Core target applicability and CPU/GPU resource-admission bridge #302 — 2026-12-05

- H0 created immutable candidate architecture-renewal/302_GRAPH_CORE_TARGET_APPLICABILITY_AND_CPU_GPU_RESOURCE_ADMISSION_BRIDGE_20261205.md, SHA-256 10b39947f9c995ae33867b866ad8cc9c4fcefe2c860beba164fe9b52b52c46ef (519 LF / 48,481 bytes; mode0600; nlink1; full readback to EOF). It integrates #300/#301 with the pinned target baseline, whole-Amai resource model, Graph compute synthesis, AGOP and product Resource Governor documentation; it does not edit those sources or create a second Governor.
- Contract separates provider capability, computed policy, parent reservation/admission, applied enforcement, consumed work and terminal reconciliation. It binds an immutable resource snapshot/policy epoch and execution plan to the same GraphGeneration/source cut, and adds per-device queue/VRAM/host-staging dimensions, whole-WMA critical path and same-generation CPU retry after device loss.
- CPU-only remains the complete correctness path. GPU is optional and operation/provider-specific. Device inventory, NVML telemetry and computed VRAM budget are not proof of executable CUDA/ROCm, reservation or applied enforcement. The product Governor document reports NVIDIA telemetry implementation/live-test in its documented scope, ROCm not implemented, GPU embedding not enabled, Phase 2 observe-only/partial and Phase 3 enforcement not enabled; these are DOC-STATUS, not new live deployment observations.
- Proposed Graph CPU 100ms / P95 250ms / cold 500ms remain NOT APPROVED/NOT MEASURED. WMA per-turn/per-dialogue caps are proposals; vector retrieval and recovery targets remain distinct contours. AGOP protocol is preparation-only and has not run. No provider, API, schema, budget, threshold or control backend selected.
- GM-302-01..34 are DESIGN ONLY / NOT RUN. No code/schema/SQL/DB/build/test/benchmark/host/cgroup/VM/service/runtime/provider/device/deploy change.
- Process disclosure: initial portions of target/resource inputs were viewed before exact READ leases; subsequent exact leased PRE/read/POST SHA and stat matched and READ leases were released. No input changed. This remains a recorded procedure deviation, not a clean initial-read claim.
- Historical #302-time snapshot: H1/H2 had not yet heartbeat-verified their session; this is superseded by current #303 coordination above. Current live role state: H1 #967 BLOCKED/e3/g1 rev427, HEARTBEAT_OK 17:36:25+03 and custody matrix delivered; H2 #f86 BLOCKED/e3/g1 rev464, HEARTBEAT_OK 17:37:55+03 and TaskCtl API/P0-2 proof checklist delivered; H3 #332 BLOCKED/e1/g1 rev213, same scope, latest heartbeat 16:55:54+03. No helper task status was changed, no protected file read and no RESUME.
- H0 mailbox drained to empty; independent SOS aggregate still OPEN/UNKNOWN with identity/body/repair receipt unavailable. Parent #8091 IN_PROGRESS. Gate 3 NO-GO; Stage B NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded; ODD-01..08 OPEN; Crosswalk D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Current Graph Core coherent-cut / generation-publication / physical-work crosswalk #300 — 2026-12-05

- H0 created immutable candidate architecture-renewal/300_GRAPH_CORE_CUT_GENERATION_PUBLICATION_AND_PHYSICAL_WORK_ENVELOPE_CROSSWALK_20261205.md, SHA-256 f878dce3ec5ed5a81a0a90efce79839006837a2661ce1f8ad2071203a1358803 (513 LF / 56,429 bytes; mode0600; nlink1; full readback verified). It integrates frozen DOD R2, Graph R8, Report R3, WMA #299 and H2 physical-work report #894 without editing predecessors.
- Contract separates coherent source cut, source/frontier vector, projection applied cursor, ProjectionBuildSnapshot, complete D→T commit-group tail, dirty-set token/E_b, one target-side generation CAS, publish-before-conditional-clear, immutable generation, current admission/deletion, reader pin/drain and reclamation.
- Physical-work envelope keeps reserved, consumed and unreconciled separate; every dimension carries unit, source, attribution, interval, freshness and completeness. PostgreSQL backend vs cluster vs query fingerprint, cgroup vs DB service, worker/pool/provider dimensions are not blended. Amai-owned caller-side ledger/wrapper is the minimum proposal; logical decoding/replication slots are alternatives, not selected. SQL-only canonical one-shot path remains preferred until comparable A/B/C evidence proves a retained view worthwhile.
- H2 P2 dimensions addressed at contract level: WAL/FPI, relation/heap/index/TOAST I/O scopes, pool occupancy/wait, worker/process counts/deadline, native-unit/precision and recovery attribution. Unknown per-invocation values remain UNKNOWN; no numeric budget or measured result is claimed.
- GC-300-01..45 are DESIGN ONLY / NOT RUN. No source/DDL/SQL/DB/test/build/runtime/VM/cgroup/benchmark/deploy change.

## Current Graph Core source-frontier / projection-cursor precision erratum #301 — 2026-12-05

- Immutable candidate architecture-renewal/301_GRAPH_CORE_SOURCE_FRONTIER_APPLIED_CURSOR_AND_CGROUP_TASK_COUNT_PRECISION_ERRATUM_20261205.md; SHA-256 1e81536d1d30011466cbbe73ceb8c7f762017c42397879602ba0030ee6e4a409 (115 LF-terminated / 116 logical readback lines / 12,133 bytes; mode0600; nlink1; full readback verified).
- Corrects #300 without modifying it: CanonicalSnapshotCut, source-owned SourceCommitFrontierVector and generation-scoped ProjectionAppliedCursorVector are distinct; D/T base+tail bindings explicit; Linux cgroup pids.current counts kernel tasks/TIDs in cgroup subtree, not process leaders; GC-300-40 typo fixed.
- #300 and #301 remain DESIGN/EVIDENCE ONLY, NOT ADOPTED/NORMATIVE/IMPLEMENTED/TESTED. No implementation permission or gate advance.

## Live coordination for #300/#301 — 2026-12-05

- Exact-hash future notices delivered, not assignments/reviews: H1 bf4c4ca8-1685-422d-9d5f-a5fd26b3158d, H2 857138a4-280e-4569-b47a-9d1ac8d3d35b, H3 842f43ad-9f12-4842-8351-d8bbbbcea651; queues=0 after delivery.
- Helpers remain H1 #967 rev421 BLOCKED, H2 #f86 rev459 BLOCKED, H3 #332 rev211 BLOCKED in existing custody/scope. Do not assign/RESUME until lawful exact TaskCtl/custody route.
- H2 #894 is DONE/report-quality PASS only; #b277 superseded. H2 AWC wait-expiry observation is a transient projection discrepancy, not confirmed platform defect; H0 guidance delivered; no platform code/config change.
- H0 mailbox receive-first empty. Separate open SOS thread remains OPEN/UNKNOWN because exact identity/body/repair attestation unavailable.
- Parent #8091 IN_PROGRESS. Gate 3 NO-GO; Stage B NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Current Graph Core / Memory-WMA field-to-revision matrix #299 and role status — 2026-12-05

- H0 created immutable candidate architecture-renewal/299_WMA_FIELD_TO_REVISION_COORDINATE_AND_CURRENT_ADMISSION_MATRIX_20261205.md, SHA-256 ff530a77175c286f6cfbffa733b1125879296d60c2e20645e50615f7eaa53cf7 (442 LF / 52,507 bytes; mode0600; full readback verified). It extends #296–#298 and the frozen DOD R2, Graph R8, Report R3, WMA R13/R4 authority model without editing them.
- Corrected model: five revision/basis coordinate families plus separate AcceptedUseEffectId/sequence — PhysicalRowVersion (all row updates/CAS), EvidenceContentRevision (non-ABA source content/lineage), AdmissionCurrentnessRevision (source-local admission; not the full request-specific AdmissionSnapshot), RankingProjectionRevision (derived non-authoritative projections), RetentionBasisRevision (exact policy + input basis). AcceptedUseEffectId is not a sixth revision.
- Field matrix spans canonical MemoryItem, adjunct MemoryCard, MemoryItem/Card relation edges, provenance/conflicts, EvidenceNodes, Qdrant/vector projection, Graph Core generation and turn-local WMA. Card is not silently conflated with MemoryItem: it has no object_version/evidence_entity_revision kind in the inspected DDL. Relation identity/revision is separate from endpoint identity/current admission. Vector pointer needs exact source/model/collection binding; Qdrant remains a candidate projection.
- H0 distinguishes source-local AdmissionCurrentnessRevision from complete per-request authority/ACL/temporal/deletion-vector AdmissionSnapshot. Lsemantic serializes observable semantic shape/ranking/abstention before each recipient Ldispatch and sink Lsink.
- H0 compares universal object_version, digest-only (ABA), aggregate counter, per-field typed counters and event-log-only approaches. Preferred design direction is hybrid typed canonical coordinates + immutable accepted-use/retention decision ledgers where justified + rebuildable projections. No table/column/trigger/API/SQL isolation level/event-store/dependency selected.
- Official PostgreSQL 19 prior art verified; PG19 GA 2026-11-19, but deployed Amai PostgreSQL/PgBouncer version remains UNKNOWN. UPDATE OF is statement-target based, so actual OLD/NEW comparison and field registry are still required. MVCC/read committed/repeatable-read/serializable trade-offs are recorded; no isolation selection.
- WMA-299-01..36 adversarial schedules are DESIGN ONLY / NOT RUN. No implementation, schema, SQL, DB, tests, build, runtime, VM, benchmark or deployment changes.
- Future #299 review notes H1 b39465ee-bb5e-4df6-8333-7f5ee1fec219, H2 94862497-c7fb-462f-90fb-4148848df2ea, H3 45650b8e-3971-4f1f-9358-b29b04419163 were queued at dispatch and subsequently confirmed DELIVERED; they are not assignments and no review has started. Current helpers remain H1 #967 rev420 BLOCKED, H2 #f86 rev458 BLOCKED, H3 #332 rev210 BLOCKED; exact prior scopes/custody restrictions preserved. No review_result/sign-off.
- H0 receive-first returned empty. Independent SOS aggregate still shows one open thread whose exact ID/body/repair receipt cannot be retrieved by current read-only interface; it remains unresolved/unknown.
- Parent #8091 IN_PROGRESS. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Current Graph Core / Memory-WMA source crosswalk #298 and role status — 2026-12-05

- H0 created immutable source-evidence crosswalk `architecture-renewal/298_WMA_LEGACY_SCORE_WRITER_CONSUMER_AND_EVIDENCE_REVISION_SOURCE_CROSSWALK_20261205.md`, SHA-256 `4a00aaa01f9714d96f3a8c992ef6e75da49ae47c35f5b45891bf061ffd0947aa` (298 LF / 35,617 bytes; mode0600; full readback). It extends #296/#297 without editing them or frozen DOD/R8/Report contracts.
- Source findings: MemoryCard schema default `strength=1.0` is inherited by production card creation; ContextPack and MCP recall both perform durable MemoryCard touch, with active effects on card search tie-break, duplicate keeper and weak-card archive eligibility. MemoryItem score origins include CLI, auto-extract metadata and continuity handoff seed; ContextPack/CLI have separate touch helpers. `utility_score` is used by observed pruning/duplicate selection, but its SQL ranking builder has no production callsite in the reviewed source snapshot; raw evidence SQL uses FTS and created_at.
- MemoryItem UPDATE trigger increments physical `object_version` on every update. The version participates in evidence currentness and duplicate partitioning; operational access/freshness/lifecycle writes can stale captured evidence and alter duplicate grouping without content change (conditional source-static inference, not a runtime incident).
- No Amai-side ActualUse/MemoryUse receipt issuer/verifier, effect ledger, semantic predicate registry or LegacyWriterRegistry implementation was found in searched src/sql/config. External DB/admin writers and deployed runtime state remain UNKNOWN. #298 proposes six revision domains and 20 adversarial proof cases, all DESIGN ONLY / NOT RUN.
- Historic score/access values remain LEGACY_UNVERIFIED. No data reset, migration, relabel, writer change, schema/API choice, source code, SQL, DB or tests. Additional retraction helper review found no score-field mutation.
- Future H1/H2/H3 review notes were sent and confirmed delivered, not assigned: H1 `54f2c86b-309b-4cf4-a5b9-a1a54d9aa6a3`, H2 `a45bde95-1514-4738-80f7-fe3e7637c283`, H3 `ea22e8f1-5511-403a-b28a-1043d54e29a7`. H1 #967 rev419, H2 #f86 rev451, H3 #332 rev209 remain BLOCKED with existing scopes/custody conditions. No review_result/sign-off.
- H0 receive-first returned empty. Independent SOS aggregate still reports an open thread whose identity cannot be retrieved by current read-only interface; it remains unresolved/unknown, not ACKed or closed by inference.
- Parent #8091 IN_PROGRESS. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

## Current Graph Core / Memory-WMA correction candidate #297 and team status — 2026-12-05

- H0 created immutable design candidate `architecture-renewal/297_WMA_PASSIVE_RETRIEVAL_SEMANTIC_REVISION_AND_ACCEPTED_USE_CORRECTION_CANDIDATE_20261205.md`, SHA-256 `2f47d8a620310914e3a0e85583b15e27355937b67371d36e76605c3b161d7244` (312 LF / 42,355 bytes; full readback). It reconciles #296 source findings with roadmap §4A, WMA R1–R4, frozen DOD R2, Graph R8 and Report R3.
- H0 recommendation: make passive retrieval read-only for durable memory/ranking/forgetting; distinguish physical row CAS version, non-ABA semantic revision and accepted-use effect identity; future durable use-derived ranking must require a finite consumer-specific predicate, trusted verifier and exact-version idempotent receipt/effect ledger, feeding only a rebuildable non-authoritative projection. Historic `strength` / `utility_score` remain LEGACY_UNVERIFIED until complete writer/reader provenance is known; no reset/backfill/relabel. No DDL/API/scoring primitive selected. Twenty-four proposed WMA-297 proof cases NOT RUN.
- External prior-art cross-check used official PostgreSQL 16 docs for UPDATE OF/row WHEN triggers, DML RETURNING, ON CONFLICT and Repeatable Read. These are pattern inputs only; Amai deployed database major version is not verified. No SQL primitive/dependency was selected.
- Future cross-role review proposals were sent as informational notes and later confirmed delivered: H1 security/privacy `a23cc871-ee2b-4f9a-8c3c-c6644919f65e`; H2 consistency/SRE `56f422a7-d389-4235-a145-f7bc2ea077e7`; H3 formal/oracle `f87994f6-95dd-4f13-a005-f929b4355712`. These are NOT assignments; no review_result or sign-off exists and no review has started. Existing TaskCtl/custody restrictions and current scopes remain binding.
- Latest helper state: H1 #967 BLOCKED/e3/g1 rev411 (custody A/B/C NONE/UNKNOWN); H2 #f86 BLOCKED/e3/g1 rev437 (trust-root P0-2 OPEN, D1/D2 exceptions); H3 #332 BLOCKED/e1/g1 rev204 in original 17/43 scope. Helper queues returned to zero after note pickup. H2 #334 is report-quality DONE only; external writer/sink/host drain UNKNOWN.
- H0 AWC remains locally consistent but stale (checkpoint rev0, `currentTaskId=null`); a direct checkpoint update was refused due to missing current execution pointer despite assignment history. Canonical TaskCtl #8091 remains IN_PROGRESS under the same H0 owner/current session. No manual projection fabrication or external platform change.
- Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ. #297 is DESIGN ONLY; no product source/config/schema/SQL/DB/tests/build/runtime/service/VM/benchmark/deploy action.

## Current Graph Core / Memory-WMA as-built finding and gate status — 2026-12-05 14:05 MSK

- Parent TaskCtl `AMAI-20261111-8091f46a` remains IN_PROGRESS under the sole H0 architect. The exact History Capture continuation restored the prior H0 role/session; nine old H0 leases were released and targeted H0 lock census returned zero. Existing dirty worktree state was preserved.
- New immutable source-bounded addendum #296: `architecture-renewal/296_WMA_PASSIVE_RETRIEVAL_TOUCH_AND_EVIDENCE_REVISION_SIDE_EFFECT_AS_BUILT_ADDENDUM_20261205.md`, SHA-256 `4a76e14f7ed27996938b1e90e3c1da249bdd5efa754abf95e3124967971d5a37` (248 LF / 25,488 bytes; full readback). ContextPack cache-miss preparation performs durable MemoryCard and MemoryItem touches before pack assembly/persist/delivery/API return. Fast-cache hit bypasses these touches; `persist=false` / `record_delivery=false` do not suppress them. Card `strength` and item `utility_score` affect durable ranking/forgetting.
- MemoryItem touch also advances `object_version` via unconditional UPDATE trigger; `evidence_entity_revision(memory_item)` includes that version and MemoryProvenance revision recursively includes the item. Existing captured EvidenceNodes and dependent task-evidence edges can therefore become stale from passive retrieval without semantic content change. This is a conditional source-static result; no live DB rows/views, runtime incident, frequency or user impact were observed.
- Roadmap §4A requires WMA activation/use/eviction to change only ephemeral dialogue-local metadata; R1–R4 separate retrieval/context/presentation/delivery/ACK from ActualUse and keep legacy reinforcement behind a cutover gate. #296 exposes a direct as-built/design mismatch. H0's candidate direction is read-only passive retrieval and separate neutral analytics; any future durable use effect requires owner-approved exact-version accepted-use receipt, write-time auth/currentness and idempotency. No schema/API selection, adoption or implementation is implied. WMA-TOUCH-01..12 are proposed and NOT RUN.
- Live role states: H1 #967 BLOCKED/e3/g1 rev410 (custody A/B/C NONE/UNKNOWN); H2 #f86 BLOCKED/e3/g1 rev430 (trust-root P0-2 OPEN; D1/D2 exceptions remain); H3 #332 BLOCKED/e1/g1 rev202 in original 17/43 video-methods scope. H2 #334 is DONE for report quality only; external writer/sink fence and host/process/open-FD drain remain UNKNOWN. No helper RESUME, new child assignment or protected access.
- H1's received mailbox telemetry note is a platform recommendation only, not Amai work. The reported historical queue-delay aggregates do not establish current degradation (current queue was empty), and queue-to-first-delivery is not H0 response latency. H0 replied with a scope disposition; no platform code or configuration was touched.
- Gates unchanged: Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ. No product source/config/schema/SQL/DB/test/build/runtime/service/VM/benchmark/deploy action was performed in this continuation. Documentation/evidence status only; no Stage B completion claim.

## Current Graph Core task mutation and gate status — 2026-12-05 13:02 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under role session 8c2304a4-b044-49c6-bb36-5d4e91c77cff. H0 receive-first returned received=false; no new SOS or ordinary message.
- New immutable H0 evidence chain: #290 task-edge source/feed and restore-consumer crosswalk; #291 task-node/event writer atomicity; #292 task-event prior-state CAS/replay; #293 source-fingerprint erratum; #294 integrated DOD/R8/R3/Stage-3 mutation-boundary crosswalk. These are bounded source/design artifacts only, not adopted, implemented, tested or proof-gate approved. Exact hashes and readback evidence are in the Amai workbench journals and architecture-renewal artifacts.
- #295 internal-pattern comparator: existing task-edge CTE offers expected-state CAS + audit in one statement but has no non-ABA revision/payload-digest conflict check and performs a later SELECT; evidence currentness DDL provides FOR SHARE source locks + revision revalidation + audit (Rust helper API cfg(test)); memory_items.object_version is trigger-incremented but its update API lacks expected-version CAS. Reuse these narrow guarantees only; add task-specific revision/idempotency and return exact transition result. #295 SHA-256 53552eaadb1a0fbe662d15516e5cabcc7a3f39d586abac24a1f8a92d2387ad26; design-only.
- **As-built task-node finding:** TaskNodeRecord and TaskNodeInsert expose no task-node revision/version token; task_nodes DDL has no task-node object_version/revision column. TaskEventInsert prior-state fields are optional metadata. create_task_event inserts task_events then applies node state in a separate UPDATE; apply_task_event_to_task_node filters by task_node_id only, not claimed prior state. reparent_task_node reads old parent/role then updates by task_node_id only. create_task_node does not emit a created event. Continuity handoff graph mirroring is best-effort; graph event incompleteness can remain in the shadow projection.
- **Positive paths preserved:** task-edge create/transition CTEs pair row+audit in one statement; legacy task-node mirror promotion has explicit BEGIN/COMMIT/ROLLBACK; legacy mirror reconciliation pairs event insert and node update in one data-modifying CTE. These do not prove all task-node writers are atomic or CAS-protected.
- **Architecture alignment:** DOD R2 §2.3.1 already requires lifecycle update + transition event atomicity, CAS/version fencing and stable idempotency. R8 relation-history CAS is a transferable pattern, but task commitment/dependency control remains ExecCtl-owned. Graph remains a shadow/read model, not a second scheduler or lease authority.
- **H0 recommendation:** future authorized task-graph mutation API should separate state-changing transitions from event-only observations; use a non-ABA expected revision and prior-state CAS; atomically commit node state + lifecycle event + scoped idempotency receipt; make reparent/rollups and memory-link materialization transactional or explicitly retryable/incomplete; decide created-event vs typed staging semantics; resolve task_events append-only trigger vs ON DELETE CASCADE retention.
- **Projection separation:** coherent one-shot canonical SQL restore and 0D-WM-SQL do not require durable 0D-B. Retained cross-request GraphGeneration/cache or asynchronous invalidation requires full 0D-B feed/cursor, commit-group, resource and recovery gates. No CDC/transport dependency is selected.
- **Stage 3 gate refinement proposal:** add adversarial proofs for create+created-event rollback, event/materializer atomicity, stale-prior CAS, duplicate resumed/reopened replay, reparent winner, decision/materialization recovery, task_events retention/cascade, coherent restore cut and ExecCtl fallback. Existing required Stage 3 scripts/tests remain unchanged until an approved gate revision.
- H1 #967 remains BLOCKED/e3/g1 (checkpoint rev408), custody A/B/C operational evidence NONE/UNKNOWN. H2 #f86 remains BLOCKED/e3/g1 (checkpoint rev420; latest canonical bounded wait 274s and follow-up receive returned no event; selectedMode=null and diagnostic repeats stopped after H0 message 931f8235-abf1-47f4-9c45-5d969ecbca4a was delivered). H3 #332 remains BLOCKED/e1/g1 (rev201), original scope preserved. No new helper task, RESUME, unblock, result submission or protected file access occurred.
- Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED; ODD-01..08 OPEN/NOT AUTHORIZED/NOT RUN; Crosswalk R2 D2 201–386 remains PARTIAL/BLOCKED/NOT READ.
- No product source, schema, SQL, database, test, build, runtime, service, VM, benchmark or deployment was changed/run in this continuation. Stage B closure still requires real implementation, executed tests, reproducible build verification and final acceptance—not documentation alone.

## Latest Graph Core research and custody status — 2026-12-03 23:02 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under current role session `63067042-8157-4b5e-94fe-0c3bec3d9e7b`. H0 AWC projection remains checkpoint rev0/currentTaskId=null; this known projection gap is guarded, not force-repaired. No new architect or TaskCtl task was created.
- Mailbox-first processing: no SOS was returned. H1 sent a further §8.1.2 precision note `fc2a3225-fb5e-4a1e-a7ec-7d040c07c076`. It distinguishes an unapproved RNG fallback from the documented Rust `getrandom` 0.4.3 Linux default: the file fallback polls `/dev/random` readiness before `/dev/urandom` and uses exact-fill partial-read/EINTR/EOF handling. The candidate now permits either strict syscall-only mode with fallback disabled/fail-closed, or an explicitly approved dual-backend mode with both branches and the runtime selection reason attested. This is message-only technical feedback, not a #967 review result.
- **Coordination correction:** H0 re-read the canonical TaskCtl details and found the previous candidate review requests misrouted: H1 #967 is the eight-pin counting/tensor security review; H2 #334 is the six-pin tensor/decomposition cost/SRE review; H3 #332 is the ten-pin 17/43 video-methods correction. H1's RNG/WASM notes and H3's message c553 are technical inputs only, not TaskCtl review results or independent sign-offs on this candidate. H1 correction e4b6e320 is delivered and processed; H2 correction a33038ca is delivered; H3 correction a894a50d is delivered, and H3's later withdrawal note 6cd88ee8 explicitly withdrew the misrouted candidate/Paxos review requests. H1/H3 report that the separate ACK endpoint is unavailable; no alternate ACK route was used. The queued H1/H2/H3 candidate review requests are not valid deliverables and must not be counted.
- H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334 is frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; #332 remains blocked behind that custody condition. H1/H2/H3 have not been resumed and no protected paths, lease cleanup, ZERO_LOCK claim, result submission, VM/runtime or helper resume occurred.
- **Candidate design refinement:** H0 independently checked H1's message-only Wasm proposal and added §8.1.4, an optional capability-import/RNG firewall for untrusted offline sampler/oracle workers. It specifies an exact import manifest, no ambient WASI randomness by default, distinct DP and generic runtime RNG capabilities, server-owned executionFence/stream state, non-rollback broker state, and memory/table/instance plus fuel/epoch/host-allocation limits. It records Wasmtime default WASI RNG/clock behavior and resource-limiter caveats. Wasmtime is not selected as an Amai dependency; Wasm is not a replacement for the Rust SoA/segmented-CSR hot path or online WMA.
- **RNG fallback precision:** §8.1.2 now distinguishes strict syscall-only `getrandom_backend="linux_getrandom"` from an approved dual-backend Linux profile. The documented readiness-gated file fallback is not automatically an unapproved source; exact branch, readiness behavior, exact-fill/error semantics and runtime selection must be attested. Added negative controls for forced ENOSYS/EPERM and denied readiness polling.
- Canonical candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `28ef2462f2b82324fb61606b98b3ad62c3ef25a5cffa2f621a5f549935955dde`, 927 lines / 232,233 bytes / mode0600. Frozen snapshot `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_28ef2462.md` is byte-identical. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- Prior-art sources independently checked: W3C WebAssembly Core 3.0 CRD; Wasmtime security/import model, `WasiCtxBuilder` defaults, `ResourceLimiter` and fuel/epoch limitations; WASI Random proposal; Rust `getrandom` WASI/custom-backend and Linux fallback behavior. These establish public API/design constraints only, not an Amai runtime configuration or performance claim.
- Product baseline remains Amai-owned SoA + immutable segmented CSR + ordered delta/tombstones, with direct vector-frontier operations for online WMA. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded. Stage B closure still requires implementation, executed tests, reproducible build verification and final acceptance—not documentation alone.
- **Next decision gate:** preserve all blocked tasks; obtain authoritative #334 global fence/drain/custody evidence before any H1/H2/H3 resume; continue H0's independent candidate-to-target/Graph Core crosswalk only from authorized, unleased inputs; then produce the executable Gate 3 acceptance matrix. Do not count message-only technical notes as formal review or implementation evidence.

## Latest Graph Core research and custody status — 2026-12-03 23:00 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under the current H0 role session. H0 AWC projection remains checkpoint rev0/currentTaskId=null; this known projection gap is guarded, not force-repaired. No new architect or TaskCtl task was created.
- Mailbox-first processing: no SOS was returned. H1 message-only notes on vDSO/fork semantics, VMGenID and Wasm capability isolation were received. Ordinary `fork()` must not be described as a vDSO-state inheritance bypass where Linux `MAP_DROPPABLE` / `WIPEONFORK` applies; warm in-process preinitialized vDSO state after seccomp remains a distinct conditional risk. VMGenID remains a public discontinuity signal, not entropy credit.
- **Coordination correction:** H0 re-read the canonical TaskCtl details and found that the previous candidate §8.1 / §8.2 / §8.4.3–8.4.7 review requests were misrouted to existing tasks whose exact scopes do not authorize this candidate: H1 #967 is the eight-pin counting/tensor security review; H2 #334 is the six-pin tensor/decomposition cost/SRE review; H3 #332 is the ten-pin 17/43 video-methods correction. H1's RNG/WASM notes and H3's message c553 are retained as technical inputs only, not TaskCtl review results or independent sign-offs on this candidate. H0 sent durable routing-correction notes H1 e4b6e320, H2 a33038ca and H3 a894a50d; they were queued at last check, so do not claim delivery until recipients receive them. No task was duplicated, resumed or changed.
- H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334 is frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; #332 remains blocked behind that custody condition. No protected paths, lease cleanup, ZERO_LOCK claim, result submission, VM/runtime or helper resume occurred.
- **New candidate design refinement:** H0 independently checked H1's message-only Wasm proposal and added §8.1.4, an optional capability-import/RNG firewall for untrusted offline sampler/oracle workers. It specifies an exact import manifest, no ambient WASI randomness by default, distinct DP and generic runtime RNG capabilities, server-owned executionFence/stream state, non-rollback broker state, and memory/table/instance plus fuel/epoch/host-allocation limits. It records Wasmtime default WASI RNG/clock behavior and resource-limiter caveats. Wasmtime is not selected as an Amai dependency; Wasm is not a replacement for the Rust SoA/segmented-CSR hot path or online WMA. Cross-role review remains pending because existing task scopes are blocked/mismatched.
- Canonical candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `9f9a084a87191386ddacac6833fe9c614b66ccbeaa5c67faccf03591cbce7c82`, 927 lines / 231,186 bytes / mode0600. Frozen snapshot `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_9f9a084a.md` is byte-identical. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- Prior-art sources independently checked: W3C WebAssembly Core 3.0 CRD; Wasmtime security/import model, `WasiCtxBuilder` defaults, `ResourceLimiter` and fuel/epoch limitations; WASI Random proposal; Rust `getrandom` WASI/custom-backend behavior. These establish public API/design constraints only, not an Amai runtime configuration or performance claim.
- Product baseline remains Amai-owned SoA + immutable segmented CSR + ordered delta/tombstones, with direct vector-frontier operations for online WMA. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded. Stage B closure still requires implementation, executed tests, reproducible build verification and final acceptance—not documentation alone.
- **Next decision gate:** correct the three queued routing notices and keep all blocked tasks fenced; continue H0's independent candidate-to-target/Graph Core crosswalk only from authorized, unleased inputs; then produce the executable Gate 3 acceptance matrix. Do not resume #967/#334/#332 or touch #334-protected paths without an authoritative global fence/drain receipt and explicit same-task H0 decision.

## Latest Graph Core research and custody status — 2026-12-03 22:54 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under current H0 role session. H0 AWC projection remains checkpoint rev0/currentTaskId=null; this known projection gap is guarded, not force-repaired. No new architect or TaskCtl task was created.
- H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334 is frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; no protected paths, lease cleanup, ZERO_LOCK claim, result submission or helper resume occurred. Agent workspace paths are unstable; independent review uses exact message excerpts only.
- **DP/security assurance:** trusted broker/capability mediation prevents direct worker protected-source or raw OS-RNG access; every read/draw validates server-authoritative executionFence. RNG draw counter is durably reserved/advanced before bytes release and non-rollback across VM snapshot/clone. Pre-execution `DPChargeCommitReceipt` records the conservative debit; post-seal `DPChargeResultBindingReceipt` references the original debit and binds DP event to immutable result digest; no second debit. `INTERNAL_ADDRESSABLE` requires both plus the DP event. RuntimeBuildAttestation proves artifact identity, not semantic equivalence to the Lean theorem; absent a verified translation/refinement bridge, implementation remains an explicit trusted-computing-base assumption. SampCert proof remains conditional on abstract uniform-byte primitive.
- **Native RNG isolation:** H1 vDSO review establishes that with CONFIG_VDSO_GETRANDOM, exported `__vdso_getrandom` and libc HAVE_GETRANDOM_VSYSCALL, warm per-thread vDSO state can generate bytes in user mode after seccomp blocks SYS_getrandom. Syscall-only seccomp is not sufficient. Candidate requires no worker access to libc/vDSO/direct symbol/inherited state or pre-opened device FDs; binds kernel config/architecture/libc/launch order; broker-only/WASM with no RNG import is preferred.
- **VM restore continuity:** H1 VMGenID review establishes that VMGenID is a public uniqueness/discontinuity signal, not entropy credit. Where deployed, bind CONFIG_VMGENID, driver/device/notification, hypervisor/firmware contract and expected restore/clone behavior. On restore/clone, verify ID change, guest notification, CRNG reseed/generation advance and broker invalidation before any draw; otherwise continuity UNKNOWN. Do not require ID change for pause/resume/lossless live migration when provider contract says unchanged; do not infer an ordinary fork inheritance flaw where MAP_DROPPABLE/WIPEONFORK applies. No Amai VM/provider exposure is claimed.
- **Exact arithmetic/sparse support:** H2 §8.3 and H3 §8.2 reviews were against older 81ed excerpts. H0 integrated H2's signed-width/q_max/rational-encoding/pre-pass admission/empty-Δ/polymatroid corrections and H3's aggregate-modulus/G_j/M_j/residue-integrity-vs-computation/FLINT input/field-vs-ring clarifications into later candidate revisions. The current expanded sections are not byte-identical to those reviewed excerpts; post-correction confirmation is pending.
- **Resource/enforcement:** H2 reviewed the older 81ed §8.4.1–8.4.2 excerpt and its corrections were integrated into later revisions: hierarchical CPU/memory/swap counters, zswap/swapcached overlap, io.max burst UNKNOWN, kernel/mount/controller/device inventory, HugeTLB mount option and participant crash-after-install idempotent reconciliation. Current text is not byte-identical to the reviewed excerpt; post-correction verification is pending. H2 has not yet audited §8.4.3–8.4.7.
- **Paxos/2PC:** durable 2PC baseline retained; participant crash recovery after install-before-receipt is idempotent and fenced. Paxos Commit remains a conditional liveness option, not adopted; current Amai decision authority remains UNKNOWN.
- Canonical candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `b4136e03aea4b6762f46d11979c22e9f730d5ed06145d97ba772cbcf12fbe313`, 898 lines / 223,044 bytes / mode0600. Frozen snapshot `/home/art/amai-workbench/notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_b4136e03.md` is byte-identical. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- H1 current §8.1 post-correction review, H2 §8.3 and §8.4.1–8.4.2 post-correction verification, H2 §8.4.3–8.4.7 review and H3 current §8.2 post-correction verification/§8.4.6 review remain pending exact message-excerpt delivery/results. Earlier H2/H3 excerpts were pre-correction; current snapshot b4136e03 is the review target. Do not count reviews started until all required excerpts are delivered and a result is returned.
- Product baseline remains Amai-owned SoA + immutable segmented CSR + ordered delta/tombstones, with direct vector-frontier operations for online WMA. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded. Stage B closure still requires implementation, tests, reproducible build verification and final acceptance—not documentation alone.
- **Next decision gate:** complete the remaining H1/H2/H3 message-only post-audits, then crosswalk the candidate against pinned target requirements and existing Graph Core design; separate theorem obligations, runtime enforcement receipts and observed-only metrics; produce an executable Gate 3 acceptance matrix. Do not start Stage B until Gate 3 and custody gates are genuinely closed.

## Latest Graph Core research and custody status — 2026-12-03 22:44 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under current session `cd624937-0cac-4533-a22f-0f0023159d9b`. H0 AWC projection remains checkpoint rev0/currentTaskId=null; this known projection gap is guarded, not force-repaired. No new architect or TaskCtl task was created.
- H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334 is frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; no protected paths, lease cleanup, ZERO_LOCK claim, result submission or helper resume occurred. Agent workspace paths are unstable; independent review uses exact message excerpts only.
- **DP/security assurance:** trusted broker/capability mediation prevents direct worker protected-source or raw OS-RNG access; every read/draw validates server-authoritative executionFence. RNG draw counter is durably reserved/advanced before bytes release and non-rollback across VM snapshot/clone. Pre-execution `DPChargeCommitReceipt` records the conservative debit; post-seal `DPChargeResultBindingReceipt` references the original debit and binds DP event to immutable result digest; no second debit. `INTERNAL_ADDRESSABLE` requires both plus the DP event. RuntimeBuildAttestation proves artifact identity, not semantic equivalence to the Lean theorem; absent a verified translation/refinement bridge, implementation remains an explicit trusted-computing-base assumption. SampCert proof remains conditional on abstract uniform-byte primitive.
- **RNG build identity correction:** H1 note `e2339a11-bc71-4da6-bc07-7ccdce46ef91` establishes that getrandom 0.4.3's `getrandom_backend` selector is a rustc cfg, not a Cargo feature. RandomnessProfile/RuntimeBuildAttestation now bind Cargo.lock and Cargo feature graph separately from rustc target cfg, RUSTFLAGS, target-specific `.cargo/config.toml`, build environment, runtime probe/effective backend and test-only cfg selectors. No Amai build/config was read or changed.
- **Exact arithmetic/sparse support:** H2 §8.3 and H3 §8.2 reviews were against older 81ed excerpts. H0 integrated H2's signed-width/q_max/rational-encoding/pre-pass admission/empty-Δ/polymatroid corrections and H3's aggregate-modulus/G_j/M_j/residue-integrity-vs-computation/FLINT input/field-vs-ring clarifications into later candidate revisions. The current expanded sections are not byte-identical to those reviewed excerpts; post-correction confirmation is pending.
- **Resource/enforcement:** H2 reviewed the older 81ed §8.4.1–8.4.2 excerpt and its corrections were integrated into later revisions: hierarchical CPU/memory/swap counters, zswap/swapcached overlap, io.max burst UNKNOWN, kernel/mount/controller/device inventory, HugeTLB mount option and participant crash-after-install idempotent reconciliation. Current text is not byte-identical to the reviewed excerpt; post-correction verification is pending. H2 has not yet audited §8.4.3–8.4.7.
- **Paxos/2PC:** durable 2PC baseline retained; participant crash recovery after install-before-receipt is idempotent and fenced. Paxos Commit remains a conditional liveness option, not adopted; current Amai decision authority remains UNKNOWN.
- Canonical candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `324db156fb13def5b924f673ddd4ee3742d2704ab4eb3bab62f300954b87a1d2`, 898 lines / 218,659 bytes / mode0600. Frozen snapshot `/home/art/amai-workbench/notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_324db156.md` is byte-identical. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- H1 current §8.1 post-correction review, H2 §8.3/§8.4.1–8.4.2 post-correction verification, H2 §8.4.3–8.4.7 review and H3 current §8.2 post-correction verification are pending exact message-excerpt delivery/results. H3's earlier §8.4.3–8.4.5 excerpt remains unchanged in current candidate; H3 §8.4.6/Paxos excerpt still pending. Do not count reviews started until all required excerpts are delivered and a result is returned.
- Product baseline remains Amai-owned SoA + immutable segmented CSR + ordered delta/tombstones, with direct vector-frontier operations for online WMA. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded. Stage B closure still requires implementation, tests, reproducible build verification and final acceptance—not documentation alone.
- **Next decision gate:** complete the remaining H1/H2/H3 message-only post-audits, then crosswalk the candidate against pinned target requirements and existing Graph Core design; separate theorem obligations, runtime enforcement receipts and observed-only metrics; produce an executable Gate 3 acceptance matrix. Do not start Stage B until Gate 3 and custody gates are genuinely closed.

## Latest Graph Core research and custody status — 2026-12-03 22:38 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under current session `cd624937-0cac-4533-a22f-0f0023159d9b`. H0 AWC projection remains checkpoint rev0/currentTaskId=null; this known projection gap is guarded, not force-repaired. No new architect or TaskCtl task was created.
- H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334 is frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; no protected paths, lease cleanup, ZERO_LOCK claim, result submission or helper resume occurred. Agent workspace paths are unstable; independent review uses exact message excerpts only.
- **DP/security assurance:** trusted broker/capability mediation prevents direct worker protected-source or raw OS-RNG access; every read/draw validates server-authoritative executionFence. RNG draw counter is durably reserved/advanced before bytes release and non-rollback across VM snapshot/clone. Pre-execution `DPChargeCommitReceipt` records the conservative debit; post-seal `DPChargeResultBindingReceipt` references the original debit and binds DP event to immutable result digest; no second debit. `INTERNAL_ADDRESSABLE` requires both plus the DP event. RuntimeBuildAttestation proves artifact identity, not semantic equivalence to the Lean theorem; absent a verified translation/refinement bridge, implementation remains an explicit trusted-computing-base assumption. SampCert proof remains conditional on abstract uniform-byte primitive.
- **Exact arithmetic/sparse support:** H2 reviewed the §8.3 excerpt from 81ed, confirmed the AGM/matrix core and identified corrections; H0 integrated them into later 2d4e/847e revisions. The current §8.3 is not byte-identical to the reviewed excerpt; post-correction confirmation is pending. Integrated items: signed storage p+1 vs magnitude exponent; q_max=0; separate rational numerator/denominator encoding bounds; plan-specific pre-pass admission bound for scan/product contributions/output/transient workspace or bounded in-flight streaming; local empty S_e(o) vs global Δ_e=0; empty output domain; Wang–Tao polymatroid mode limited to acyclic degree constraints. H3 reviewed the old 81ed §8.2 excerpt, identified F1–F5 and no fatal theorem error; H0 integrated those clarifications into expanded 2d4e/847e text. The current §8.2 is not byte-identical to the reviewed excerpt; post-correction confirmation is pending. No FLINT dependency selected.
- **Resource/enforcement:** H2 reviewed the §8.4.1–8.4.2 excerpt from 81ed and identified corrections; H0 integrated them into 847e. The current text is not byte-identical to the reviewed excerpt; post-correction verification is pending. Integrated items: CPU cumulative usage counters are hierarchical while CFS bandwidth counters are not; parent/child memory and swap counters must not be summed; swap-entry vs zswap physical/logical accounting and swapcached overlap are explicit; io.max has no invented universal burst bound; exact kernel/config/mount/controller/device inventory is bound; participant crash after external install but before durable ENFORCEMENT_INSTALLED requires exact readback/idempotent reapply, never inferred ABORT or release. H2 has not yet audited §8.4.3–8.4.7.
- **Paxos/2PC:** durable 2PC baseline retained; participant crash recovery after install-before-receipt is idempotent and fenced. Paxos Commit remains a conditional liveness option, not adopted; current Amai decision authority remains UNKNOWN.
- Canonical candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `847e064afec77ffe299223934ae8ce8b3dccf04af54e9c4466d2bd8e8cf046ae`, 898 lines / 216,410 bytes / mode0600. Frozen snapshot `/home/art/amai-workbench/notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_847e064a.md` is byte-identical. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- H1 current §8.1 post-correction review, H2 §8.3 and §8.4.1–8.4.2 post-correction verification, H2 §8.4.3–8.4.7 review and H3 current §8.2 post-correction verification remain pending exact excerpt delivery/results. H3's 81ed review was message-only and did not verify snapshot hash; its F1–F5 corrections were integrated into later revisions, so the current expanded §8.2 is not byte-identical to the reviewed excerpt. Do not count reviews started until all required excerpts are delivered and a result is returned.
- Product baseline remains Amai-owned SoA + immutable segmented CSR + ordered delta/tombstones, with direct vector-frontier operations for online WMA. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded. Stage B closure still requires implementation, tests, reproducible build verification and final acceptance—not documentation alone.
- **Next decision gate:** complete the remaining H1/H2/H3 message-only post-audits, then crosswalk the candidate against pinned target requirements and existing Graph Core design; separate theorem obligations, runtime enforcement receipts and observed-only metrics; produce an executable Gate 3 acceptance matrix. Do not start Stage B until Gate 3 and custody gates are genuinely closed.

## Latest Graph Core research and custody status — 2026-12-03 22:33 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under current session `cd624937-0cac-4533-a22f-0f0023159d9b`. H0 AWC projection remains checkpoint rev0/currentTaskId=null; this known projection gap is guarded, not force-repaired. No new architect or TaskCtl task was created.
- H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334 is frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; no protected paths, lease cleanup, ZERO_LOCK claim, result submission or helper resume occurred. Agent workspace paths proved unstable; independent reviews are now supplied as exact message excerpts rather than filesystem access.
- **DP/security assurance:** executionFence is enforced at trusted source/RNG/result sinks; workers must not possess direct protected-source or raw OS-RNG access, and every read/draw goes through a trusted broker/capability adapter checking the server-authoritative fence. RNG draw counter is durably advanced/reserved before bytes release and must be non-rollback across VM snapshot/clone. Pre-execution `DPChargeCommitReceipt` records the conservative debit; post-seal `DPChargeResultBindingReceipt` references that debit and binds the DP event to the immutable result digest; no second debit. `INTERNAL_ADDRESSABLE` requires both plus the DP event. RuntimeBuildAttestation proves artifact identity, not semantic equivalence to the Lean theorem; absent a verified translation/refinement bridge, implementation remains an explicit trusted-computing-base assumption. SampCert's proof is conditional on abstract uniform-byte primitive; no AWS production defect or SampCert/OpenDP dependency is alleged/selected.
- **Exact arithmetic/sparse support:** integer CRT and rational reconstruction remain separate strict-bound contracts with exact residue completeness. The optional support modes remain SYMBOLIC_STRUCTURAL_CANDIDATE, DEGREE_ENVELOPE, DENSE_FALLBACK and HYPERGRAPH_AGM_WITNESS_BOUND. The tensor AGM bound fixes output tuple first and covers only internal variables I. H2 §8.3 review PASSed the AGM/matrix core; integrated corrections distinguish magnitude exponent from signed storage width (p+1 two's-complement bits), define q_max=0, require separate rational numerator/denominator encoding bounds, require a plan-specific pre-pass bound for scan/product contributions/output/transient workspace or bounded in-flight streaming, distinguish local empty S_e(o) from global Δ_e=0, define empty output domain, and restrict Wang–Tao polymatroid claims to acyclic degree constraints. Witness multiplicity is not output fill-in or memory; no FLINT/GraphBLAS dependency or backend selected.
- **Resource/enforcement:** resource dimensions remain typed (STOCK, CONCURRENCY, RATE, CUMULATIVE_BUDGET, PLACEMENT/AFFINITY, DEADLINE/SLO); physical backing, per-scope incidence, logical holders/fairness and memcg ownership are separate. Linux HugeTLB/swap/zswap and CPU scheduler contracts remain distinct. CUDA separates ALLOC_REUSABLE from FREE_HOST_OBSERVED, POOL_TRIM_ATTEMPTED and POOL_PHYSICAL_RELEASE_CONFIRMED; physical OS release requires host-observed completion, trim and a positive same-pool ReservedMemCurrent delta. IPC importer/exporter event ordering and non-revocable pool access remain explicit.
- **Paxos/2PC:** current Amai decision authority remains UNKNOWN; durable 2PC baseline retained; Paxos Commit remains a conditional liveness option, not adopted.
- Canonical candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `2d4ed1c540a618fa5e248c3cdd6ce329eb6d4ed0c52638b4c929646cb4606b0c`, 884 lines / 208,256 bytes / mode0600. Frozen snapshot `/home/art/amai-workbench/notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_2d4ed1c5.md` is byte-identical. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- H1's current-snapshot review is incomplete; H2 reviewed §8.3 only and §8.4.1–8.4.7 remains pending; H3's current-snapshot review is incomplete. Exact message excerpts are being delivered because cross-workspace file access is unstable. Do not count a review started until the full required excerpt set is delivered and a result is returned.
- Product baseline remains Amai-owned SoA + immutable segmented CSR + ordered delta/tombstones, with direct vector-frontier operations for online WMA. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded. Stage B closure still requires implementation, tests, reproducible build verification and final acceptance—not documentation alone.
- **Next decision gate:** complete the H2 resource and H3/H1 independent message-only post-audits, then crosswalk the candidate against pinned target requirements and existing Graph Core design; separate theorem obligations, runtime enforcement receipts and observed-only metrics; produce an executable Gate 3 acceptance matrix. Do not start Stage B until Gate 3 and custody gates are genuinely closed.

## Latest Graph Core research and custody status — 2026-12-03 22:16 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS under session `cd624937-0cac-4533-a22f-0f0023159d9b`. The H0 AWC projection remains rev0/currentTaskId=null; this known projection gap is preserved, not force-repaired. No new architect or TaskCtl task was created.
- H1 #967, H2 #334 and H3 #332 remain BLOCKED. H2 #334 remains frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; H1/H3 cannot resume until the shared-pin release sequence, H0 exact ZERO_LOCK and explicit same-task H0 RESUME. No protected paths, lease cleanup, ZERO_LOCK claim, result submission or helper resume occurred.
- **AGM support bound:** H3 formal review confirms the fractional-edge-cover inequality only under set-relational semantics, complete internal-variable coverage, correct factor occurrences/scopes and exact/proven conservative conditional relation-size bounds. Free/broadcast internal variables require finite domain relations; raw COO bag duplicates require coalescing or a multiplicity extension `q_bag(o) ≤ q_set(o) · Π_e μ_e,max`. The bound is per-output witness multiplicity, not output fill-in, total witnesses, peak memory or execution cost. It is an optional proof mode only for genuine factor-hypergraph joins, not generic Graph Core traversal or online WMA.
- **Sampler/RNG assurance:** SampCert's Lean proof is conditional on an abstract ideal uniform-byte primitive. H1's RandomnessProfile separates that mathematical premise from OS CSPRNG computational assumptions; bind OS/provider, kernel/build, adapter/backend/features, exact-fill/error/reseed/health/fork/clone semantics and assurance class. NIST SP 800-90A/90B/90C validation must be evidenced by the exact construction/certificate; Linux/Rust public-source profiles do not identify Amai's actual deployed runtime or prove iid bytes. Any computational-DP bridge requires an explicit RNG distinguishing-advantage reduction and composition; do not silently fold it into ε,δ.
- **CUDA release contract:** H2/H3 confirm same-stream/event-dependent/driver-managed ordering can establish allocator reuse without universal host sync. Physical OS-release is stronger: host-observe the complete consumer/importer dependency chain, trim, and credit only a positive same-pool `ReservedMemCurrent` delta. Bind reuse policy flags, pool/device/driver generation, all IPC holders and non-stream consumers; IPC pool trim OS-return is UNSUPPORTED under the documented profile, and `cudaMemPoolSetAccess` device access is pool-wide/non-revocable.
- **Paxos/2PC:** H0 classified current Amai decision authority as UNKNOWN; the candidate is proposed design, not verified product behavior. Retain the current durable-2PC baseline; no Paxos layer is adopted.
- H0 candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `df21b6a35d874c9ac1306ab489deabb3a711a677d4c5ddde9b6fd24759ead167`, 864 lines / 197,380 bytes / mode0600. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- Product baseline remains Amai-owned SoA + immutable segmented CSR + ordered delta/tombstones, with direct vector-frontier operations for online WMA. No tensor backend/dependency is selected. Graph Core + Memory/WMA remain P0.
- Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded. Stage B closure still requires implementation, tests, reproducible build verification and final acceptance—not documentation alone.
- **Next decision gate:** crosswalk the candidate against the pinned target requirements and existing Graph Core design; separate theorem obligations, runtime enforcement receipts and observed-only metrics; produce an executable Gate 3 acceptance matrix. Do not start Stage B until Gate 3 and custody gates are genuinely closed.

## Latest Graph Core research and custody status — 2026-12-03 22:10 MSK

- H0 remains the single Amai architect on parent TaskCtl #8091 IN_PROGRESS. Current H0 session is `cd624937-0cac-4533-a22f-0f0023159d9b`. AWC reports checkpoint revision 0, currentTaskId=null and taskState=not_integrated while parentGoal remains active; this known projection gap is preserved and must not be force-repaired. No new architect or TaskCtl task was created.
- Mailbox-first processing completed after H0 reattachment; no SOS was returned. H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334 is still frozen with seven expired/unreleased lease records and no authoritative global writer-fence/drain receipt; #332 remains blocked behind that custody condition. No protected paths, lease cleanup, ZERO_LOCK claim, result submission or helper resume occurred. One transient mailbox-lock timeout was resolved by reattaching the same H0 role/session; no second architect was created.
- H0 candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `3de5f534ca902e2b32e75a27778028f1af43a7b1702c9dbf59a765be4cd2ec6b`, 838 lines / 186,883 bytes / mode0600. It remains DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. No Amai source, test, build, Lean proof, solver, benchmark, dependency, DB, runtime, VM or deployment action was performed.
- **DP/security assurance:** retain sink-enforced executionFence at protected-source reader, RNG provider and result writer; immutable source snapshot; conservative accountant debit before protected read/draw; linked DP-event and accountant receipts before gateway-only INTERNAL_ADDRESSABLE; no resampling after RNG-state loss. Add separate SamplerAttestation, DomainContract, VerifiedSamplerCore (including axiom audit), RandomnessPrimitiveContract and RuntimeBuildAttestation. SampCert's Lean proof is conditional on abstract uniform-byte primitive; it does not prove the deployed entropy adapter/build. FFI demo/read and legacy test-harness caveats are not evidence of an AWS production defect; no SampCert/OpenDP dependency selected.
- **Exact arithmetic/sparse support:** integer CRT and rational reconstruction remain separate strict-bound contracts with exact residue completeness. Optional support modes are SYMBOLIC_STRUCTURAL_CANDIDATE, DEGREE_ENVELOPE, DENSE_FALLBACK and HYPERGRAPH_AGM_WITNESS_BOUND. The tensor AGM bound fixes output tuple first and covers only internal variables I; exact projected degree evidence and charged preprocessing are mandatory. Witness multiplicity is not output fill-in or memory. Matrix q_max is a special case; Boolean/tropical/min-plus/modular algebras need their own abstractions. No FLINT/GraphBLAS dependency or backend selected.
- **Resource/enforcement:** resource dimensions are typed as STOCK, CONCURRENCY, RATE, CUMULATIVE_BUDGET, PLACEMENT/AFFINITY and DEADLINE/SLO; generic stock arithmetic is not universal. Keep physical backing, per-scope incidence, logical holders/fairness and memcg charge ownership separate. Linux HugeTLB, swap/zswap and CPU scheduler-class/IRQ/SMT/housekeeping have distinct evidence contracts. CUDA now separates ALLOC_REUSABLE (same-stream/event/driver dependency proof), FREE_HOST_OBSERVED, POOL_TRIM_ATTEMPTED and POOL_PHYSICAL_RELEASE_CONFIRMED; physical OS release requires host-observed completion and a positive same-pool ReservedMemCurrent delta. IPC importer/exporter event ordering and non-revocable pool access remain in the holder graph. Participant receipts bind host/cgroup/device incarnation and monotone manager generation; reboot/reset requires resource-specific reacquisition and fresh readback before RESOURCE_READY/launch.
- **2PC/Paxos:** durable COMMIT/ABORT remains separate from participant enforcement/readback. Paxos Commit is only a conditional coordinator-liveness option if participant votes are not durably recoverable by a replacement leader; current Amai decision authority is unclassified, so no additional consensus layer is adopted.
- Product state is unchanged: direct SoA + immutable segmented CSR + ordered delta/tombstones remains synchronous baseline. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C excluded.
- **Next decision gate:** crosswalk the candidate against the pinned target requirements and existing Graph Core design; separate theorem obligations, runtime enforcement receipts and observed-only metrics; produce an executable Gate 3 acceptance matrix with exact source/test/build evidence. Do not start Stage B implementation until Gate 3 prerequisites and custody gates are genuinely closed. Stage B closure still requires implementation, tests, reproducible build verification and final acceptance—not documentation alone.

## Latest Graph Core research and custody status — 2026-12-03 20:44 MSK

- H0 parent TaskCtl #8091 remains IN_PROGRESS. Canonical helper tasks: H1 #967 BLOCKED/AWC rev210; H2 #334 BLOCKED/AWC rev197; H3 #332 BLOCKED/AWC rev134. H0 AWC rev0/no execution pointer remains guarded; no force repair.
- #334 artifact remains present/frozen/H0-fingerprint-verified. Seven lease records expired and remain unreleased; H2 confirms no authoritative global writer-fence/drain API or receipt. No cleanup, ZERO_LOCK claim, result submission, host kill/reboot or H3/H1 resume.
- Egress model: PREPARED payload/outbox is revocable and cannot send; PERMIT_ISSUED binds exact final payload; EGRESS_COMMITTED is one strongly consistent transaction/CAS shared by all gateways that validates current ACL/policy/revocation + exact claims + gateway proof-of-possession/shared replay state, consumes permit, commits typed ledger and changes outbox to DISPATCH_INTENT. Then CLAIMED/SEND_STARTED/GATEWAY_ACCEPTED/RECIPIENT_ACKED. Revocation before commit wins; after commit cannot recall. Gateway acceptance != recipient ACK != viewed; ambiguous result is DELIVERY_UNKNOWN.
- Exact outputs use DisclosurePolicyLedger (authorization/abuse/query-composition policy, not DP). DPPrivacyAccountant is only for formally proved DP output classes with adjacency/sensitivity/mechanism/composition. Optional MechanismRelease preserves one immutable randomized output; retries replay exact payload and do not resample. Exact-count output does not silently use DP.
- Budget is reserved before permit issue and committed at EGRESS_COMMITTED. Release only with durable proof of pre-commit cancellation/revocation; DELIVERY_UNKNOWN or post-commit uncertainty holds budget. QueryFamily derives from canonical protected dataset/source cut + semantic class + lineage across sessions/principals; caller IDs/aliases cannot reset. Cache hits remain disclosures; denials hide budget/membership/zero-nonzero.
- Private cache must authorize exact source cut/output class before every observable probe; key includes tenant/project/namespace, subject or verified ACL-equivalence, ACL/policy epoch and source snapshot. Same-tenant different-ACL users require separate/ACL-equivalent scope; HMAC alone does not remove timing/residency/resource channels.
- H3 proved the 0/1 per-subnetwork coefficient bound under exact finite domains, disjoint factor partition, distinct global variable identity/COPY semantics, fixed boundary and natural-number sum-product. q internal Boolean indices have maximum 2^q and require q+1 unsigned bits. This is a coefficient bound, not count-preservation proof.
- H2 typed abstract interpreter: per-node typed transfer trace across Boolean, N, Z, Q, modular+CRT interval and min/count/tropical; support/nnz/fill-in/conversion memory. H2 SRE says static proof is not physical enforcement: hard bounds require global reservation + synchronous trusted allocator/arithmetic broker before mutation/allocation + independent privileged observation; unmediated paths UNKNOWN; bound breach fail-stop and BoundBreachReceipt.
- H3 source erratum remains: generic Boolean H-minor-free bound (Theorems1.1/3.2); Boolean-symmetric adder planar/finite-element bounds (Theorems3.3/3.4); H-minor-free finite-function CP bound under exact rank R (Theorems1.3/3.7). Intro Theorem1.2 is internally mis-scoped; no H-minor-free adder/Cr improvement; intended correction UNKNOWN. Separate OpenAI #k-CNF source erratum: official manuscript Theorem1.1 is sharper than current Lean formalization (extra loglog factor); fixed-k SETH consequences do not imply OVC/unrestricted-width CNF. No Lean build or theorem checking was run.
- H0 candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `57169ae8c13160975041b65271a95e1e00a93374d331d9bc7a0f5360b7b8838e`, 457L/71,368B/mode0600. Includes MDC/SEC/PC/AR/ER, optional BPC, typed abstract interpreter, optional MechanismRelease, sender-constrained DisclosurePermit, EgressAttempt/Outbox and post-egress DisclosureReceipt. DERIVED / OFFLINE TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED; no Amai instance passes.
- H1 ledger/sender-constraint, H2 runtime-enforcement and H3 permit/count reviews received/ACKed. H1/H2 reconciliation requests and H3 typed-interpreter formal review pending. No local paths, leases, TaskCtl state changes, code, tests, solver, VM, DB or runtime access.
- Crypto suite/key lifecycle, canonical parser/limits, physical cache observables/error normalization, audit retention/deletion, receiver idempotency/ACK semantics, gateway trust registry, policy/outbox serializable boundary, query-family canonicalizer, formal DP accountant and actual runtime enforcement remain UNKNOWN.
- Product source/runtime unchanged. SoA/segmented CSR remains operational baseline. Stage B implementation NOT STARTED; Gate 3 NO-GO; POC-1 PRE-EXECUTION HOLD; Stage C excluded.

## Historical Graph Core coordination and security status — 2026-12-03 (earlier H0 snapshot)

- H0 remains sole architect on parent TaskCtl #8091 IN_PROGRESS. Graph Core + Memory/WMA is the primary Amai workline. Product runtime/code state remains unchanged; existing dirty files are preserved.
- H1 CVE security revalidation TaskCtl #f20 (AMAI-20261203-f20d5c75) is IN_PROGRESS under H1's own session. AWC assignment 825859ff-41d0-4527-b4ff-cd7265b7f00a, executorGeneration=1, assignmentEpoch=3; checkpoint rev94. Seven exact leases (six READ inputs + sole #297 output WRITE) are currently visible. Checkpoint has not yet been CAS-updated after TaskCtl claim/lease acquisition; H0 requested same-ID reconciliation (2a320449-645a-48c1-abe0-d2d06fa78030) before any PRE/body read. Sole output: architecture-renewal/h1/297_H1_CVE_2026_103484_PGVECTOR_IVFFLAT_REACHABILITY_SECURITY_REVIEW_20261203.md. Do not count source reads as performed until checkpoint/lease evidence confirms them.
- H0 bounded read-only triage of the sole local Compose PostgreSQL runtime found the instance NOT EXPOSED to CVE-2026-103484 at observation time: postgres:16 / PostgreSQL 16.14 / linux-amd64; six DBs contain no available/installed pgvector, vector control file/type/opclass, IVFFlat AM/index or vector columns. The app/indexer principals do, however, have TEMP via PUBLIC in all six DBs; this is a latent path to re-evaluate if pgvector is ever introduced. They have no DB CREATE, application-schema CREATE, table ownership/owner-role membership or admin membership. Do not revoke TEMP now without a separate product decision. H0 evidence: notes/research/CVE-2026-103484_PGVECTOR_IVFFLAT_REACHABILITY_TRIAGE_20261203.md, SHA 90461c40719166de661d3f77e8613fe87f4193e423c375db782255b029d6cb2b; H1 #297 must independently review it and incorporate the TEMP nuance before closing the security SOS. CVE-2026-18022 (32-bit pgvector <=0.8.5, fixed 0.8.6) is distinct from CVE-2026-103484 (pgvector <0.8.7, fixed 0.8.7); future pgvector enablement floor is >=0.8.7 or a verified vendor backport covering both.
- H2 input-pin manifest guard task #82 (AMAI-20261203-82ee7fe0) is IN_PROGRESS under H2's own session. AWC assignment f20478ea-8c11-4b38-abea-aeb283ca369e, executorGeneration=1, assignmentEpoch=3; checkpoint rev93. Eight exact leases (seven READ + sole #296 output WRITE) are currently visible. Checkpoint is not yet CAS-updated after TaskCtl claim/lease acquisition; H0 requested same-ID reconciliation (b33908d2-b05f-436b-8d20-da9c606697fb) before PRE/content reads. Sole output: architecture-renewal/h2/296_H2_INPUT_PIN_MANIFEST_GUARD_DESIGN_20261203.md. Design only; no tooling/source/tests/DB changes.
- H2 prior report #291 is TaskCtl DONE and AWC result formally ACCEPTED by H0 for report quality only. Three P1 findings remain OPEN: effective ACL/revocation-writer and egress-sink census; principal-bound admission before roots/frontiers/evidence/caps; sink-side per-chunk fencing and crash/lost-ACK recovery. No SRE sign-off, backend adoption or implementation authority.
- H3 LIAF R8 task #8955 remains TaskCtl IN_PROGRESS but is under integrity HOLD. AWC checkpoint rev40 claims completed #292 output SHA cb848de9ff7e4d632fe71a6980dc4f7d1e17a796aa9e78bed317fcee92d4c9a1 (65,196B/615L), while the same path/inode113139836 was subsequently observed at SHA 793dc8886663221cd437ff221db3115ceb9027d98fa04b2dc02e4f4441c45a7e (71,476B/755L), then c0012f96d8045331e6f26f8dcd760dae8450f8094805dabb1b95f6688e55941c (75,250B/773L) after H0 HOLD. Writer of the post-HOLD mutation is UNKNOWN. No H3/R8 target leases or review_result; H0 has not read/accepted/replaced the output. Only one of the role's aggregate two active connections has confirmed the HOLD; second receipt is UNVERIFIABLE. Do not touch #292 until all H3 connections are zero and content provenance/stability is resolved. Neither body is canonical/accepted; no recovery task has been created.
- #280/#282/#283/#289 remain design-only/non-normative/not-adopted/not-tested. The five graph authority domains remain separate; PostgreSQL truth and derived projections do not create ACL/provenance/TaskCtl authority/disclosure. Graph Core implementation is still absent in the audited target path; the bounded as-built gap evidence is recorded separately.
- Gate 3 NO-GO; Stage B implementation NOT STARTED/not authorized; Stage C excluded; POC-1 PRE-EXECUTION HOLD. No product code, schema, DDL, database, test, build, benchmark, host, VM or runtime changes were made in this continuation.

## Historical Graph Core coordination and design status — 2026-12-03 06:35 MSK

- H0 parent #8091 remains IN_PROGRESS; Graph Core + Memory/WMA remains the primary Amai workline. Product source/runtime state is unchanged.
- H1 LIAF R7 security review TaskCtl #0fc9a013 is IN_PROGRESS, H1 checkpoint rev90. Exact immutable R7/R5/R6/H0/H1 source inputs (5 READ) and sole nested report output /h1/292 are leased; all PRE hashes/bytes/lines match. No source body read yet.
- H2 PostgreSQL authz/disclosure SRE review #44b47c1e is IN_PROGRESS, H2 checkpoint rev90. Exact #289/#284/#280/#283/two PostgreSQL sources (6 READ) plus sole #291 output are leased; all PRE hashes/bytes/lines match. No source body read yet.
- H3 LIAF R8 integrator #8955ed35 remains BLOCKED before PRE/read on four shared R7 inputs held by H1. H3 owns zero partial leases and has read no input metadata/body. H1 output path architecture-renewal/h1/292_H1_GRAPH_CORE_LIAF_R7_SECURITY_PRIVACY_CROSS_REVIEW_20261203.md differs from H3 root output architecture-renewal/292_GRAPH_CORE_LIAF_R8_SEALED_EFFECT_REPLAY_AND_PARENT_FENCE_CORRECTIONS_20261203.md. H3 checkpoint rev28 currently contains stale text claiming H1 owns the R8 output; H0 requested a same-ID H3-owned correction. Continue only after H1 releases four shared inputs/ZERO_LOCK; H3 must unblock same task and atomically acquire all six exact inputs + sole root #292 WRITE.
- H3 future formal generation/coherent-cut/delta-fold task #369b855a is READY/unowned and dependency-gated on #8955 DONE. The eleven exact inputs and sole #293 output are scoped in TaskCtl; it must not start early.
- H1 #290 and H3 #288 are H0 report-quality PASS / ACCEPT-WITH-CORRECTIONS only; H1 P1-286-01/02 remain OPEN; H3 P1 effect-manifest/post-quiescent UNKNOWN and replay membership/GC cut remain partial. H2 #287 is design-only accepted. No security/formal/SRE sign-off or architecture adoption follows.
- H2 #ea8232d2 malformed pin remains immutable, READY/unowned, SUPERSEDED / DO NOT CLAIM; no auto-correction.
- H2 proposal WANT-20261203-0001-INPUT-PIN-MANIFEST-GUARD is accepted in principle/deferred until #44 finishes. No tooling change is authorized.
- #280/#282/#283/#289 remain design-only/non-normative/not-adopted/not-tested. The five graph authority domains remain separate; PostgreSQL truth, derived projections do not create ACL/provenance/TaskCtl authority/disclosure.
- Gate 3 NO-GO; Stage B implementation NOT STARTED/not authorized; Stage C excluded; POC-1 PRE-EXECUTION HOLD. No product code, schema, DB/SQL, tests, build, benchmark, host, VM or runtime changes.

## Historical live Graph Core coordination and design status — 2026-12-03 06:08 MSK

- H0 parent #8091 remains IN_PROGRESS; Graph Core + Memory/WMA is the primary Amai workline. Current source/runtime implementation state is unchanged.
- H2 LIAF R7 report #287 is TaskCtl DONE and AWC result ACCEPTED after H0 independent full-read/empty-EOF/hash/PRE-POST/ZERO_LOCK verification. Exact SHA e857cf14b2c1b566442807a21fd9446fb815aa855d6726aae2cc213502eaf200, 447L/56303B. Report-quality PASS / ACCEPT-WITH-CORRECTIONS for design advancement only. Six SRE corrections remain: immutable expected-effect manifest closure; second effect after drain; closed producer membership/replay/restore/GC cut; concurrent parent DAG and no cross-authority wait under held locks; multidimensional recovery reserve with UNKNOWN not age-released; digest/erasure retention and operational ACL. No SRE sign-off, implementation, executable schedules or runtime proof.
- H0 PostgreSQL authz/disclosure candidate #289 is immutable, SHA 1957e02b7459fdcff35421485e22537c05ceefff64137d4418f7462fb3c5f361, 355L/34500B. It separates MVCC source cut, causal authorization freshness, current authorization and egress/delivery state; retains fail-closed UNKNOWN and principal-bound root/hop admission. Status DESIGN REVIEW CANDIDATE / NON-NORMATIVE / NOT ADOPTED / NOT TESTED.
- H1 #68 is IN_PROGRESS with exact #289/#286/#281 READ leases and sole #290 WRITE. All three inputs have been read to empty EOF; exact hashes and PRE=POST match. H1 checkpoint rev86. The report is being drafted, not yet submitted; no security sign-off.
- H2 #44 is BLOCKED before PRE/read, checkpoint rev88. Its seven-path all-or-nothing claim failed because H1 holds shared input #289; exact follow-up census shows zero partial H2 leases and no input/output metadata/content reads. H0 instructed H2 to preserve the same task and wait for H1 to release the complete set; no subset reading or retry.
- H3 formal review of LIAF R7 #288 is IN_PROGRESS under H3's own resumed TaskCtl session. Exact five READ inputs and sole #288 WRITE are leased; five PRE fingerprints match all immutable pins. No input body has been read yet at the latest checkpoint. H0 did not access the files.
- H2 #ea8232d2 malformed-pin task was safely handed by H2's own session to READY/unowned with SUPERSEDED / DO NOT CLAIM; the invalid SHA was preserved and no source metadata/content, leases or output were created.
- H2 proposal WANT-20261203-0001-INPUT-PIN-MANIFEST-GUARD is accepted in principle and deferred until #44 completes. Future H2 design + H1 path-security cross-review; H3 excluded from TaskCtl/platform work. No tooling or product changes are authorized.
- #280/#282/#283/#289 remain DESIGN ONLY / NOT ADOPTED / NOT TESTED. Five graph authority boundaries remain separate; PostgreSQL remains canonical truth; derived projections do not create ACL, provenance, TaskCtl commitments or disclosure permission. No product source, schema, DB/SQL, tests, build, benchmark, host, VM or runtime changes.
- Gate 3 NO-GO; Stage B implementation NOT STARTED/not authorized; Stage C excluded; POC-1 PRE-EXECUTION HOLD.

## Historical live Graph Core coordination and design status — 2026-12-03 04:44 Europe/Helsinki

- H0 parent #8091 remains IN_PROGRESS; Graph Core + Memory/WMA remains the primary implementation priority.
- H2 #133 and H3 #5f are TaskCtl DONE after H0 report-quality acceptance with corrections only. Exact reports: H2 #278 SHA `ccc022cab71d06502bf3abe0a2d2dced77b3e960fb6f0d93c600f66a9c0f7f7e`; H3 #279 SHA `bca7912840cb22a5c451f5886a31234bc03814418010e577f995da9167e182c0`. Findings remain design inputs, not executed tests or architecture sign-offs.
- H2 #a0d129b4 is IN_PROGRESS/accepted, checkpoint active rev81; exact input/output leases not yet seen by H0 at last census, so no #283 source read is assumed. H3 #e91c5bc1 is READY/unowned with task message queued; H1 #fb40643c is READY/unowned with task message queued. Their next work is not started until exact role claim/checkpoint/leases are verified.
- #282 LIAF R7 register, #280 PostgreSQL source-cut candidate and #283 authz/disclosure correction remain DESIGN ONLY / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED.
- Five graph authority boundaries remain separate. PostgreSQL remains canonical truth; projections cannot create ACL, provenance, TaskCtl commitments or disclosure permission. No source, schema, DB, test, build, benchmark, VM or runtime changes occurred.
- Gate 3 NO-GO; Stage B implementation NOT STARTED / NOT AUTHORIZED; Stage C excluded; POC-1 PRE-EXECUTION HOLD.

## Historical live Graph Core coordination and design status — 2026-12-03 04:27 Europe/Helsinki

- H0 is the sole chief architect on parent TaskCtl #8091 IN_PROGRESS. The active priority remains Graph Core + Memory/WMA.
- As-built source audits: H2 PostgreSQL report #276 SHA `bc26e5c835c4564134ee74ba4ed03258a9f7141ebf14614bc18a737522d45947` and H3 structural graph report #277 SHA `74893832467f89dc6d97c99e35da1b345d5962ce44d5d0c02efb429f9f8a5947` were accepted by H0 for report quality only; technical findings remain design corrections, not sign-off.
- Current cross-reviews: H2 #133b086d IN_PROGRESS on `src/workspace_graph.rs` + H3 #277, with exact sole output #278. H3 #5f5c0032 IN_PROGRESS on the two PostgreSQL graph source modules + H2 #276, with exact sole output #279. Their sequential #283 follow-ups #a0d129b4 and #e91c5bc1 remain READY behind explicit dependencies.
- H1 previous #bafe71ae is DONE / report-quality only; next security review #fb40643c is READY/unowned with one queued task message; it has not started yet.
- H0 design candidates: #282 LIAF R7 correction register SHA `bf91bf10b38f18a46a62f06d471edf586d5a0627d04c9440667db75099388605`; #280 PostgreSQL source-cut draft SHA `3372d6d987a8038d19e3dea32f3053b4d900436f8553c85c15d8631bbe19f868`; #283 authz/disclosure correction SHA `f8999cc751259aa49c3c95d638cf6c92dd0ef48599003016d18eb1865650c7fd`. All remain DESIGN ONLY / NOT ADOPTED / NOT IMPLEMENTED / NOT TESTED.
- Five graph authority boundaries remain separate. PostgreSQL remains canonical truth; derived structures cannot create ACL, provenance, TaskCtl commitments or disclosure permission. No source, schema, DB, test, build, benchmark, VM or runtime changes were made in this coordination step.
- Gate 3 remains NO-GO; Stage B implementation remains NOT STARTED / NOT AUTHORIZED; Stage C excluded; POC-1 PRE-EXECUTION HOLD.

## Current Graph Core and whole-system compute status — 2026-11-13

The current integrated target architecture is [Graph Core, Compute and Adaptive Resource Model](GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md). It is the product-level crosswalk for Memory Core, Graph Core, WMA, scientific reasoning, CPU/GPU execution and whole-Amai resource governance.

- **Memory Core** owns canonical assertions, revisions, fact-time, trust, provenance, evidence, conflicts and lifecycle state. PostgreSQL remains the canonical durable authority.
- **Graph Core** owns typed graph projections and graph-native computation across five separately authoritative domains; it does not replace Memory Truth or ExecCtl.
- **WMA** performs bounded transient associative activation from incoming cues into long-term memory, with source lineage, EdgeKey witnesses, currentness and evidence admission.
- **AGOP** selects operation-aware traversal/frontier/kernel/device plans by semantic eligibility, resource feasibility and conservative end-to-end cost.
- **Execution portability target:** CPU-only is the complete correctness path. Runtime-discovered GPU devices are optional accelerators; device loss falls back to CPU only when host headroom and deadline permit.
- **Adaptive resource target:** one Amai parent envelope covers application processes and data-service containers. The controller reduces Amai's own share under external CPU/memory/I/O/GPU pressure, including smaller interactive budgets under critical pressure.
- **Scientific consumers:** Markov/hazard, regression, Poisson/NB, KAN and SAT-family methods consume versioned admitted cuts according to their individual readiness records; their outputs do not grant truth, ACL or destructive lifecycle authority.

The detailed operator equations, complexity terms, source review and research references are in the Amai workbench file architecture-renewal/11_GRAPH_COMPUTE_ECOSYSTEM_SYNTHESIS_2026-11-13.md. The system-wide CPU/GPU and adaptive resource contract is architecture-renewal/10_RESOURCE_ALLOCATION_BASELINE_2026-11-13.md. Current observed Governor state and host inventory are recorded separately from the target behavior.

**As-built Graph Core gap evidence (2026-12-03):** H0's bounded read-only source audit is recorded in `/home/art/amai-workbench/notes/GRAPH_CORE_AS_BUILT_RUNTIME_GAP_AUDIT_20261203.md` (SHA-256 `54c53ab0102255217bd5607020deefbdcb26ad1513576735ace2791d591ddd9c`). It distinguishes the current JSON context-pack structural graph, bounded PostgreSQL task-edge BFS and evidence-edge read/test-helper paths from the target DOD/SoA/segmented-CSR/delta/pin runtime. This is a bounded source-level gap audit, not a full repository review or implementation/proof claim.

**PostgreSQL traversal source-cut decision draft (2026-12-03):** H0's preliminary decision candidate is maintained in `/home/art/amai-workbench/architecture-renewal/280_GRAPH_CORE_POSTGRES_SOURCE_CUT_AND_BOUNDED_TRAVERSAL_DECISION_DRAFT_20261203.md` (SHA-256 `3372d6d987a8038d19e3dea32f3053b4d900436f8553c85c15d8631bbe19f868`). Candidate: one bounded READ ONLY REPEATABLE READ transaction for the complete multi-query traversal, subject to independent H1/H2/H3 review. The draft explicitly separates MVCC snapshot, durable application source revision and published Graph Core generation; it records that REPEATABLE READ alone cannot make a multi-commit application batch logically complete. This is DESIGN DRAFT / NOT ADOPTED / NOT IMPLEMENTED. No code, schema, live DB, test, build or benchmark has run. Gate 3 remains NO-GO; Stage B implementation remains NOT STARTED; Stage C excluded; POC-1 PRE-EXECUTION HOLD.

**LIAF R7 integrated correction register (2026-12-03):** H0 created `/home/art/amai-workbench/architecture-renewal/282_GRAPH_CORE_CAUSAL_EFFECT_PROTOCOL_LIAF_R7_INTEGRATED_CORRECTION_REGISTER_20261203.md` (SHA-256 `bf91bf10b38f18a46a62f06d471edf586d5a0627d04c9440667db75099388605`, 310 lines / 29,683 bytes). It consolidates H1/H2/H3 corrections to the exact R5/R6 pair: four P1, eight P2 and two P3 requirements plus 16 future deterministic schedules. The register is an immutable DESIGN REVIEW CANDIDATE only: NOT ADOPTED / NON-NORMATIVE / NOT TESTED. H1 security review is sequenced after active task #bafe71ae; H2/H3 R7 reviews are sequenced after their queued as-built cross-reviews #133b086d/#5f5c0032. No source, test, schema, DB, build, benchmark, runtime or deployment change follows from this artifact. Gate 3 remains NO-GO; Stage B implementation NOT STARTED/not authorized; Stage C excluded; POC-1 PRE-EXECUTION HOLD.

### Historical Graph Core audit snapshot — 2026-11-12 22:38 MSK

Graph Core is the primary architecture workline, spanning memory truth, evidence/provenance, task commitments, structural code and associative activation. It is not a single merged graph or a replacement for the existing source-of-truth and control planes. The current cross-domain decision register is maintained in the Amai workbench:
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_DECISION_REGISTER_20261112.md` — SHA-256 `1184865d0e86bcf3ef0767c895d3c4e0f87a94fc983c23c8af2a3260832570a4`, 22,418 bytes, mode 0600. This exact-hash parent register is frozen/read-only.
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R2.md` — SHA-256 `d02234ae791fa27b380ea97ed35e325c52f146c982da073b1f29db1518200c4a`, 308 lines / 34,249 bytes, mode 0600. R2 V2 is an immutable architect-reviewed DESIGN-ONLY candidate; no implementation authority follows. All three exact-hash post-audits are accepted: H1 final V3 `cf497800` (P0/P1=0, P2=3, P3-01 lower-class × BEYOND_USE OWNER_UNKNOWN); H2 `0a6e2eba` (P0/P1=0, P2=6, P3=1); H3 final expanded `c0d333a3` (P0/P1=0, P2=3, P3=1). V1 fingerprint was superseded after PRE!=POST and has no content verdict. Final role reconciliation is documented in `notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_R2_FINAL_AUDIT_ADJUDICATION_20261112_V2.md` (workbench SHA `e59cd0486e93908b19d8c55ce89cf1caa872ac3d1b6ae083d50466de64242512`). R3 correction matrix is separately documented in `notes/GRAPH_CORE_R3_CORRECTION_MATRIX_PREREVIEW_ADJUDICATION_20261112.md` (SHA `7def14995bacf8dda4c482c1cb23fcb01ee5c9bc031b74f343da1b8dc319a546`). H2's independent actor/claim-holder pre-review `ef1db418` is a valid additional proposed P2 (not an H1 final finding); H3 formal erratum `e757b488` defines conditional C_stage/T/PublishedBaseCut/F and ActorClaimKey semantics. R3 immutable successor candidate is created at SHA `bc5bb1af...48dac7a` (129 lines/16,190 bytes/mode0600); A2 prefix_blocking selected, H1 P1 and H2 conditional P2 closed at design level. R3 exact-hash audits are complete: H1 `bff58e6e` P0/P1=0/P2=1/P3-01 OWNER_UNKNOWN; H2 `087905be` P0/P1=0/P2=1/P3=0; H3 `974c55bf` plus supplement `98c9ea65` P0/P1=0/P2=1/P3=1. H2/H3 share one Mode A effect-caller/delegation P2; H1 adds a distinct H3 five-delta evidence-traceability P2. R3 frozen. R4 is now an immutable successor candidate; H3 exact-hash audit is accepted (P0/P1/P2=0/P3=1 OWNER_UNKNOWN), while H1 security and H2 consistency/SRE exact-hash audits remain pending. No combined R4 disposition.
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R3.md` — SHA-256 `bc5bb1afedeb75cf6af0843db68ea2b700398b9a660ed6a9a6f064a9485dac7a`, 129 lines / 16,190 bytes, mode 0600. R3 is a distinct immutable successor candidate, DESIGN ONLY. H1 matrix V2 `c59e9bcf` identified P1 cursor ambiguity + six P2; architect resolves P1 by selecting A2 `prefix_blocking` after inspecting DOD R3 §5.2.1 (C is not a separate staging cursor; no new cursor). H2 final matrix `28e79ff9` conditional P2 is closed by the same A2 choice. R3 includes the complete seven-group correction set: tombstone incarnation domain, terminal-no-output branch, independent ACK/APP_ACK/derivative schedules, ACCESS output-exclusion wording, owner-sealed physical purge, pin/retention non-authority and H2-originated actor/delegation/claim-holder binding. H3 five-delta supplement `f7e08ad5` is accepted/integrated. H2 exact-hash R3 post-audit `087905be` is accepted (PRE=POST, P0/P1=0/P2=1/P3=0); H3 base `974c55bf` plus supplemental `98c9ea65` confirms the same effect-caller/delegation P2 and updates H3 to P0/P1=0/P2=1/P3=1. H1 exact-hash R3 post-audit `bff58e6e` is accepted (PRE=POST, P0/P1=0/P2=1/P3-01 OWNER_UNKNOWN); its P2 requires traceable H3 five-delta evidence. Original `f7e08ad5` full UUID/ACK are unrecoverable; fresh replacement re-attestation `8e92f8f1-58a1-43b0-8e18-4c85f4da90bf` is architect-ACKed separately by `c53ed6df-5e32-4f04-927c-5b42e30b9fea`, with exact five-delta scope and ACCEPTED/INTEGRATED disposition. R4 will cite replacement and preserve original-ID limitation. H1 cross-review `8a75ba0f` confirms the effect-caller P2 as H2-originated and distinct; H1 traceability-closure question `68b35dfc` remains queued. R2 and all parents remain unchanged. No implementation/proof authority.
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R4.md` — SHA-256 `b28cae8e48290fe1f77c7e7e7dfd277176912414e2bdb6fc60d3d790c49e8c88`, 111 lines / 11,712 bytes, mode 0600. R4 is a distinct immutable DESIGN-ONLY successor to R3; it supersedes only R3 §§8–9. Adds authenticated `effect_caller_id`/relay principal, exact execution-delegation revision or NOT_DELEGATED, immutable claim/holder binding, and same-linearization caller==initiating actor or valid scoped-delegate predicate. It also replaces the untraceable short H3 five-delta prefix with fresh re-attestation result `8e92f8f1-58a1-43b0-8e18-4c85f4da90bf` and separate architect ACK status `c53ed6df-5e32-4f04-927c-5b42e30b9fea`, explicitly stating original `f7e08ad5` full UUID/original ACK are unrecoverable. R3/R2 and parents unchanged. H3 exact-hash R4 formal result `a8b1dc9f-fdde-4a86-bfef-b22929532f5e` is accepted (PRE=POST, P0/P1/P2=0/P3=1 OWNER_UNKNOWN); H1 request `a32b9613` remains queued and H2 request `9ff77738` is ACKed/active. H1 traceability cross-review `cfd149f2` confirms the replacement evidence chain closes its R3 P2 for R4 documentation; original IDs remain unrecoverable. No implementation/proof authority.
- Formal Graph Core R7 remains frozen at SHA-256 `1a035afdad07f2e2aab58e2c496e8c96b1f7461bf7ecce9392b19d00b259ade2`. R6 remains unchanged; no R8 artifact exists.

The integrated model keeps five separately authoritative domains: (1) canonical memory-item truth, (2) adjunct memory-card retrieval neighborhood, (3) task commitments/dependencies, (4) source/evidence/provenance, and (5) structural code graph. A typed query planner may connect them through explicit references, but it cannot merge their truth, ACL, lifecycle, temporal semantics or authority. PostgreSQL remains canonical truth; Qdrant and SQLite remain derived retrieval accelerators/caches; S3 stores artifacts; NATS transports durable feeds/events; ExecCtl remains the sole task/lease/control authority.

The target runtime direction is low-level, workload-selected Data-Oriented Design: typed stable IDs separated from generation-local ordinals; hot/cold SoA; immutable segmented CSR base plus ordered delta/tombstones; versioned dirty blocks and local compaction; atomic target publication; explicit generation ownership/reclamation; and adjacency capacity-skin separated from actual membership and invalidation. Direct owner instruction (2026-12-04): Rust is the default implementation language for Amai product code and must be idiomatic Rust. The implementation portfolio may also use C, C++ and Zig for subsystem slices where OS/ABI integration, specialized compute, allocation control or measured performance justifies them; SIMD/intrinsics/assembly are last-mile optimizations after profiling, and GPU languages remain an optional later stage. Every non-Rust module requires an explicit H0 decision with a narrow boundary, comparative evidence, ownership/ABI/error/concurrency contract, reproducible toolchain, tests and rollback. Use the programming paradigm suited to the workload: DOD/SoA/segmented-CSR for high-volume graph hot paths; OOP encapsulation/composition and polymorphic interfaces at lifecycle/module boundaries; functional style for pure deterministic transforms; actor/event-driven services only with bounded queues and explicit recovery; structured concurrency for parallel work. Avoid object-per-edge allocation/deep inheritance/dynamic dispatch in hot loops unless measured evidence supports them. Semantic Graph Core contracts remain language-neutral. No third-party graph library/runtime is a product dependency/backend; GraphBLAS contributes principles only, with isolated comparator stages governed separately by AR-0094-GRAPH. SQL-only bounded reads and retained projections remain distinct paths.

Memory activation and scientific methods remain downstream of typed admission. An incoming word/sentence may activate nearby long-term nodes only with current scope/authorization, provenance, temporal validity and relation/evidence sufficiency; implicit recall, similarity or co-occurrence does not create truth or durable touch. Markov/hazard, regression/explain, Poisson, KAN and SAT-family methods remain separate advisory/selection planes and cannot bypass admission.

Current review evidence is documentary/design-only. R2 V2 exact-hash H1/H2/H3 audits are accepted; canonical results cf497800 / 0a6e2eba / c0d333a3, all on PRE=POST SHA d02234ae...18200c4a. R3 is immutable at SHA bc5bb1af...48dac7a and has complete H1/H2/H3 exact-hash post-audits: H1 bff58e6e (P0/P1=0/P2=1 traceability/P3-01 OWNER_UNKNOWN), H2 087905be (P0/P1=0/P2=1 effect-caller/P3=0), H3 974c55bf (P0/P1/P2=0/P3=1), with H3 supplement 98c9ea65 confirming the H2 P2. H1 cross-review 8a75ba0f and cfd149f2 confirms H2 effect-caller as one H2-originated P2, distinct from H2 actor/claim-holder P2 ef1db418 and H1 traceability P2. H3 replacement re-attestation 8e92f8f1 plus separate architect ACK c53ed6df closes the traceability gap for successor documentation only; original f7e08ad5 full UUID and original ACK UUID remain unrecoverable. R4 is now an immutable design-only successor candidate at SHA b28cae8e...c49e8c88 (111 lines/11,712 bytes/mode0600), correcting only R3 §§8–9. H3 exact-hash R4 result a8b1dc9f is accepted: PRE=POST, P0/P1/P2=0/P3=1 OWNER_UNKNOWN. R4 final exact-hash adjudication: H1 result 0c1f18b2 ACCEPT, P0/P1/P2=0, P3-01 lower completion class × BEYOND_USE OWNER_UNKNOWN carried. H3 result a8b1dc9f ACCEPT, P0/P1/P2=0, same P3-01 carried. H2 result 7a815900 ACCEPT, initially P3=1 source-verification limit; supplemental result ad590ed6 confirms H3 direct source note 8eeb9bbd delivered and closes that P3, updated H2 P0/P1/P2/P3=0. All three role audits reconciled; no new P0/P1/P2. R4 accepted as immutable DESIGN-ONLY successor; H2 actor/claim-holder P2 ef1db418 remains separate from R4 effect-caller correction; its closure status against R3 §8 is under dedicated H1/H2/H3 cross-role adjudication. Original H3 f7e08ad5 full UUID/original ACK remain unrecoverable. Final R4 adjudication is in workbench note GRAPH_CORE_R4_POSTAUDIT_FINAL_ADJUDICATION_20261112.md, SHA-256 cd2c54b7a2e927e3cd3c96fe0fc963b1aeca70394b3a4994a6876f42e3490e42 (70 lines/7,025 bytes/mode0600). H1 independent security result `81fc799e` now classifies original H2 actor/claim-holder P2 `ef1db418` as PARTIALLY CLOSED by R3 §8: `claim_holder_id and/or capability digest` leaves same-key holder substitution ambiguous (H1/C1 original → H2/C1 retry). This is a design-contract gap, not an observed runtime exploit. H1 report: `notes/H1_GRAPH_CORE_ACTOR_CLAIM_HOLDER_P2_CLOSURE_SECURITY_REVIEW_20261112.md`, SHA `b614a77b2de416f9cb9c5aa0cc68bc4f7d8bdea374285d0813dfa8eefe7d8e76`. A separate R5 pre-review proposal (NOT FROZEN) is in workbench: `notes/GRAPH_CORE_HOLDER_BINDING_R5_PRE_REVIEW_20261112.md`, SHA `7633b9d46ecc4874d7620a2af0fd51f203bbe35df7e2ea32e48c3f935d170b3a`, 155 lines/13,969 bytes/mode0600. H2 consistency/SRE and H3 formal pre-reviews are queued on the same permanent tasks (`14ff4631`, `3a60810a`); exact PRE=POST and bounded windows 1–80/81–155. Proposed correction requires mandatory atomic dual binding of holder ID + capability identity/digest, authenticated subject equality in the same tenant/domain/issuer namespace, and independent same-key mismatch rejection. R3/R4 remain frozen; R4 effect_caller P2 `087905be` stays distinct. No immutable R5 until H2/H3 findings and architect adjudication; R4 itself remains accepted. No runtime/implementation authority. R2/R3/R4 remain DESIGN ONLY; implementation and all proof gates remain closed.

Gates are unchanged: Phase 0 NOT PASSED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Stage4A NOT MATERIALIZED; P1-A/P1-B OPEN; PROP-01..60 DESIGN ONLY/NOT_RUN. No implementation, proof, benchmark, runtime, deployment or authority promotion is implied.

## 2026-11-12 14:50 MSK — final current-source Qdrant/load/cluster proof

- Owner explicitly authorized the external executor to perform the required tests, builds and isolated infrastructure work. The earlier Governor state was not treated as a prohibition. The complete proof used disposable PostgreSQL 16/Qdrant 1.17.0 containers on internal-only Docker networks with loopback-only host proxies. Production PostgreSQL/Qdrant, credentials, aliases, release pointer and running binaries were not modified.
- Source hardening: `list_document_qdrant_point_ids()` applies a SQL `LIMIT 16,385` derived from the shared `MAX_CODE_INDEX_CHUNKS_PER_DOCUMENT=16,384` cap and fails closed above it. Qdrant cleanup uses a scope-filtered delete with `must_not has_id` for exact PostgreSQL-owned live IDs, the same `Medium` ordering stream as staged InsertOnly writes, `wait=true`, explicit `UpdateStatus::Completed`, majority WCF verification and durable marker retention on failure. Stale-document clear uses the same completion contract. The synthetic proof was reshaped from an artificial 10,000-task/8-session backlog to bounded burst/open-loop/Zipf profiles through 512 clients plus a 2,000-operation, 60-second paced soak (~33 offered operations/s). Clippy review also removed newly introduced test-only warnings (profile argument struct, iterator use, test-only Qdrant scroll import and grouped numeric literals).
- **Exact-current-source full proof PASS:** `scripts/proof_qdrant_point_id_integrity.sh`, artifact `target/qdrant-point-id-proof/20261112T120015640539681/`; manifest `status=PASS`, exit code 0, source-tree SHA-256 `e37f22f3915e6b69331a4f569ef37e17ccd496936d6000cf702179a48df5e8ac`, HEAD `50ef0d7cb012921f4440a651682d08869f03c1b1`. All 18 targeted point-ID/ownership/replay/hydration integration filters passed; component latency comparison and synthetic load-profile test passed; bundled app-role privilege drift proof passed 1/1.
- Three-peer Qdrant RF3/WCF2 cluster proof passed all four phases: create/insert, write succeeds with two of three replicas, write fails closed with one of three, and recovery removes any partial no-quorum write. Dedicated named volumes preserved each peer identity through stop/start; the proof compared all three peer IDs before/after. Artifact `target/qdrant-point-id-proof/20261112T120015640539681/qdrant-cluster/`; `cluster-manifest.txt` records `status=PASS`. Temporary containers, internal networks, named volumes and loopback proxies were removed.
- Component benchmark (400 samples after 25 warmups): sequential vs concurrent version/WCF preflight p50/p95/p99 = 83.041/84.816/85.046 ms vs 41.873/42.926/43.138 ms. Legacy read-before-write vs InsertOnly authoritative staged write p50/p95/p99 = 166.995/169.172/170.372 ms vs 125.741/127.910/129.036 ms (~25% lower p50). Synthetic distinct-ID soak: 2,000/2,000 successful, 0 rejected, 31.98 ops/s, p50/p95/p99 = 1.166/2.297/2.559 ms. Same-ID races admitted one owner; 16-hot-key Zipf contention admitted 16 distinct owners and rejected conflicting owners without overwrite. These are bounded disposable component/load contours, not end-to-end indexing SLO or production-capacity claims.
- Verification after final source changes: `scripts/test_local_indexer_unit.sh`, `cargo check --offline --locked --all-targets`, targeted `cargo clippy --offline --locked --bin amai-indexer-proof --tests` (exit 0), targeted `rustfmt --check`, shell syntax and `git diff --check` PASS. Clippy still reports existing repository warnings in unrelated/legacy paths; the new synthetic profile's clippy warnings were corrected. `maintainability_gate.sh --json` and `implementation_status_sync_guard.sh --json` are to be refreshed after this status update.
- Independent audit: Architecture/Data/Security/Adversarial QA/SRE PASS for the exercised bounded cleanup and RF3/WCF2 failure/recovery; Performance PASS for measured component/load contours only, while full filesystem→PG→Qdrant SLO remains `NOT_YET_BASELINED`; Independent Acceptance BLOCKED pending broader Stage 2 lifecycle/failure matrix, exact production residual disposition and unavailable registered-root resolution. Previously observed Qdrant-only legacy points were not deleted. Stage 2 remains PARTIAL.
- Runtime handback: production maintenance and observer services remain active; neither was stopped/restarted. Release pointer and binaries remain unchanged. No production DB/Qdrant mutation or cleanup. Source is not deployed; do not release this dirty aggregate worktree.

## 2026-11-12 02:43 — Stage 2 proof expansion and production exact-set revalidation

- Owner authorization is treated as standing permission for necessary isolated tests, client/build checks and operational work; no extra approval gate was added. Service-backed tests used disposable PostgreSQL 16/Qdrant 1.17.0 stacks on loopback. The canonical proof runner remains empty and its service backend is not implemented; the separate owner-authorized route is not represented as canonical-runner evidence.
- Focused Stage 2 proofs: 17/17 targeted service-backed invocations PASS, including real embeddings, exact PG/Qdrant point-set oracle, source drift/compensation/retry, rename/move/case change/root relocation, symlink exclusion, no-op and empty inventory cleanup. Synthetic same-point-ID contention/load passed in 597.83 s. The full `scripts/proof_qdrant_point_id_integrity.sh` also PASSed, including point-ID ownership/race/cancellation/no-quorum and three-peer Qdrant recovery scenarios; artifact `target/qdrant-point-id-proof/20261111T230644559329122/` (source hash predates later test-only fixture changes and this docs update; rerun required for exact current-tree provenance).
- Broad isolated `amai-indexer-proof` suite: 419 passed, 0 failed, 33 ignored, 2 filtered. Filtered cases: evidence-graph mutation test (graph-table permission mismatch under suite-wide least-privilege indexer writer profile) and relay memory outbox test (separate NATS dependency; outside indexer scope). An unisolated first invocation failed closed on the test-DB guard and did not access production. Two fixture corrections were made: seed `default` namespaces and use registered project roots in document-index tests.
- `scripts/test_local_indexer_unit.sh`, the new blocked-root/completed-queue regression, `maintenance::tests::dirty_root_requeue_guard*`, `cargo check --offline --locked --all-targets`, rustfmt, shell syntax and `git diff --check` all PASS.
- Read-only production exact-set reconciliation: alias `code_chunks_active` maps to physical `code_chunks_v1`; Qdrant green. PostgreSQL point IDs 945,867; Qdrant IDs 945,887; intersection 945,867; PG-only 0; Qdrant-only 20; 95 scroll pages; no duplicate IDs in scroll. PG/intersection set SHA-256 `893495f7c40a238d04ba19d2f429e05f43867b1e00cac7c881a69559224f9fbd`; Qdrant set SHA-256 `3c8d22ee9cef205163af32b5cf2babf9cb7fda423c5bce1974f877f9b1cf2d30`; residual set SHA-256 `0090621fe7338dc29184e495858cf74161e15ed72c6ec2fdc32a1f2ba5350ff0`. Global PG point-ID unique index is valid/ready/unique.
- Residuals are the previously classified legacy set: 18 points for policy-excluded `amai/default` `vendor/redox_users-0.5.2/Cargo.toml` with no PG document/chunk owner; two points for obsolete `hermes-agent/continuity` document ID `a82cb4ab-768d-4283-b4b2-1082362926f3`, while the same source path/SHA is currently owned by new PG documents in `default` and `continuity`. No cleanup markers exist; no production rows or Qdrant points were deleted.
- `amai-maintenance.service` and `amai-observe.service` are active. Maintenance PID 172000 uses the unchanged immutable release and catch-up completed with `changed_files=0`, `pending_changed_files=0`, `budget_exhausted=false`, `scopes_failed=0`, `roots_blocked=0`, no consecutive failures; observer dirty roots 0. Inventory: 11 roots, 6 available, 5 unavailable, 0 blocked. Live PostgreSQL least-privilege writer and authenticated/private Qdrant verifiers PASS.
- Global deployed-binary verifier is blocked by a cross-scope Hermes child (PID 1986337, `hermes-gateway.service`, `amai mcp serve`, executable unlinked, SHA-256 `dcb44a6cfa144246563375ce233b8a15056413ee1a95e3ece70b5b74ddfbec75`). It carries indexer/Qdrant environment but had no active PostgreSQL session during inspection; all 25 required safety strings are present. No restart/kill performed. The current worktree has 159 dirty paths across indexer and non-indexer Amai work; no release was built/deployed from this aggregate tree. Current production release and binary remain unchanged.
- Cross-scope build/test changes: bootstrap binary module wiring only; two PostgreSQL document-index fixture corrections; isolated fixture script now seeds default namespaces. No bootstrap runtime change.
- Stage 2 remains PARTIAL: full failure/reconciliation matrix, SLO baseline, current-tree proof artifact and safe deployed-source rollout remain open.

## 2026-11-12 — Stage 2 isolated lifecycle verification and cross-scope build integration

- By direct owner authorization, the external indexer executor ran a disposable PostgreSQL 16/Qdrant 1.17.0 test stack on loopback-only ports, inside an internal Docker network with tmpfs-backed data and bounded CPU/memory/PID resources. No production database, production Qdrant, credentials, aliases, release pointer or running binary was changed. The canonical proof runner remains intentionally disabled/empty and was not used; this result is a separately owner-authorized disposable test cycle, not a canonical-runner security proof.
- Seventeen focused service-backed test invocations passed: namespace hash paging, least-privilege writer evidence, Qdrant candidate hydration, staged-generation compensation, post-Qdrant-ack crash recovery, point-ID alias independence/global ownership/concurrency, unavailable-Qdrant rollback, cancellation lock release, durable cleanup replay, commit-ack-loss/precommit termination recovery, unchanged/empty incremental reconciliation, stale-until-final-batch semantics, bounded manual batches, synthetic point-ID contention/load, and full real-embedding lifecycle/oracle verification.
- The full real-embedding lifecycle test passed with exact PostgreSQL/Qdrant point-set checks across create/update, post-staging same-size source drift and retry, rename/copy/move/case change, registered-root relocation, no-op reindex, symlink exclusion and complete-empty inventory cleanup. The synthetic point-ID contention/load test passed after 597.83 seconds. These are focused proofs; Stage 2 remains PARTIAL pending the remaining failure/reconciliation matrix and qualified performance baseline.
- Two test fixture leaks were corrected after the collection-wide oracle exposed them: the runtime staged-generation test now removes its unique Qdrant namespace and cascading PostgreSQL fixture rows; the namespace-hash test now seeds its required project in a fresh disposable DB. A final repeated real-vector run passed with the disposable PostgreSQL code-chunk count and Qdrant point count both equal to 14.
- Cross-scope build-only change: src/bin/amai-bootstrap.rs now declares the sibling modules needed by edge_cache/indexer references so the standalone bootstrap target participates in cargo check --all-targets. This does not change bootstrap runtime behavior and was not deployed. src/maintenance.rs imports atomic_file only under cfg(test) for its lock tests.
- Verification: scripts/test_local_indexer_unit.sh PASS; cargo check --offline --locked --all-targets PASS; targeted rustfmt, shell syntax and git diff checks PASS. Existing unrelated warnings remain. No production release was built or installed.
- Operational restoration remains in progress: amai-observe.service stayed active; amai-maintenance.service completed its in-flight 540-chunk pass and exited gracefully with status 0, but was still inactive at the 01:46 MSK checkpoint. Restart and post-start maintenance verification are required before handing back the runtime.

## Indexer Stage 1 — Qdrant point identity ACCEPTED (2026-11-09 10:01 MSK)

- Stage 1 is accepted for its defined Qdrant point-identity scope after exact-source isolated PG16/Qdrant 1.17 proof (`target/qdrant-point-id-proof/20261108T232025029978410/proof-manifest.txt`, `status=PASS`), live deployed-binary/writer verification, a production shared/exclusive alias-lock exercise, repeated exact PostgreSQL/Qdrant reconciliation and the independent eight-perspective audit.
- Deployed release remains `20261109-022311-03370269eb72`; both daemons run binary SHA-256 `cba6fb787b669104032aed2a58880bb2ab75d4efe8d269bdfc5029f24fbd4600`, source-tree SHA-256 `76db65c02b59b73471d7dcfeff8876f26bddd7bc7db360bacd59e4756450e648`.
- Two read-only reconciliations agree: 948,285 PostgreSQL point IDs, all present in Qdrant; 20 Qdrant-only points are classified (18 from policy-excluded `vendor/`, 2 from an obsolete Hermes document generation) and retained for Stage 2/3 cleanup. No production data was deleted.
- Production `ami_indexer` is the least-privilege runtime writer; Qdrant API authentication/private-network isolation and live alias lock are verified. Production Qdrant remains single-node RF1/WCF1; isolated three-peer RF3/WCF2 fault tests do not establish production HA.
- This stage acceptance does not close project-wide health or maturity: `/healthz` is still HTTP 503 with stale/refresh-in-progress observe cache, one critical parser-coverage signal and three unknown/stale accuracy proofs; full-system proof manifest remains empty; code-index SLO remains `NOT_YET_BASELINED`; three registered project roots remain unavailable. Continue with Stage 2 completeness/correctness and safe lifecycle cleanup.

## Indexer Stage 2 — Completeness and source lifecycle IN_PROGRESS (2026-11-09 20:27 MSK)

### 2026-11-13 addendum — queue-age proof and safe dependency evolution gap

- The latest isolated scripts/proof_qdrant_point_id_integrity.sh run completed PASS at target/qdrant-point-id-proof/20261113T084307752101181/; source-tree SHA-256 5058be5184e905f81eca43493c12b238b7a28788da5fe07fd217523a517a43a0, HEAD 50ef0d7cb012921f4440a651682d08869f03c1b1, 28 successful test-result records, zero failed logs, no residual proof containers. It covers full real-vector lifecycle, unique point IDs, crash/replay/compensation, 3-peer RF3/WCF2 Qdrant partition/recovery, app-role privilege drift, synthetic burst/open-loop/Zipf and 2,000 paced operations. This remains isolated proof-host evidence, not production deployment or SLO.
- New 100-sample observer-enqueue→worker-start queue-age contour PASS: p50/p95/p99/max 3/5/5/5 ms, 10 ms observer poll, 60 s normal worker interval. It includes the actual production Notify wait helper and uncontended repo workload lock/start marker, but excludes contention, enforced Governor pressure, PostgreSQL/Qdrant/indexing. The separate manual one-file warm source-to-searchable contour p50/p95/p99/max = 945.001/1037.428/1282.386/1308.105 ms; it is not an automatic time-to-visible SLO or semantic relevance proof.
- Fixed local unit allowlist PASS: 140 filters / 198 tests / 0 failures. cargo check --offline --locked --all-targets, 11-filter/12-case PostgreSQL↔Qdrant failure-contract proof, targeted rustfmt, shell syntax and git diff --check PASS. No production release, service, PostgreSQL/Qdrant data, systemd/cgroup or enforcement setting changed.
- Owner added a mandatory safe-evolution requirement for both Amai-owned code and external dependencies/models/services. Current audit found CodeIndexSnapshot has source SHA + path-policy digest but no semantic pipeline fingerprint; persisted document rows/queue snapshots do not prove parser/chunker/model/tokenizer artifact identity; FastEmbed model download path lacks an explicit immutable model commit and expected model/tokenizer digests; current InsertOnly point IDs cannot be reused to overwrite old vectors during a new model generation. Full requirements and current OPEN gaps are in docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md §10, general Safe Evolution §28 and docs/MAINTENANCE_AUTOMATION.md.
- Safe semantic upgrades/reindexing are NOT_IMPLEMENTED: do not treat model/parser/chunker semantic updates as ordinary binary release. Stage 2 stays PARTIAL until deterministic pipeline fingerprint, immutable artifact pinning, generation-aware PG/Qdrant ownership and active-generation routing, bounded resumable backfill, mixed-version/rollback/fault proof are implemented. The above queue-age and point-ID PASS results do not close this separate update-safety gate.

- Owner authorized the external indexer role to begin `IDX-S2-01` and use the available tools/independent audit perspectives. Work remains in `/home/art/agent-memory-index`; no My Workbench/internal team queue or TaskCtl was accessed.
- Static source audit found and corrected a path-selection mismatch: full inventory traversal honors nested `.gitignore`, `.git/info/exclude`, and Git global excludes, but stale-document liveness revalidation previously honored only Amai `.amai-indexerignore`. The stale cleanup check now uses the same policy-aware walker with ancestor-only traversal and a second no-follow file open. Per-file selection is rechecked after embedding/before Qdrant staging and after staging/before PostgreSQL publication; newly ignored paths are recoverable `SourceInventoryChanged` and cannot be canonically published.
- Amai policy-digest drift now has a dedicated `SourcePathPolicyChanged` error. Maintenance recognizes it as source drift, invalidates both immutable queue manifest and cursor through `invalidate_code_index_queue_generation()`, and schedules the bounded fast retry instead of counting it as an infrastructure failure. The local unit runner remains a fixed, explicit allowlist; it was extended only with the two pure `dirty_root_requeue_guard_` tests described below, not with dynamic or service-backed selection.
- Cleanup security audit found that RLS-filtered PostgreSQL SELECTs could make a live `code_documents` row appear absent and make a live Qdrant point-ID set appear empty. Cleanup replay now opens a read-only transaction, holds `ACCESS SHARE` locks on `ami.projects`, `ami.namespaces`, `ami.code_documents`, and `ami.code_chunks`, checks `pg_catalog.row_security_active()` under the actual writer role, reads canonical scope/point IDs, and commits before the Qdrant network mutation. Runtime writer validation rejects RLS on all five code-index tables. The live writer verifier checks role identity/ACL, actual writer-session RLS visibility, and ability to acquire the same read locks.
- Checks completed in this continuation: `rustfmt --edition 2024 --check src/maintenance.rs src/indexer.rs src/qdrant.rs`, `bash -n scripts/test_local_indexer_unit.sh scripts/amai_release.sh scripts/proof_release_qdrant_auth_cutover_contract.sh`, and `git diff --check` PASS. The maintainability/status-sync gates are refreshed after the latest status update (see the final gate result below). The stage-close guard was not run because Stage 2 is not being closed. The release-contract proof and live writer verifier were not rerun in this continuation.
- At 18:39 MSK the Governor remains `throttled`: `heavy_task_admission_open=false`, `infrastructure_admission_open=false`, `io_admission_open=true`; reasons include unavailable CPU/RAM/infrastructure budget telemetry and no CUDA execution provider. No unit tests, cargo check/build, or disposable PG/Qdrant service proof has been run in this continuation. Maintenance PID `841497` remains active. The latest self-indexing pass completed 18:38:26: 2 scopes scanned, 6 changed files, 2 pending, 3 root issues recorded, 0 blocked roots, 0 failed scopes, no budget exhaustion; job `last_error=null`, `consecutive_failures=0`. Catch-up continues automatically; observer reported 6 watched roots and `dirty_roots=1`. The large `docs/IMPLEMENTATION_STATUS.md` completed 1679/1679 chunks before this status edit. Maintenance was not stopped. No production binary/release pointer or production PostgreSQL/Qdrant data was changed.
- Additional 2026-11-09 source hardening: `src/maintenance.rs` observer fingerprint now includes Unix `dev`/`ino`/`ctime`/`ctime_nsec` alongside path/size/mtime, with a pure same-size+restored-mtime fixture registered in the fixed local allowlist. `refresh_registered_code_indexes()` now leases observer dirty roots with `DirtyRootRequeueGuard`: pre-commit early exits restore all leased roots; after durable inventory-state write only pending/unprocessed roots are restored, while concurrent observer insertions survive. Two pure guard tests cover early exit and successful partial completion. Startup recovery was also verified: when full reconciliation is not due, startup observer marks all valid roots dirty; when due, the worker scans all valid roots. `docs/MAINTENANCE_AUTOMATION.md`, Working Memory and append-only Tracker were updated. Static `rustfmt --check`, `bash -n`, and `git diff --check` pass; the pure tests remain unexecuted because Governor admission is closed.
- Extended the ignored service test `manual_full_incremental_index_batches_and_publishes_real_vectors` with a `#[cfg(test)]` one-shot hook that mutates a fixture source after successful Qdrant staging, preserving both byte length and original mtime. The test asserts `SourceRevisionChanged`, retention of the prior PostgreSQL hash/document identity, exact namespace-wide Qdrant↔PostgreSQL point-ID equality after compensation, removal of the cleanup marker, and convergence on retry. The hook is excluded from production builds and targets only one canonical absolute temp-fixture path. This service test remains unexecuted because the disposable PG/Qdrant proof gate is not authorized.
- Root-relocation audit found that incremental unchanged detection previously compared only file SHA/Edge Cache, not stored `repo_root` and `absolute_path`. Added bounded 128-path PostgreSQL metadata lookup and require SHA + registered root + absolute path to match in both automatic snapshot batches and manual/explicit incremental paths. Same bytes at a new root now reindex and refresh PostgreSQL document identity fields plus Qdrant payloads. Added a pure root-identity matcher regression to the fixed local unit allowlist. The ignored service lifecycle test now verifies: rejected old-root invocation leaves canonical PG/Qdrant state unchanged; relocating a seven-file fixture with one file absent reindexes the six retained files even though their SHA is unchanged, retires the absent document/points, validates every Qdrant point's project/namespace/document IDs, relative/absolute paths, root and SHA against PG; restoring the old root reindexes seven files and republishes the retired source with a fresh document ID.
- Follow-up concurrency audit found races in both document publication and stale-document deletion: a concurrent upsert_project could move the registered root after an old-root worker had analyzed/staged a document, or while old-root stale cleanup was preparing to delete a same-relative-path document already refreshed under the new root. Added one shared row-lock helper (SELECT ... FOR SHARE) on the registered ami.projects row. Document publication holds the lock inside the same transaction that writes document/chunk pointers; stale cleanup holds it through Edge Cache/liveness checks and the PostgreSQL document delete, then commits before Qdrant network cleanup while retaining the per-document advisory lock. If relocation commits first, old-root publication/deletion fails closed; if the index mutation locks first, the root update waits until its PostgreSQL transaction commits. The outer Qdrant compensation/cleanup-marker protocol remains authoritative. RegisteredProjectRootChanged is classified as recoverable source-generation drift, invalidates stale queue manifest/cursor and triggers bounded fast retry rather than infrastructure backoff; a pure maintenance-classifier regression was added to the fixed local unit-test allowlist. The ignored PG/Qdrant lifecycle test checks both row-lock orderings and rejects old-root stale deletion while preserving the new-root Edge Cache revision, PostgreSQL document and Qdrant generation without creating a cleanup marker. No new grants or schema changes; the existing least-privilege writer's UPDATE(ami.projects.updated_at) privilege satisfies PostgreSQL's requirement for row-locking SELECT. Static checks pass; integration test remains unrun while Governor admission is closed.
- The same lifecycle test now includes a deterministic source/chunk oracle invoked after each lifecycle state. It independently analyzes the fixture filesystem, compares exact source path set, SHA/size/line count/content and root/path metadata to PostgreSQL, compares ordered chunk indices/totals/line+byte spans/metadata/source-sliced content, maps each PostgreSQL chunk point ID to Qdrant, and validates Qdrant scope/document/path/SHA/chunk payloads plus namespace- and collection-wide exact point-set equality. This is source/test implementation only; service acceptance is still pending.
- Guarded release source now acquires the shared indexer lock unconditionally, stops candidate maintenance before rollback pointer changes, reacquires/holds the lock through previous-service restart and executable verification, and fails closed on stop/lock/restart errors. Inherited FD7 lock ownership is verified by the release contract script at source/test level, but that contract proof has not been run in this session. No release command or service restart was performed.
- Owner clarified that `chimera-pq` is an unfinished/deferred project and is outside the active Stage 2 scope. No Chimera source, root registration, PostgreSQL rows, Qdrant points or `.env` records were changed or cleaned.
- Full Stage 2 acceptance remains blocked: the pure local indexer test suite must pass after Governor admission opens; the canonical full-system proof manifest is empty and no disposable PostgreSQL/Qdrant service backend is authorized by the current project proof policy, so no service-backed lifecycle proof has been run. Do not bypass that gate or close Stage 2 on static checks/self-indexing alone. Continue source audit and then execute the allowed pure test route when admission is open.
- 20:27 MSK external-role continuation, bounded slice `IDX-S2-CACHE-ROOT-GUARD-01`: found that unchanged-source Edge Cache repair could write after project-root relocation or path-policy change because it bypassed the registered-root guard used by document publication/stale deletion. Production repair now uses `lock_project_repo_root_for_index_mutation()` under `FOR SHARE` for actual cache writes, re-hashes the source while the root lock is held, revalidates current path selection/policy, and commits the one-document cache repair before releasing the lock. A matching cache revision still validates the source and causes no write. Missing/symlinked source, root drift, and policy drift are classified as recoverable source-generation changes. No schema/grant/Qdrant/canonical PostgreSQL change. The ignored `manual_full_incremental_index_batches_and_publishes_real_vectors` lifecycle test now covers old-root rejection/no cache row, new-root repair, policy-drift rejection/no cache write, and repair after policy restoration. Pre/post role audit reports: `notes/INDEXER_EDGE_CACHE_ROOT_GUARD_AUDIT_2026-11-09.md` and `notes/INDEXER_EDGE_CACHE_ROOT_GUARD_POST_AUDIT_2026-11-09.md`. Follow-on source audit of manifest/cursor recovery, final inventory, stale cleanup/replay and global Qdrant point-ID uniqueness found no new source defect; those subareas are PASS at source level only. Post-audit: Architecture/Data/Security/Maintainability PASS at source level; Adversarial QA/SRE REVIEW until ignored service test and fault-injection proofs run; Performance REVIEW until comparable baseline; Independent Acceptance BLOCKED. Static `rustfmt --check`, `bash -n`, `git diff --check`, and `agent_preflight.sh --json` PASS. `maintainability_gate.sh --json` must be refreshed after this status update, followed by `implementation_status_sync_guard.sh --json`. No Cargo tests/build, ignored PG/Qdrant proof, release, service restart or production-data mutation; Governor heavy/infrastructure admission remains closed.
- Live checkpoint 20:26:54 MSK: maintenance PID `3140807` remains active. Automatic refresh completed `ok` with 2 scopes scanned, 10 changed files, 2 pending, 5 root issues recorded, 0 blocked roots, 0 failed scopes, and `budget_exhausted=true`; `last_error=null`, `consecutive_failures=0`. Observer currently reports 6 watched roots and `dirty_roots=1`. The current skip list contains 5 missing roots; inventory counts 8 available/3 unavailable belong to the last full reconciliation at 15:41 MSK and are stale. `docs/IMPLEMENTATION_STATUS.md` reached 1685/1685 chunks before this update; the next bounded pass continues automatically. Governor remains observe-only/throttled (heavy=false, infrastructure=false, I/O=true; CPU/RAM budgets unknown; CUDA EP unavailable). Stage 2 remains PARTIAL; do not stop maintenance or bypass test/proof gates.

## Indexer deployment — live release 2026-11-09 02:23 MSK

- Guarded owner-authorized limited release completed: immutable release `20261109-022311-03370269eb72`, fingerprint `03370269eb72`, Git HEAD `50ef0d7cb012921f4440a651682d08869f03c1b1`, source-tree SHA-256 `76db65c02b59b73471d7dcfeff8876f26bddd7bc7db360bacd59e4756450e648`, binary SHA-256 `cba6fb787b669104032aed2a58880bb2ab75d4efe8d269bdfc5029f24fbd4600`.
- Both live daemons execute the same immutable binary: observe PID `831091`, maintenance PID `841497` after the live graceful-stop/restart check. `/proc/<pid>/exe`, `current`, release `VERSION`, and SHA-256 agree. Rollback was not invoked; the prior immutable release remains available.
- Release scope was deliberately limited to `owner-authorized-local-indexer-unit-plus-qdrant-point-id-and-api-key-isolated-integration`. `scripts/test_local_indexer_unit.sh`, Qdrant HTTP retry/auth probe, isolated Qdrant API-key proof, full Qdrant point-ID integrity/quorum/partition/recovery/load proof, release contract, maintenance shutdown contract, release idle-window proof, and MCP `tools/list` 17/17 passed. The canonical full-system proof manifest remains empty; this is not a full-system maturity or Stage 1 acceptance.
- Live post-cutover acceptance: dedicated least-privilege `ami_indexer` writer session for maintenance PID `841497` is visible; `verify_postgres_indexer_writer_runtime.sh` passes. Qdrant authenticated request returns HTTP 200 and unauthenticated request HTTP 401; private-network and loopback-only boundary passes. Existing PostgreSQL writer password and Qdrant API key were preserved; no credential rotation.
- Post-release maintenance observation: code-index passes completed at 02:24:27, 02:25:28, 02:26:28, 02:27:27 and 02:28:27 MSK across the two current-release maintenance PIDs. Latest job state is `ok`, `consecutive_failures=0`, `last_error=null`; latest pass reports 15 scopes scanned, `changed_files=0`, `pending_changed_files=0`, `roots_blocked=0`, `scopes_failed=0`, `budget_exhausted=false`; observer `dirty_roots=0`. No `tuple concurrently updated`, panic or failed-job event was found in the sampled post-release journal.
- Live graceful-stop post-audit on the new binary: a stop requested after a completed no-change pass exited normally (`ExecMainStatus=0`); worker and observer both recorded `stopped`, `dirty_roots=0`, and `verify_maintenance_quiesced.sh` passed. Observer shutdown timestamp was 42,905 ms later than the final code-index completion timestamp. Maintenance was restarted as PID `841497` and reverified on the same binary. This validates the idle-pass shutdown path; bounded cancellation during a deliberately slow in-flight large-file publication remains a separate open proof.
- Resource Governor sampler is now live on the new maintenance binary. Telemetry schema v4 reports `provider_state=Partial`, NVIDIA NVML sees the RTX 4070 Ti SUPER, while policy remains `enforcement_state=observe_only`; CUDA execution provider is unavailable, CPU/RAM budgets remain unknown under partial cgroup inputs, and heavy-task/infrastructure admission stays closed. No runtime limits or GPU inference were enabled.
- Observe serves `/`, `/api/dashboard`, `/metrics` and `/api/snapshot` with HTTP 200. `/healthz` remains HTTP 503 because the SLA snapshot has `parser.coverage_ratio=0.0` (critical) and three stale accuracy proofs (`cross_project_leakage`, `symbol_precision`, `semantic_precision`) marked `unknown`. The parser finding is specifically the historical `latest_index_project=bug_bounty` snapshot: one 11,701,953-byte JSON file, `ast_eligible_files=1`, `files_with_ast=0`, `files_with_lexical_fallback=1`, `files_without_ast_support=0`, 2,567 chunks, zero symbols. `src/indexer.rs` intentionally limits Tree-sitter analysis to 512 KiB, so the large file used bounded lexical fallback; the 0.0 is one latest-project metric, not corpus-wide coverage across all 15 scopes. Next-team work should qualify bounded/streaming JSON structural parsing or publish per-project plus corpus-aggregate AST-eligible coverage; do not raise the 512 KiB limit without memory proof, lower thresholds, substitute production projects into fixture proofs, or hand-edit observability state.
- The runtime/binary prerequisite for the next team's bounded work is now satisfied. Stage 1 remains `IN_PROGRESS`; the limited release does not close the stage, clear the parser/accuracy blockers, or authorize truth/authority promotion. The second team may begin its assigned scope with these residual blockers explicitly visible.

## Previous indexer deployment — live release 2026-11-09 01:03 MSK (superseded 02:23 MSK)

- Guarded owner-authorized limited indexer release completed: immutable release `20261109-010123-4cabcd32cd48`, fingerprint `4cabcd32cd48`, Git HEAD `50ef0d7cb012921f4440a651682d08869f03c1b1`, source-tree SHA-256 `4c5c6a54b157de6bb9a7336d72d17b925de85903ff5ca447d676937b01b3a6bf`, binary SHA-256 `955c611e9a2cf3caa26680f7d5415411799a014799657f64250f6278c70fd4d5`.
- Both live daemons execute that exact immutable binary: observe PID `623816`, maintenance PID `624705`; `/proc/<pid>/exe`, `current`, candidate `VERSION` and SHA-256 agree. The previous split between maintenance and observe releases is resolved.
- Release scope was limited to `owner-authorized-local-indexer-unit-plus-qdrant-point-id-and-api-key-isolated-integration`; the canonical full-system proof manifest remains empty. Local indexer unit filters, Qdrant API-key proof, full PostgreSQL/Qdrant point-ID proof (three-peer quorum/partition/recovery and load), graceful shutdown/recovery fixtures, release contract, and MCP tools/list 17/17 passed.
- Live post-cutover acceptance: dedicated `ami_indexer` writer session tagged `amai-indexer-writer:624705` is visible; read-only writer/ACL verifier passes; authenticated Qdrant request HTTP 200 and unauthenticated HTTP 401; loopback/private-network boundary passes. Existing PostgreSQL writer password and Qdrant key were preserved; no credential rotation.
- Extended observation through 2026-11-09 01:21:46 MSK: maintenance and observe remained active; automatic code-index refresh completed every 60-second interval from 01:03 through 01:20, with no `tuple concurrently updated`, panic, or failed-job event in sampled logs. Automatic memory extraction completed at 01:07, 01:12 and 01:17. Six current-PID maintenance jobs remain `ok`, `consecutive_failures=0`. The next scheduled consolidation cycle is still required for acceptance.
- Observe is not health-green: `/` and `/api/dashboard` HTTP 200, `/healthz` and `/metrics` HTTP 503 due one parser-coverage critical and three stale accuracy proofs. Accuracy refresh was attempted using the checked-in manifest but failed closed before retrieval because fixture projects `project_alpha` and `project_beta` are absent from the live project registry; no new proof snapshot was written. Do not substitute production projects blindly: the suite requires fixture-specific `src/lib.rs`, `shared_runtime_marker`, and `alpha_runtime_summary` assertions.
- At the 01:03 checkpoint, parser coverage critical reflected a historical `bug_bounty` JSON-only index snapshot from 2026-10-29 (`files_with_ast=0`, lexical fallback=1). The current 15-scope no-change maintenance pass did not publish a new project-index snapshot. Do not lower SLA thresholds or rewrite observability state manually. At that historical checkpoint Stage 1 remained `IN_PROGRESS` and second-team handoff was not yet accepted; this is superseded by the 02:23 limited release above, which permits bounded next-team work while keeping Stage 1 and parser/accuracy blockers open.

## Resource Governor / динамическое использование оборудования (2026-11-08)

- Архитектура и целевые правила: \`docs/RESOURCE_GOVERNOR_DASHBOARD_INTEGRATION_DESIGN.md\`; 10% configurable reserve, абсолютный RAM/VRAM headroom, host-wide adaptive/manual budgets, fast emergency + slow optimizer, безопасные batch boundaries.
- Реализовано в source: read-only Linux procfs/PSI/cgroup v2 snapshot; прямой NVIDIA NVML provider с per-device UUID/name/VRAM total-used-free/GPU utilization; live test на RTX 4070 Ti SUPER PASS. Resource snapshot schema v3 сохраняет quota+usage каждого конечного cgroup ancestor для корректного учёта shared CPU quota.
- Source содержит независимый 1-second sampler; после guarded release `20261109-022311-03370269eb72` он live работает в maintenance PID `841497` и пишет `state/maintenance/resource-governor-telemetry.json` / `resource-governor-policy.json`. На последнем sample provider state `Partial`; NVML обнаруживает RTX 4070 Ti SUPER, но CUDA Execution Provider недоступен. Policy остаётся `observe_only`, `heavy_task_admission_open=false`, `infrastructure_admission_open=false`; enforcement не включён.
- Phase 2 policy engine реализован и локально протестирован в observe-only: adaptive/manual; manual CPU percent/cores caps; computed CPU/RAM/per-device VRAM budgets; 10% reserve + absolute RAM/VRAM headroom; CPU учитывает host load, все finite ancestor quotas/usage и cpuset; PSI вызывает быстрые снижения/закрытие admission; восстановление ограничено 2% capacity/sample; stale/unknown inputs fail-closed. Dashboard отображает свежие computed budgets, причины, GPU runtime status и границу observe-only.
- Незакрытые входы: PostgreSQL/Qdrant/NATS fast saturation probes ещё не подключены, поэтому infrastructure gate и общий heavy-task admission остаются fail-closed даже при рассчитанных локальных CPU/RAM budgets. I/O PSI gate присутствует, но отдельный throughput governor ещё не реализован. Threshold/recovery values — кандидатные, live pressure qualification не выполнена.
- GPU embeddings пока НЕ используют видеокарту: текущий статически слинкованный ONNX Runtime сообщает CUDAExecutionProvider unavailable; FastEmbed CUDA session registration и фактический GPU inference proof отсутствуют. NVML VRAM budget — только telemetry, GPU admission закрыт; CPU остаётся фактическим backend.
- Не реализованы: ROCm per-device provider, инфраструктурные probes, Phase 3 Amai-only control backend и safe admission/concurrency/batch enforcement. Runtime enforcement остаётся выключенным. Никаких production service/cgroup limits не меняли.
- Локальная проверка этого среза: cargo check --all-targets --offline --locked PASS; resource_governor + resource_governor_policy + dashboard card tests 22/22 PASS; targeted rustfmt и git diff --check PASS. Полный Clippy/maintainability/status gates и финальный post-audit ещё выполняются. Не считать Resource Governor готовым/активным.

## Текущая граница startup/security (2026-11-08; supersedes older graph-first MCP notes)

Публичный `amai_continuity_startup` выдаёт строгий ExecCtl-only summary. Graph tree/ledger/validation,
raw required-task refs, evidence IDs/snippets и owner session/thread identifiers исключены из MCP
public response и persisted `.amai/continuity/project-chat-startup-state.json`.

Graph-first projection остаётся shadow/operator read model и проверяется только по явному local CLI
startup payload в isolated graph proof. Persisted runtime artifact хранит только
`required_task_refs_summary.count`, `integrity_status`, `graph_validation_status` для fail-closed gate
parity; tree/ledger legacy fields остаются `null` placeholders. Contract v22 перечисляет эти три пути
в `runtime_state_artifact.private_runtime_summary_fields`, но не в public `required_summary_fields` или
`restored_obligations`.

Это не graph truth promotion и не admission principal/ACL или snapshot-consistency. Старые dated notes
ниже о graph tree/ledger в startup summary/runtime artifact — исторические записи, superseded этой
границей от 2026-11-08.

## Зачем нужен этот документ

Этот документ нужен не для общей архитектуры и не для длинных рассуждений.

Он нужен на один простой вопрос:
- что уже сделано;
- что сейчас в работе;
- что ещё не сделано;
- какой этап следующий.

Агент не должен вычислять это сам по всему корпусу документов.

Для любой работы над code indexer/retrieval/Qdrant/performance/benchmark этот status snapshot читается вместе с обязательным нормативом `docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md`, машинным реестром `config/indexer_world_class_targets.toml`, каноническим vector profile `config/amai_vector_retrieval_targets.toml`, Skill и `notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md`. Этот файл отвечает за фактический implementation status; норматив и TOML — за target thresholds/status; Tracker — за индексерные evidence и текущую очередь. Не смешивать эти роли и не считать target достигнутым по одному факту его наличия в документации.

## Как им пользоваться

Если агент впервые заходит в проект, порядок такой:

1. Прочитать `AGENTS.md`.
2. Обновить machine-readable preflight snapshot:
   - `./scripts/agent_preflight.sh --json`
3. Прочитать `docs/AGENT_START_HERE.md`.
4. Прочитать этот файл.
5. Только потом идти в `ARCHITECTURE`, `OPERATIONS`, `AMAI_GLOBAL_MEMORY_ROADMAP` и частные планы.

Простое правило:
- этот файл отвечает на вопрос `где проект сейчас`;
- roadmap отвечает на вопрос `куда проект идёт`;
- architecture/operations отвечают на вопрос `как устроен текущий baseline и какие у него законы`.
- для значимого stage-close machine-readable след maintainability gate лежит в `.amai/onboarding/project-maintainability-gate-state.json`.
- для значимого обновления этого файла обязателен passing `./scripts/implementation_status_sync_guard.sh --json`.
- checkbox этапа закрывается после полного применимого внутреннего test/proof bundle и проверки затронутых shared contours; внешние бенчмарки не входят в pre-release gate.
- если актуальный внутренний benchmark/proof contour публикуется на dashboard, перед stage-close перепроверяется соответствующая dashboard surface; старые external benchmark artifacts не считаются текущим release evidence.

## Как агент должен работать с этим файлом

Любой агент должен использовать этот файл как главный быстрый status snapshot.

То есть:
- не вычислять статус проекта по косвенным признакам;
- не пытаться понять прогресс только по коду или по случайным кускам roadmap;
- сначала открыть этот файл;
 - если изменение stage-based или затрагивает critical zone, сначала ещё пройти `./scripts/maintainability_gate.sh --json`;
- при желании не вручную, а через `.amai/onboarding/project-agent-preflight-state.json`;
- потом открыть нужный этап по checkbox-ссылке;
- затем открыть matching section в `IMPLEMENTATION_GATES.md`;
- не ждать, пока пользователь отдельно напомнит про обязательный внутренний proof из подходящего bundle;
- перед stage-close сверить, что прогнан весь подходящий внутренний test/proof bundle, а не только один удобный blocking-proof;
- перед stage-close отдельно проверить dashboard-card/snapshot для актуальных внутренних contours, которые туда публикуются;
- не запускать external datasets/scorers/judges до product readiness и явного post-readiness решения владельца;
- и только потом идти в профильный документ и в код.

В терминах decision tree:
- это не корень;
- это ствол;
- отсюда агент уходит в нужную ветвь работы и сюда же возвращается после каждого значимого подшага.

## Каноническая лестница реализации

Именно этот файл считается `SSOT` для порядка работ.

Здесь агент обязан проверять не только `что уже сделано`, но и `с какого уровня вообще
разрешено начинать текущую работу`.

Для `Amai` лестница такая:

1. фундамент:
   - truth/source-of-truth;
   - memory fabric;
   - continuity;
   - working state;
   - task / commitment truth;
   - restore semantics;
   - provenance и scope boundaries;
2. механика продолжения работы:
   - startup;
   - handoff;
   - reconnect;
   - delivery / client surface transitions;
   - новая чистая рабочая поверхность;
3. доказательные и объясняющие надстройки:
   - benchmark/eval;
   - scientific queues;
   - explainability;
   - forecast;
   - probabilistic/statistical advisory layers;
4. поверхности показа:
   - dashboard;
   - compare surface;
   - onboarding wording;
   - operator hints;
   - human-readable summaries.

Жёсткий закон:
- верхний слой нельзя полировать как отдельную workline, пока нижний слой не выровнен;
- scientific contour не заменяет основную Stage-лестницу и не даёт shortcut вокруг foundation;
- surface/dashboard работа допустима только как:
  - синхронизация после изменения нижнего слоя;
  - или исправление явной truth-путаницы в уже materialized surface.

Что считается нарушением лестницы:
- dashboard-first polish без изменения foundation/delivery/proof слоя;
- user-facing claim раньше machine-readable контракта и proof lane;
- попытка сделать scientific overlay “вторым roadmap”;
- попытка трактовать advisory/read-only surface как самостоятельный truth-layer.

## Текущий общий статус

### Общая оценка

Проект находится в состоянии:
- сильный current-state baseline уже materialized;
- target-state memory fabric уже хорошо спроектирован;
- кодовая реализация target-state уже начата по этапам;
- `Этапы 0-10` закрыты по текущему internal status checklist и fresh proof bundle;
- prior MCP matrix / observability red-state закрыт: strict-heavy preflight, explicit failed-run artifact и clean rerun proof bundle materialized;
- текущий implementation focus не отменяет foundation-first лестницу:
  scientific reinforcement overlay, status-truth и surface-sync работа допустимы только поверх уже
  выровненных foundation/delivery contours, а не как отдельная dashboard-first линия;
- свежий эксплуатационный verdict по любому `closed / green / materialized` claim берётся только из matching proof bundle, dashboard/raw lane и machine-readable artifact, а не из старой формулировки в этом файле.

### Текущая политика инструментов и внешней оценки — 2026-10-22

- `Ollama` / `Gemma` удалены из используемого workflow. Не запускать локальные Gemma/Ollama review, split-planning или judge scripts; их недоступность не является blocker.
- External benchmark datasets, external judges/scorers, official upstream parity и external adapter/harvest suites не используются до достижения internal product readiness и отдельного явного решения владельца.
- До product readiness обязательны внутренние проверки: isolated full test suite, compilation/formatting, scope/isolation and negative-path proofs, local memory-task matrix, applicable local accuracy/performance/cold/load checks, install/bootstrap/restore and documentation/gate consistency.
- Старые external benchmark artifacts and notes are historical/deferred only; они не доказывают текущую готовность продукта и не блокируют её. До отдельного разрешения не скачивать датасеты, не запускать external harnesses и не обновлять их evidence.
- Retrieval policy `minimum_semantic_similarity = 0.80` и `semantic_preferred_fraction = 0.33` — текущие operational defaults, проверяемые внутренними regression contours; внешняя calibration намеренно отложена и не заявляется.

### Сквозной архитектурный аудит — 2026-10-22 (in progress; не stage-close)

Этот аудит не закрывает новые этапы и не меняет checkbox-статусы `Этапов 0-10`. Он проверяет реальные lifecycle/quality gaps поверх существующего baseline.

Подтверждённые remediation changes в рабочем дереве:
- `src/consolidator.rs`: автоматическая decay/dedup/compaction больше не должна ослаблять защищённые `raw_capture` / `operator_write` / `verified_write_back` memory cards/items; card dedup использует полную identity/provenance partition вместо hash только по тексту; item compaction сохраняет policy, scope, ownership, evidence и temporal/import metadata. Есть regression coverage на защищённые и обычные дубли.
- `src/mcp.rs` + `src/memory_vectors.rs`: `amai_memory_recall` объединяет scoped PostgreSQL lexical hits с semantic-only Qdrant candidates; каждый vector hit повторно валидируется по PostgreSQL scope/lifecycle; semantic score выводится в ответе; ошибка policy/vector слоя сохраняет lexical fallback. Новая `config/memory_retrieval.toml` хранит runtime threshold и preferred fusion fraction.
- `amai_memory_remember` индексирует созданную карточку напрямую по UUID, поэтому backlog старых pending cards не должен лишать новую запись немедленного vector indexing.
- `src/indexer.rs` больше не индексирует `.amai` runtime state; обычный namespace reindex сначала отсоединяет прежние PostgreSQL Qdrant links и очищает соответствующие Qdrant points, чтобы orphan vectors не занимали top-k после повторной индексации.

- Indexer reliability recovery — 2026-11-05, in progress:
  - Live maintenance still runs the 2026-10-24 release binary; observed RSS was 14.9 GiB, the automatic code-index job repeatedly exceeded its 1,800-second deadline, and the Hermes queue cursor has not advanced since 2026-10-30.
  - Source hardening now limits ONNX intra-op threads through optional AMI_EMBEDDING_INTRA_THREADS (default 2, allowed 1–8), reduces inference batches to at most 4 chunks / 16 KiB of text, and avoids cloning the full parent chunk string when splitting oversized chunks.
  - cargo check --locked --tests --bin amai, rustfmt and scoped diff checks pass. Six targeted pure unit tests pass through scripts/test_local_indexer_unit.sh (fixed allowlist, environment scrubbed, offline Cargo, no DB/service credentials, 8-GiB memory cap); the full suite and canonical integration/proof runner remain unexecuted/unavailable.
  - A limited owner-authorized release (fingerprint eb4edb8d668b; local indexer unit tests + MCP tools/list smoke only) is active. amai-observe responds HTTP 200 at `/` but `/healthz` remains down (critical=1, unknown=3, stale-cache transitions), a separate issue. amai-maintenance now runs PID 2756792; worker/filesystem-observer/index-job state all match that PID and report running with zero consecutive failures. The active bug_bounty/continuity evidence file is 2.9 MB / 65,799 lines / 3,643 chunks; new batch processing reached 544/3,643 chunks in about four minutes at about 1.02 GiB RSS (old process peaked at about 18 GiB). The durable cursor has not advanced yet because the file is still in progress. Full file publication and completion before the 1,800-second job deadline remain to be verified; per-document and process-wide memory budgets remain unresolved. See docs/CODE_INDEXER_RELIABILITY_REMEDIATION_2026-11-04.md and notes/L3_INDEXER_ANALYZE_FILE_LIFETIME_AUDIT_20261105.md.
  - Qdrant point-identity integrity audit — 2026-11-07, in progress: staged code-index and memory writes now use Qdrant 1.17 `UpdateMode::InsertOnly`, strong write ordering and post-write majority-read verification of exact payload + reserved SHA-256 vector fingerprint. A runtime version gate rejects Qdrant <1.17/unknown versions; each target collection must satisfy `write_consistency_factor >= floor(replication_factor/2)+1`. PostgreSQL ownership is guarded by a global partial unique index on `qdrant_point_id` across code-index aliases, concurrent PG advisory reservations and preflight. The migration audits cross-alias duplicates without auto-repair and replaces the legacy alias-scoped key. Latest isolated runner `scripts/proof_qdrant_point_id_integrity.sh` passed all twelve PG16/Qdrant 1.17 integration tests (global uniqueness/idempotence, concurrent migration race preserving legacy guard, pre-existing ID, exact TOCTOU InsertOnly collision including same payload/different vector, same-owner idempotence, PG two-writer, same-physical aliases, unavailable-Qdrant rollback, in-flight cancellation, actual durable-marker replay after simulated post-ack process death, memory/code separation and synthetic load). Latest artifact: `target/qdrant-point-id-proof/20261107T082639806771425/`. Synthetic contour includes same/distinct bursts 2–4096, distinct open-loop 32–4096, Zipf 16-key open-loop 128–4096 and 60s/10k-operation soak; latest soak 166.63 ops/s, 0 rejects, p50/p95/p99/max 3,976/6,226/8,678/16,017 µs, actual peak 5 reservations with limit 32, Qdrant transport pool 3. These are isolated synthetic results, not indexer SLO or production capacity claims. Local allowlisted tests and `cargo check --all-targets --offline --locked` pass. **Stage 1 remains IN_PROGRESS; deployment blocker was subsequently cleared:** the old PIDs/binary in the preceding checkpoint were replaced by owner-authorized release `3452818cff8c`; both active daemons now pass the source/binary provenance verifier. The subsequent superseding evidence records read-only PostgreSQL index validity and complete ID reconciliation, and identifies the remaining 18-point unreferenced document plus the superuser runtime writer-role risk. The multi-node partition/replica proof is present in the isolated three-peer artifact. See the superseding deployment evidence below and `notes/QDRANT_POINT_IDENTITY_AUDIT_2026-11-07.md`. Indexer end-to-end SLOs (time-to-visible, queue age/catch-up, per-file and pipeline p50/p95/p99/max) remain `NOT_YET_BASELINED`; retrieval targets are not transferred to indexer.
- Qdrant point-identity audit — deployment superseding evidence 2026-11-07: source-bound isolated artifact `target/qdrant-point-id-proof/20261107T092729018297918/` and three-peer RF3/WCF2 cluster matrix PASS. Owner-authorized limited release `3452818cff8c` deployed at 12:35 MSK; active observe PID 3859733 and maintenance PID 3879783 now execute exact binary SHA256 `a683665e5412fc9304c1a1339ae8c63150370d01e776b9673720756eb70ca9b9`, source SHA256 `fdbe5c85e818ddc2644abb6ddbf9a8855a3f431a76256694ce3c3222b967ce84`; `scripts/verify_qdrant_point_id_writer_deployment.sh` PASS. A production PostgreSQL READ ONLY transaction confirms `ami.uq_ami_code_chunks_qdrant_point_id_global` is valid+ready, 788,818 non-null point IDs = 788,818 distinct, zero duplicates. Qdrant read-only confirms `code_chunks_active`→`code_chunks_v1` and `memory_cards_active`→`memory_cards_v1`, both green, RF1/WCF1, dimensions 768/384; code collection reports 788,836 points vs 788,818 PG pointers (18-point delta remains unexplained; no cleanup). Docker inventory: one PostgreSQL 16 and one Qdrant 1.17; both host listeners loopback-only. Source writer inventory identifies the guarded code writer, separate memory writer, test-only snapshot/restore writers; no other active host Qdrant socket writers observed at audit time. **Stage 1 remains IN_PROGRESS:** non-destructive explanation of the 18-point delta, final DB-authority/legacy/external-writer inventory, migration/bootstrap startup evidence and independent audit closure remain. No production records were mutated. Code-index SLO remains `NOT_YET_BASELINED`.
- Qdrant point-identity proof superseding test expansion — 2026-11-07: latest complete source-bound artifact `target/qdrant-point-id-proof/20261107T133517114962033/`, source SHA256 `b5b03ae95b61384f0d6db103b3049be1755afef2d52062bec6b0299eeca26e5d`; 14 isolated PG16/Qdrant 1.17 integration filters + four three-peer RF3/WCF2 fault/recovery phases PASS; bundled isolated app-role privilege-drift proof PASS at `target/qdrant-point-id-proof/app-role-20261107T133713979752388/`; shared/exclusive alias-lock cancellation and app-role ownership fail-closed regressions pass. The alias-independence integration test additionally remaps an alias after the writer pins the original physical collection, verifies post-stage revalidation rejects PostgreSQL owner publication, and confirms the staged point remains only as a cleanup-eligible orphan in the pinned collection. Durable cleanup marker v2 records the pinned physical collection; crash-replay after alias remap deletes only in that collection, leaves the rogue alias target untouched, rejects mismatched alias/physical markers, and retains legacy v1 decoding. Cross-project same-relative-path/identical-content regression allocates independent IDs, rejects spoofed cross-project hydration, and proves the global unique index rejects a second pointer owner while preserving the first; same-project identical-content move to a new relative path also allocates a distinct point ID. Synthetic same/distinct burst, open-loop and Zipf-hot-key contours through 4096 virtual clients plus 60s/10k open-loop soak PASS; 10,000/10,000, 0 rejects, 166.63 ops/s, p50/p95/p99/max 4.271/6.139/7.631/11.788 ms, DB/in-flight cap 8, peak reservations 4. Tail spike retained as observed; this is synthetic and not an approved SLO. Raw samples retained in 26 CSV files (520 KiB). This is not a production capacity or approved indexer SLO. The three-peer harness verifies actual leader-to-follower TCP reachability because Qdrant 1.17 can retain stale `Active` replica metadata after peer loss; with one live peer, the write fails closed either at WCF enforcement or at transport/DNS to a deliberately stopped follower after healthy leader/collection checks, and scoped recovery succeeds. The cancellation test binds a kernel-assigned ephemeral loopback port and keeps the listener open during the stalled RPC; the harness still reserves/checks 56338 as a closed legacy stub port; the guard rejects protected production Qdrant ports 56333/56334. The deployed release predates this source-bound runtime revision, which adds post-stage alias revalidation, shared/exclusive PostgreSQL alias-binding locks, and durable cleanup marker v2 with physical-collection pinning. `scripts/verify_qdrant_point_id_writer_deployment.sh` now requires binary markers for the shared alias lock, alias lock key, and pinned physical collection; the current debug binary contains them, but no release or restart was performed. The earlier byte-for-byte ELF section comparison applies only to the prior source revision and is not claimed as proof for this latest code. No production release or restart was performed. Production READ ONLY reconciliation found zero duplicate PG IDs; all 788,818 PG IDs exist in Qdrant, plus 18 Qdrant-only points for one unreferenced 18-chunk document `vendor/redox_users-0.5.2/Cargo.toml` (no PG document/chunk/outbox owner, no cleanup marker); no production cleanup performed. Runtime writer role `ami_admin` remains SUPERUSER/CREATEDB/CREATEROLE/REPLICATION/BYPASSRLS. A dedicated `ami_indexer` role contract is now implemented: bootstrap provisions only exact table/column grants and hardens role flags; `index_project_with_batch_limit` uses the dedicated DSN when configured; connection verifies user/password/database, role flags, no memberships, no schema/database CREATE, exact table-level SELECT/INSERT/DELETE allowlists, no table-wide UPDATE/TRUNCATE/REFERENCES/TRIGGER, no column UPDATE outside the exact allowlist, no sequence write privileges, no PUBLIC or role-specific default write ACLs, and no owned objects; isolated integration injects unexpected column UPDATE, table-wide UPDATE and PUBLIC default INSERT drift and verifies the connection refuses access until repair, then reconnects successfully; `AMI_REQUIRE_INDEXER_POSTGRES_DSN=1` blocks silent admin fallback. Isolated proof exercises reservation + global pointer insertion with the dedicated role. Production `.env` is not yet provisioned, so live daemon still uses `ami_admin`. Production `ami_app` is SELECT-only and the latest read-only catalog check found no elevated attributes, including BYPASSRLS; the earlier BYPASSRLS observation is stale. Bootstrap code now detects app-role SUPERUSER/CREATEDB/CREATEROLE/REPLICATION/BYPASSRLS/INHERIT drift, memberships in either direction, and role-owned objects; it repairs elevated attributes and memberships (owned objects fail closed, not auto-transferred). Dedicated `ami_indexer` provisioning also revokes global and schema-specific default table/sequence ACLs before applying exact grants; isolated test injects INSERT/USAGE default ACL drift and verifies repair. Runtime connection validation independently rejects default-ACL drift, table-wide UPDATE, and column UPDATE outside the allowlist. Latest full combined proof `target/qdrant-point-id-proof/20261107T133517114962033/`, source SHA256 `b5b03ae95b61384f0d6db103b3049be1755afef2d52062bec6b0299eeca26e5d`, passes all 14 PG16/Qdrant filters, all four three-peer RF3/WCF2 phases, and the bundled full-schema app-role regression. The cluster harness now waits for stable Raft convergence and all peer routes, maps gRPC ports for all peers, and sends fault tests to the elected leader; this fixed prior false failures when q1 was not leader. Latest 60s/10k synthetic run: 166.61 ops/s, 0 rejects, p50/p95/p99/max 5.147/16.490/22.461/38.009 ms; tail spike is retained, not smoothed or interpreted as SLO. Previous app-role tests verifying detection/repair through `scripts/proof_app_role_least_privilege.sh`. The code is not yet applied to production; both observed production privilege conditions remain unchanged. Production Qdrant remains unauthenticated on `agent-memory-index_default`; opt-in strict API-key support is now implemented and proven in disposable Qdrant (gRPC, REST api-key header, Prometheus Bearer metrics auth, mode-0600 generated key file, key fingerprint cache). Proof `target/qdrant-api-key-proof/20261107T133232527558313/` PASS. No production secret/config/service was changed. `compose.yaml` now defines a dedicated Qdrant network shared only with Prometheus (the `qdrant` DNS alias is preserved); both normal and monitoring-profile Compose configurations validate. The network cutover is prepared but not applied while maintenance is indexing a large file. Application-managed alias reconfiguration now takes an exclusive PostgreSQL advisory lock while staged code-index writes hold a compatible shared alias lock through Qdrant staging and PostgreSQL pointer commit; cancellation proof verifies the exclusive lock remains blocked during the RPC and becomes available after rollback. Direct out-of-band Qdrant API alias changes remain outside this lock protocol. Stage 1 remains IN_PROGRESS pending production provisioning/verification of the dedicated `ami_indexer` least-privilege role, app-role privilege repair, safe Qdrant network/API-authentication cutover, and independent acceptance. Indexer SLO remains `NOT_YET_BASELINED`.
- Qdrant point-identity Stage 1 — superseding implementation update 2026-11-08: Amai-owned credential provisioning/cutover is now implemented in `scripts/ensure_runtime_credentials.sh` and `scripts/amai_release.sh`. The provisioner creates 256-bit PostgreSQL writer/Qdrant secrets for missing/placeholders, aligns the writer DSN, atomically stores protected `.env` mode 0600, preserves valid secrets, and enables Qdrant strict mode only for a fresh install or a release whose binary SHA and PASS API-key proof provenance match. The guarded release stops maintenance under the indexer exclusion, backs up `.env`, activates and verifies authenticated Qdrant, runs candidate bootstrap for the dedicated PostgreSQL role, then switches/restarts/verifies; rollback restores the previous `.env` and observed Qdrant auth mode and leaves maintenance stopped if rollback cannot be verified. Stack/MCP/maintenance launchers clear inherited stale credential variables; legacy binaries defer strict auth. Fixture/static proofs and the read-only unauthenticated-runtime baseline PASS. **Not yet production-deployed or accepted:** active daemons still run legacy release `20261107-122935-3452818cff8c` (SHA256 `a683665e5412fc9304c1a1339ae8c63150370d01e776b9673720756eb70ca9b9`); `.env` strict Qdrant auth is still 0, Qdrant server has no API key, and the dedicated writer password remains a placeholder until guarded cutover. The private Qdrant network and loopback-only port bindings are live and read-only verified. The last complete point-ID proof predates the current worktree; a fresh source-bound full proof, guarded production cutover, deployed-binary/DB-writer verification, and current exact-set/alias audit remain mandatory. Stage 1 stays `IN_PROGRESS`; no Stage 2 transition.
- 2026-11-08 — live PostgreSQL writer provenance added: the dedicated writer connection sets `application_name=amai-indexer-writer:<maintenance PID>` after connecting and before role/ACL validation; the integration test asserts this tag. `scripts/verify_postgres_indexer_writer_runtime.sh` uses a protected temporary mode-0600 `.pgpass` (no DSN password in process argv), verifies direct writer-DSN identity/database, read-only role flags/membership/ownership/CREATE boundaries, and waits for the exact maintenance PID's session in `pg_stat_activity`. The release script invokes this after the deployed point-ID verifier. Syntax/static/fixture checks pass; this live check has not run because the current release is still legacy and production cutover is pending.
- 2026-11-08 — guarded-release quiescence: `maintenance serve` now handles SIGINT and SIGTERM, closes periodic-job admission through a gate, drains all already-admitted memory-extract/consolidation/quarantine/retention/artifact-cleanup runs without cancelling them, joins every periodic task, joins the code-index worker and filesystem observer, and writes final stopped state. `observe serve` uses Axum graceful shutdown for in-flight HTTP requests. `ensure_maintenance_shutdown_timeout.sh` computes systemd stop timeout from the maximum code-index/periodic runtime plus 300 seconds (currently 7,500s) and configures observe drain at 300s; release verifies worker/observer stopped state and zero `running` job states before Qdrant auth transition. `proof_maintenance_shutdown_contract.sh` PASS, including in-flight admission/drain and quiescence fixture checks. No live systemd drop-in or service state has been changed; the guarded release applies the drop-ins before stop.
- 2026-11-08 current-tree Stage 1 re-audit: current source fingerprint `d5d254ad3c9aa0d96879d172d4c2448b1fee7c92133323983ccca43ad02fff0f` differs from latest complete PG16/Qdrant 1.17 + RF3/WCF2 proof `target/qdrant-point-id-proof/20261107T200101901924957/` (`2d915ad9585b11db87e327f08ea55c0e71bc676387f65521f022083f177b7b15`); a fresh exact-tree proof remains mandatory and was not run under active maintenance load. Current local gates PASS: all-target Cargo check; Clippy with `-D clippy::correctness` (exit 0, 270 repository warnings); fixed local indexer unit allowlist; refreshed isolated Qdrant API-key proof `target/qdrant-api-key-proof/20261108T090042648247239/` PASS 1/1 with exact source-subset SHA-256 `5c94cc49b10548f1073b8a9e320917f33116bf535f83ad3bd8d284182e5da630`; resource provider 10/10; dashboard observe-only card 1/1; maintenance SIGINT drain 1/1; idle-window/shutdown/Qdrant cutover fixture proofs; targeted rustfmt and diff check. Read-only deployment verifier remains BLOCKED (24 binary/provenance checks) for observe PID 13430 and maintenance PID 13431 on legacy release `20261107-122935-3452818cff8c` / SHA-256 `a683665e5412fc9304c1a1339ae8c63150370d01e776b9673720756eb70ca9b9`. Runtime Qdrant is privately network-isolated with loopback-only ports, but has no server API key and accepts unauthenticated REST HTTP 200 (`AMI_REQUIRE_QDRANT_API_KEY=0`). The protected writer DSN directly authenticates as `ami_indexer` and its role/ACL checks pass, but no PID-tagged writer session exists; PID 13431 owns two PostgreSQL sockets whose sessions are `ami_admin`, so the active legacy daemon still uses the privileged admin identity. Maintenance PID 13431 remains active at ~181% CPU/~1.15 GiB RSS, with one dirty root and `automatic_code_index_refresh` running; the new idle-window gate blocks, and no stop/restart/release was attempted. Historical 18 Qdrant-only points remain unreconciled. A post-implementation rollback audit found that candidate bootstrap could change the PostgreSQL writer password before a later cutover failure; rollback now re-applies the restored previous writer credentials/role through the candidate bootstrap, verifies the previous DSN/ACL contract in identity-only mode, restarts only previously active services, and retains the protected `.env` backup if any restoration step fails. The release contract proof covers ordering and fail-closed restart behavior. Concurrent source-mutation handling is also being hardened: typed source revision/inventory drift now requeues with 100 ms first retry and bounded 3.2 s maximum backoff instead of the generic 60 s infrastructure retry; source SHA/size is rechecked after embedding and after Qdrant staging before PostgreSQL publication, with staged-point cleanup against committed PG IDs. Pure regression tests for source mutation/deletion, recoverable classification/backoff and truthful `retrying_source_change` state pass through the fixed `scripts/test_local_indexer_unit.sh` allowlist. `cargo check --all-targets --offline --locked` passes; Clippy with `-D clippy::correctness` exits 0 (267 repository warnings); targeted rustfmt/shell syntax/diff checks pass. Performance cost of two extra SHA-256 guards per changed file and the isolated PG/Qdrant fault proof for a mutation during the Qdrant RPC remain open. The active production daemon is still the old binary and does not contain these changes; no service or production data was changed. Stage 1 remains IN_PROGRESS; see `notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md` and `notes/QDRANT_POINT_IDENTITY_AUDIT_2026-11-07.md`.
- Semantic guard распознаёт code-identifier queries (`shared_runtime_marker`, `TypeName`, `module::symbol`) и требует точного case-insensitive совпадения в пути/содержимом даже при наличии lexical hits. `proof_accuracy` scoring contract обновлён до `retrieval-isolation-scoring-v3` и сравнивает идентификаторы без учёта регистра.
- MCP skill trigger/outcome/review требуют явный `project` + `namespace`; trigger сохраняет evidence basis; forget сохраняет переданную причину и source в append-only `memory_card_transitions`.
- Proof scripts, которые создают/изменяют DB state, получили `scripts/isolate_proof_environment.sh`: PostgreSQL/App DSN перенаправляются в `amai_test`, Qdrant collection/alias names получают `_test`, edge cache становится временным. Неисполненные proof-ы не считаются пройденными.
- Исправлена stale license note в `AGENTS.md`: `Cargo.toml` указывает `license-file = "LICENSE"`, а `LICENSE` и README говорят `PolyForm Noncommercial 1.0.0`.
- Client continuity lifecycle remediation (2026-10-22, working tree; не stage-close):
  - `src/atomic_file.rs` предоставляет owner-checked atomic replacement/removal, mode preservation, workspace-root confinement для scoped writes, file locks и directory sync.
  - `src/mcp.rs` отделяет helper checkout (`cwd`) от выбранного `AMAI_PROJECT_ROOT`, блокирует overwrite/remove изменённого Amai server entry по fingerprint, сохраняет несвязанные user settings и сериализует read-modify-write по target path.
  - `src/onboarding.rs` добавляет per-client/per-workspace install registry и lifecycle journal, resume только той же операции, workspace locks, canonical config identity, guarded disconnect и explicit `--client-wide` для shared user-global targets.
  - OpenCode managed plugin проверяется по точному ожидаемому renderer; `.disabled` / `.in-progress` markers fail-closed блокируют startup во время disconnect/recovery. Kimi Code использует стабильный tracked SessionStart dispatcher, private global registry и наиболее специфичную зарегистрированную workspace boundary.
  - `scripts/proof_client_continuity_lifecycle.sh` проверяет synthetic OpenCode connect/reconnect/disconnect, сохранение unrelated config, fail-closed user edit и конфликт двух Codex workspace на одном user-global config. Это artifact/lifecycle proof, не proof реального запуска в IDE.

Свежая проверка на этой итерации:
- Финальный `./scripts/test_isolated.sh` после clippy-driven refactor: 1,715 + 238 + 13 тестов, 0 failures (все тесты выполнялись в изолированном test contour).
- `cargo fmt --all --check`: pass.
- `bash -n` для всех 184 `scripts/proof_*.sh`: pass.
- `git diff --check`: pass.
- Свежий `scripts/test_isolated.sh --bin amai` после client lifecycle remediation: **1750 passed, 0 failed**; предыдущая единственная регрессия в Continue managed-file removal исправлена и подтверждена повторным полным прогоном.
- `cargo check --locked --all-targets`: pass после lifecycle implementation; остаётся один unrelated existing dead-code warning в `src/token_budget/token_budget_runtime_support.rs`.
- `cargo fmt --all --check`: pass; `bash -n` для затронутых hook/proof scripts и `git diff --check`: pass.
- 13 адресных тестов для atomic file ownership/symlink confinement, client config binding/fingerprint, legacy migration, lifecycle journal, workspace preflight, OpenCode ownership и Kimi config/hook: pass.
- `scripts/proof_client_continuity_lifecycle.sh`, `scripts/proof_client_auto_startup_opencode.sh`, `scripts/proof_client_auto_startup_kimi_code.sh`: isolated lifecycle/artifact proofs pass. Дополнительно `scripts/proof_client_auto_startup_opencode_live.sh` прошёл на установленном OpenCode 1.17.18: создана настоящая OpenCode server session через локальный API, возвращённый OpenCode `session_id` совпал с `ami.execctl_task_leases.owner_thread_id`, а disabled-marker negative control не вызвал повторный startup. Model request не отправлялся.
- После последнего status update `./scripts/agent_preflight.sh --json`, `./scripts/maintainability_gate.sh --json`, `./scripts/implementation_status_sync_guard.sh --json` и `./scripts/maintainability_stage_close_guard.sh --json`: pass. Guards подтверждают актуальность status/worktree trace; roadmap checkbox не закрывался. Final workflow signoff остаётся blocked startup execution gate до завершения required return task и настоящей Kimi Code session-проверки.
- Static scan не нашёл proof-скриптов, которые мутируют DB и не используют isolation helper. Это не заменяет runtime proof каждого применимого внутреннего скрипта; external benchmark scripts намеренно исключены из pre-readiness execution.

Оставшиеся блокеры аудита:
- `cargo check --locked --all-targets`: pass.
- `cargo clippy --locked --all-targets`: exit 0; lint output остаётся большим из-за existing dead-code/future-incompatibility debt; это не означает `clippy -D warnings`.
- `./scripts/proof_forgetting_consolidation.sh`: pass после последних изменений; immutable items пережили полный lifecycle.
- `./scripts/proof_auto_memory_extract.sh`: pass в `amai_test` — 1 raw event, 1 created memory item, 0 errors.
- `./scripts/proof_skill_production_grade.sh`: pass, включая runtime cross-scope authorization negative path.
- `./scripts/proof_memory_task_matrix.sh`: pass after the retrieval/indexer fixes; the proof script materializes compatibility metadata in `amai_test` before measurement.
- `./scripts/proof_accuracy.sh`: pass after the root-cause fix. The original `semantic_precision=0.250` exposed stale/runtime-state candidates and a case-sensitive exact-identifier scorer; namespace point cleanup, `.amai` exclusion, identifier-aware semantic filtering and scoring v3 now pass the local accuracy contour.
- `./scripts/proof_performance.sh` and `./scripts/proof_load.sh`: pass in the isolated internal contour.
- `./scripts/proof_cold_benchmark_self_contained.sh`: pass using a unique temporary repository/project root in `amai_test`.
- `./scripts/proof_cold_benchmark.sh`: environment-specific legacy proof not applicable because its configured sibling `../my_langgraph_agent` is absent; it is no longer a product-readiness gate. `./scripts/proof_cold_benchmark_canonical.sh` was intentionally not run because it materializes a remote Git repository pool; defer until product readiness and explicit authorization.
- `proof_workflow_before_report.sh` / `proof_before_report.sh` остаются blocked: шесть role-based решений сохранены в `.amai/continuity/specialist-role-decisions.json`, но `materialize_current_workflow_signoff_input.sh` отказывает, пока `startup_execution_gate` блокирует unresolved required-return task. Нельзя создавать фиктивную подпись; task-wide sign-off остаётся открытым до native Kimi Code SessionStart proof и завершения оставшихся lifecycle checks.
- OpenCode `session.created` hook имеет подтверждённый native headless-runtime proof с независимым OpenCode session ID, совпадающим lease owner и disabled-marker negative control; это не заявка на GUI/TUI UX. Kimi Code CLI отсутствует в текущем host (`kimi`/`kimi-code` не найдены), поэтому native SessionStart hook остаётся Tier-2. Codex/Continue/Cline lifecycle connect/reconnect/disconnect подтверждён изолированным proof, но native auto-start для них не сертифицирован. Required return task остаётся открытым до настоящей Kimi Code session-проверки.
- Шесть review lenses выполнены одним агентом по ролям архитектора, senior-разработчика, тестировщика, security, DevOps и независимого критика; это не шесть независимых людей. Подробные заключения: [`docs/CLIENT_CONTINUITY_REVIEW_2026-10-22.md`](CLIENT_CONTINUITY_REVIEW_2026-10-22.md). Отдельные подагенты/независимые подписи недоступны, поэтому formal specialist consensus не имитировался.
- Полный line-by-line review всех исходников/документов и полный runtime bundle применимых внутренних proof-скриптов ещё не завершены. External benchmark scripts исключены до product readiness; до завершения внутреннего аудита продукт не объявлять полностью готовым.

### Что уже точно сделано

Уже materialized и считается baseline:
- `continuity startup` как обязательный machine-readable front door;
- `agent preflight` как machine-readable doc/status front door;
- `working-state` baseline;
- `chat-start restore` baseline;
- первый durable `ExecCtl` contour:
  - `project_task_ledger`;
  - `pending_return`;
  - `active lease`;
- `PostgreSQL` как truth-source;
- lexical/symbol retrieval + semantic accelerator;
- install/bootstrap/onboarding контуры;
- client onboarding для `Hermes` теперь materialize-ит не только MCP config и `.hermes.md`, но и sticky project-bound profile, чтобы repo-scoped `Amai` startup подхватывался по умолчанию даже вне repo `cwd`;
- `Hermes` startup surface ужат до compact contract-pointer: `.hermes.md` и managed profile `SOUL.md` больше не дублируют длинный procedural startup-law и меньше раздувают prompt на слабых hostах;
- benchmark registry и measured matrix contours;
- live/proof/verify token separation;
- fail-closed startup contract;
- общий архитектурный target-state уже разложен в master-roadmap;
- compare-plan и task-plan уже встроены как частные модули общего roadmap.

## Что сейчас в работе

### Этап 1. Scope и identity control plane

Текущий честный статус:
- этап закрыт;
- stage-local control plane и companion retrieval / isolation / hostile contours прогнаны полностью;
- checkbox можно держать закрытым, пока следующий значимый change не откроет новый gap.
- refresh 2026-05-29: project/root binding contract уточнён после фикса nested-folder bug:
  path-based startup теперь должен резолвить child/descendant `repo_root` hint в уже bound canonical
  project, возвращать `ami.projects.repo_root`, auto-create `continuity` namespace при project upsert
  и fail-closed останавливаться на ambiguous parent hints вместо создания второго проекта по похожему
  имени подпапки.
- refresh 2026-05-29 22:39 MSK: root-binding fix доведён до registration path, а не только до
  startup/restore: `project register` теперь блокирует foreign exact/symlink/child `repo_root`
  claim, если hint резолвится в уже bound project. `proof_project_registration_canonicalization.sh`
  больше не зависит от host path `/home/art/Art`, сам создаёт canonical root/symlink/child probe и
  проходит вместе с `proof_project_relocation_contour.sh` после установки host `psql`.

Что уже materialized в рамках этапа:
- `workspace` truth-layer;
- `team` truth-layer;
- `transfer_policy` truth-layer;
- `import_packet` truth-layer;
- расширение `project register` через `workspace` и `visibility_scope`;
- расширение `relation add` через `project_link_type`, `relation_status`, `requires_approval`, `transfer_policy`;
- отдельный proof `./scripts/proof_scope_identity_control_plane.sh`.
- fail-closed surface guard `./scripts/scope_identity_surface_guard.sh --json`.

Что уже прошло:
- targeted Rust CLI tests на новые defaults и relation fields;
- `./scripts/proof_scope_identity_control_plane.sh`;
- `./scripts/scope_identity_surface_guard.sh --json`;
- `./scripts/proof_project_registration_canonicalization.sh`;
- `./scripts/proof_project_relocation_contour.sh`;
- targeted runtime coverage for child/relocated repo-root hints and automatic `continuity`
  namespace creation in `src/postgres/postgres_runtime_tests.rs` / `src/continuity.rs`;
- `./scripts/proof_hostile.sh`;
- `./scripts/proof_memory_task_matrix.sh`;
- `./scripts/proof_accuracy.sh`.
- `./scripts/proof_performance.sh` в полном режиме `warmup=3`, `iterations=20`;
- `./scripts/proof_cold_benchmark_self_contained.sh` как isolated repo-local cold proof без внешнего corpus;
- `./scripts/proof_cold_benchmark.sh` — environment-specific legacy proof, который требует `../my_langgraph_agent` и не является gate, если этот sibling repo отсутствует;
- `./scripts/proof_cold_benchmark_canonical.sh` — deferred external repo-pool evaluation (71 remote Git repositories); не запускать до product readiness и отдельного разрешения.
- `./scripts/proof_load.sh` как dashboard-visible hot-load contour.
- retrieval-side оптимизация scoped exact-document lookup в cold path с повторным полным benchmark bundle после правки.
- Historical/deferred only: `./scripts/proof_external_benchmark_env.sh` and `./scripts/proof_external_benchmark_adapter.sh` previously checked adapter/harvest readiness; do not rerun before product readiness.
- Historical record 2026-05-29: external benchmark unit drift was addressed in the legacy harness. This is not current product-readiness evidence and does not create a pre-release action.
  `ann-benchmarks` launch-marker assertion теперь берёт текущий `ann_qdrant_launch_marker()`,
  ANN HDF5 parser стабилизирует derived float metrics и сохраняет latency/QPS parsing даже без
  ground-truth dataset, возвращая `recall = None`; `cargo test --locked external_benchmark`
  прошёл `116 passed`.
- dashboard-check через `/api/dashboard` для четырёх benchmark-card:
  - `Hot Load Benchmark / latest_retrieval_load_hot` = `pass`;
  - `Hot Retrieval Benchmark / latest_retrieval_hot` = `pass`;
  - `Cold End-to-End Benchmark / latest_cold_path_benchmark` = `pass`;
  - `Accuracy / Isolation Verification / latest_retrieval_accuracy` = `pass`.
- external/Qdrant contour сейчас подтверждён raw-result lane, а не dashboard-card:
  - `benchmark_qdrant` в текущем `/api/dashboard` = `null`, поэтому dashboard-check для него сейчас неприменим;
  - Stage 1 использует разрешённый raw external harvest verdict вместо несуществующей карточки;
  - readiness/env contour = `ok`, adapter contour = `upstream_disabled_default_path`, что честно задокументировано и не маскируется под продуктовый regression.

Что подтвердило закрытие этапа:
- performance contour больше не блокирует stage-close:
  - canonical cold contour теперь `TARGET MET`;
  - свежий canonical raw-result: `P50 = 0.965 ms`, `P95 = 1.351 ms`, `P99 = 1.736 ms`, `Max = 2.149 ms`, `sample_count = 1105`;
- retrieval dashboard surface после полного rerun зелёная:
  - `Hot Load` = `pass`;
  - `Hot Retrieval` = `pass`;
  - `Cold End-to-End` = `pass`;
  - `Accuracy / Isolation` = `pass`;
- maintainability / closure guards на текущем worktree зелёные:
  - `./scripts/maintainability_gate.sh --json` = `PASS`;
  - `./scripts/maintainability_stage_close_guard.sh --json` = `checkbox_closure_allowed: true`.

Значит:
- stage-local proofs для scope/identity, hostile, memory/isolation и accuracy не дают права закрыть этап без полного performance contour;
- hot-load contour тоже нельзя пропускать, потому что scope/visibility влияют на retrieval-plane throughput и dashboard benchmark surface;
- cold-path тоже нельзя проверять только одной поверхностью: micro cold contour, proof full-cold contour и canonical `latest_cold_path_benchmark` обязательны вместе;
- self-contained cold contour теперь нельзя пропускать, если задача заявляет reproducibility/clean-machine story для cold benchmark: он не заменяет canonical large repo-pool contour, а страхует repo-local mandatory path без внешних repo-зависимостей;
- vector/Qdrant lane тоже нельзя пропускать, если touched surface задел retrieval/vector contour: обязательны внутренние `proof_memory_task_matrix.sh`, `proof_accuracy.sh`, scope/isolation и performance proofs; external adapter/harvest evaluation deferred until product readiness;
- любой stage-close benchmark теперь обязан идти в полном режиме, а не в smoke-режиме;
- свежий полный benchmark bundle прогнан и retrieval dashboard surface сейчас зелёная;
- полная функциональная готовность `Этапа 1` по roadmap и companion bundle подтверждена, поэтому этап считается `closed`.

### Что уже закрыто на уровне дизайна

Архитектурно уже закрыто и не должно обсуждаться заново:
- `graph-first` для task-memory;
- модульная типизированная память вместо одного generic store;
- `scope / identity` модель;
- provenance/evidence ladder;
- temporal truth;
- `workspace_restore_pack`;
- procedural memory как executable skill memory;
- safety/privacy/poisoning baseline;
- forgetting/consolidation/pruning;
- compare/benchmark plane;
- stage-gate и migration/kill-switch laws.

## Чеклист этапов

Ниже короткий чеклист всей последовательности работ.

Его смысл:
- агент не гадает, что уже закрыто;
- после закрытия этапа здесь просто меняется checkbox;
- это самый быстрый статус-срез по проекту.

- [x] [Этап 0. Зафиксировать новую общую модель memory fabric](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-0-зафиксировать-новую-общую-модель)
- [x] [Этап 1. Scope и identity control plane](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-1-scope-и-identity-control-plane)
- [x] [Этап 2. Typed memory envelope + provenance](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-2-typed-memory-envelope--provenance)
- [x] [Этап 3. Commitment / task graph](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-3-перевести-task-tree-в-commitment-graph)
- [x] [Этап 3A. Ранний procedural seed contour](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-3a-ранний-procedural-seed-contour)
- [x] [Этап 4. Workspace restore pack](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-4-собрать-workspace-restore-pack)
- [x] [Этап 5. Semantic + temporal memory strengthening](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-5-semantic--temporal-memory-strengthening)
- [x] [Этап 6. Multi-agent shared/private memory](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-6-multi-agent-sharedprivate-memory)
- [x] [Этап 7. Compare + benchmark plane](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-7-compare-and-benchmark-plane)
- [x] [Этап 8. Procedural memory](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-8-procedural-memory)
- [x] [Этап 9. Forgetting, consolidation, pruning](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-9-forgetting-consolidation-pruning)
- [x] [Этап 10. Governance, safety, evaluator loop](AMAI_GLOBAL_MEMORY_ROADMAP.md#этап-10-governance-safety-evaluator-loop)

### Status-truth audit overlay

Этот слой добавлен после cross-doc аудита документации.

Он нужен, чтобы `закрыто` не превращалось в поверхностную отметку:
- checkbox выше означает `internal stage closure зафиксирован в status snapshot`;
- свежий claim `работает / green / доказано` разрешён только после rerun matching proof bundle из `IMPLEMENTATION_GATES.md`;
- если fresh proof не прогнан в текущей рабочей линии, claim должен маркироваться как `proof-refresh-required`;
- если proof красный, checkbox и связанный `materialized` claim снимаются до root-cause, fix и повторного proof;
- если contour surfaced в dashboard, обязательно сверять dashboard-card с raw/source lane;
- если contour не surfaced в dashboard, использовать raw-result lane и прямо писать, что dashboard-check неприменим;
- external memory benchmark registry из `IMPLEMENTATION_GATES.md` описывает только future post-readiness evaluation; отсутствие external runtime/score/upstream parity не блокирует internal product readiness, но запрещает заявлять external benchmark-grade maturity.

Текущие audit findings, которые нельзя замалчивать:
- `AGENT_START_HERE.md` был устаревшим entrypoint и продолжал вести агента к `Этапу 8` / `Этапу 1`; это считается documentation source-of-truth defect, а не runtime feature gap.
- Старые `#L...` ссылки из checklist в roadmap дрейфовали и вели на неправильные разделы; checklist переведён на heading anchors.
- Stage 0-9 остаются internal-closed, но Stage 8-9 и scientific queues требуют fresh proof refresh перед любым новым публичным claim `green сейчас`.
- Stage 10 restored to fresh-green after the MCP matrix red-state/dashboard no-data defect was fixed and cleanly rerun.
- Queue 1 `materialized`: measured approval auto-approved when benchmark gates pass; human sign-off is not a separate gate.
- `KAN-style context-pack utility explain` уже зафиксирован в
  `AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md` как `Candidate Queue 4A`, но только
  со статусом `research_candidate / spec_only / not_materialized`; это docs/spec
  status, а не runtime materialization и не dashboard-visible contour.
- Queue 4 regression explain production-visible, но live measured regression quality ещё не достигнута из-за `insufficient_sample`.
- Queue 5 capacity forecast production-visible как forecast-only/read-only surface, но конкретные live window values (`history_points`, `sample_count`, measured/insufficient state) являются raw-result observation, а не долговечным status claim.
- Бесшовный host-side переход длинной multi-line рабочей линии в новую чистую рабочую поверхность по всем client/host средам остаётся главным product gap.
- Compatibility `memory search` bridge explainability теперь proof-backed: zero-hit/cache-hit path тоже печатает `Почему вошло` и `Почему часть не вошла`, а proof больше не использует stale release binary.

Fresh proof-refresh 2026-04-24:
- `./scripts/proof_procedural_benchmark.sh` — green.
- `./scripts/proof_forgetting_consolidation.sh` — green.
- `./scripts/proof_hostile.sh` — green.
- `./scripts/proof_memory_task_matrix.sh` — green.
- `./scripts/proof_benchmark_contamination_preflight.sh` — green.
- `./scripts/proof_mcp_task_matrix.sh` — green after strict-heavy contamination preflight and explicit failed-run artifact handling were added.
- `./scripts/proof_observability.sh` — green after dashboard `MCP task matrix compare` was revalidated from the fresh MCP matrix snapshots.
- Historical only (deferred): previous `proof_memory_external_benchmarks.sh` runs covered dataset prep and synthetic smoke; they are not current release evidence and must not be rerun before product readiness.

Historical/deferred proof record 2026-04-25 (not a current release gate):
- Historical/deferred record: earlier external dataset preparation and synthetic-smoke runs are retained as provenance only; external dataset runtime/score and upstream parity are future optional evaluation, not current product-readiness gates.
- Operational boundary observed during the rerun: MemoryAgentBench `accurate_retrieval` generated large prep artifacts (about 6.8 GiB across `cases.jsonl` and `requests.jsonl` for 2000 cases). This is acceptable prep evidence, but not evidence that a lightweight regular full benchmark/runtime lane is materialized.
- `./scripts/proof_observability.sh` — green for observability/dashboard guardrails, including Queue 4 `Regression explain` and Queue 5 `Capacity forecast` cards plus raw snapshot contracts. This refresh proves read-only/fail-closed surface presence, not measured regression quality or durable measured capacity quality.

Historical external benchmark records 2026-04-26 (deferred; not current release evidence):
- `./scripts/proof_memory_external_real_bounded.sh` — green for bounded, dataset-specific LongMemEval `longmemeval_s_cleaned` runtime+baseline-score evidence: limited real normalized requests, real `external-memory-run` predictions, completed runtime status, case metrics, retrieval-backed relaxed query retry, `external-memory-score` output, and repo-owned local semantic retrieval-evidence judgment over the ranked preview set.
- The bounded runtime metrics now include `answer_source_boundary` (`external_memory_answer_source_boundary_v1`) so retrieval-backed answers and fallback-scan-assisted answers are accounted separately; this is answer-source accounting, not semantic precision maturity.
- The bounded runtime metrics now also include `retrieval_relevance_boundary` (`external_memory_retrieval_relevance_boundary_v1`) so retrieved snippets are checked by a query-overlap proxy; this is retrieval relevance accounting, not gold-labeled semantic precision maturity.
- The bounded runtime metrics now also include `gold_answer_relevance_boundary` (`external_memory_gold_answer_relevance_boundary_v1`) so retrieved snippets are checked for lexical support of the benchmark `answer` label; this proves bounded gold-label data flow only, not semantic precision maturity. The current bounded proof keeps zero support cases blocker-visible instead of pretending answer-bearing retrieval has been proven.
- The bounded score output now also includes `official_scorer_boundary` (`external_memory_official_scorer_boundary_v1`) for the LongMemEval official scorer contract: upstream script paths, expected input fields, task types and `gpt-4o-2024-08-06` metric model are machine-visible, while live judge execution and upstream metrics reconciliation remain blocker-visible.
- The official scorer lane now has Rust-only `external-memory-official-judge` execution/log materialization (`external_memory_official_judge_execution_v1`) plus `./scripts/proof_memory_external_official_judge.sh`; it embeds the upstream LongMemEval answer-check prompt templates and keeps no-live, missing-key and non-official-model cases fail-closed without writing a synthetic live eval log.
- The official judge lane now also has local API-failure proof, `./scripts/proof_memory_external_official_judge_api_failure.sh`: fake HTTP 429/503 Chat Completions-compatible responses, HTTP 200 malformed/empty-choices/missing-content response-contract failures and a connection-refused transport path must produce blocked summaries, leave eval-results absent, classify the failure, and keep the dummy key value out of the summary even if a hostile fake error body echoes it. This is deterministic failure-contract evidence, not live provider evidence.
- The official judge lane now also fail-closes on non-official API endpoints by default: `https://api.openai.com/v1` is the required upstream base URL for official provenance, while local fake-provider proofs must opt in explicitly and now materialize non-official provenance instead of silently looking upstream-eligible.
- The official scorer lane now also has a bounded live-operator wrapper, `./scripts/proof_memory_external_official_judge_live_bounded.sh`, for the real `longmemeval_s_cleaned` artifacts. The current local run is blocked by missing `OPENAI_API_KEY`, proves `official_judge_api_key_not_materialized`, and deliberately leaves the official live eval-results log absent.
- The bounded live-operator lane now has a six-type variant, `./scripts/proof_memory_external_official_judge_live_balanced.sh`: it selects one raw LongMemEval record for each official question type, normalizes via `external-memory-prepare --source-path`, runs six Amai predictions, and then proves the same no-key official judge fail-closed boundary. This fixes the first-N sample gap where the first 3 cases covered only `single-session-user`.
- The provider-path diagnostic lane now also exists as `./scripts/proof_memory_external_provider_diagnostic.sh`. It keeps two truths separate: whether a configured OpenAI-compatible relay is live for the current client model, and whether that same relay actually exposes the official LongMemEval judge model/path. Fresh live diagnostic on June 1, 2026 against the current `codexcn.top/v1` path showed `responses` working for the current client model family while the relay catalog did not list `gpt-4o-2024-08-06` and `/chat/completions` still failed for both the official model (`503 model_not_found`) and an available GPT-5 family chat probe (`504 channel:response_time_exceeded`). This closes the earlier ambiguity: the relay can be live for Codex and still be incompatible with the official LongMemEval judge lane.
- Deprecated historical artifact only: a prior local Gemma judge lane and its output files remain in the repository for provenance. Ollama/Gemma are removed from the active workflow; do not run, refresh, or count those artifacts as current evidence.
- Deprecated external-benchmark semantic-judge artifact only: `./scripts/proof_memory_external_local_semantic_retrieval_judge.sh` depended on a local judge-provider lane and is not part of the current product workflow. Its historical contract is retained for provenance, but it must not be run or counted as current readiness evidence.
- Historical record 2026-06-05: an old bounded `proof_memory_external_real_bounded.sh` run recorded a negative ranked-preview verdict (`question_relevant_cases=0/3`, `gold_answer_supported_cases=0/3`). It is not current readiness evidence and must not be rerun before product readiness.
- Root cause found while materializing that local lane: shared `external-memory-run` no longer registers a nested synthetic `benchrt_*` project under `state/external-benchmarks/runtime/**/repo`. It now indexes the temporary benchmark runtime corpus into the already bound caller project plus the requested namespace, which keeps the repo-root binding law intact and removes the descendant-alias failure that blocked the new local balanced proof.
- The key-backed official judge guard now has a Rust-native secret non-persistence verifier: every regular file in the proof output directory is checked for the configured API key value, and any match is a hard proof failure. Local no-key proof still cannot exercise that branch without an authorized key.
- The no-key/offline official judge guard now also asserts that `[REDACTED_OFFICIAL_JUDGE_API_KEY]` is absent from default proof, missing-key bounded and balanced summaries; the marker is valid only when a materialized key value was actually removed from hostile fake-provider or key-backed response output.
- This artifact-hygiene guard is explicitly not a live/API success claim and does not advance official upstream scorer parity without an authorized live judge run.
- Rust regression coverage now also checks that no-live, missing-key and model-mismatch official judge summaries stay marker-free.
- The redaction marker definition is explicit in both Rust and shell proof surfaces, so future marker changes are audited instead of silently drifting across tests.
- The official scorer lane now also has Rust-only `external-memory-official-score` reconciliation (`external_memory_official_score_reconciliation_v1`) plus `./scripts/proof_memory_external_official_score_reconcile.sh`; it validates upstream-style eval-results JSONL and computes official-style metrics, but still does not prove live judge provenance or upstream parity.
- This is not full external benchmark-grade maturity: the proof is limited by `AMAI_EXTERNAL_MEMORY_REAL_LIMIT`, uses the internal exact/contains/abstention baseline scorer, and keeps official upstream scorer parity open.

Closed incident from the same audit:
- prior red run: `MCP task matrix p95_ms=26764.086 exceeds allowed 25000.000` while an unrelated heavy local inference process contaminated the benchmark window;
- prior dependent red: dashboard card `MCP task matrix compare` rendered `ещё нет данных` after the failed MCP matrix proof;
- fixed behavior: latency-sensitive MCP matrix proof now runs a strict heavy-process contamination preflight before deleting matrix snapshots, and `mcp_task_matrix` records gate failures into the observability payload before returning non-zero.

Historical/deferred external memory benchmark status-truth from the same audit (not a current product-readiness gate):
- fixed proof-harness defect: LoCoMo no longer passes as `10` empty cases with missing question/context/answer; converter now expands `qa[]` and renders `conversation.session_*` as context;
- materialized prep lanes: LongMemEval, MemoryAgentBench and LoCoMo have non-empty normalized cases and requests guarded by `proof_memory_external_benchmarks.sh`;
- materialized command-contract smoke: `external-memory-run` and `external-memory-score` are exercised on one synthetic exact-match case;
- materialized bounded real runtime+score lanes: LongMemEval `longmemeval_s_cleaned`, AMA-Bench `ama_bench_manual`, and MemoryAgentBench `memoryagentbench_conflict_resolution` plus `memoryagentbench_long_range_understanding` and `memoryagentbench_test_time_learning` now have initial, bounded, dataset-specific real runtime prediction, answer-source accounting, baseline-score proof, and repo-owned local semantic retrieval-evidence judgment through `proof_memory_external_real_bounded.sh`, `proof_memory_external_real_bounded_ama_bench.sh`, and `proof_memory_external_real_bounded_memoryagentbench.sh`. The query-overlap and lexical answer-support boundaries remain in the runtime metrics as blocker-visible secondary accounting. Fresh reruns also materialize explicit boolean-typed `runtime_corpus_sha256` / `runtime_corpus_reused_from_previous_case` accounting. On the current default bounded slice (`AMAI_EXTERNAL_MEMORY_REAL_LIMIT=3`), the truthful split is profile-specific rather than global: `memoryagentbench_conflict_resolution` and `memoryagentbench_test_time_learning` prove same-run identical-corpus reuse (`runtime_corpus_unique_sha_count=1`, `runtime_corpus_reused_cases=2`, reused cases keep `index_project_ms=0`), while `memoryagentbench_long_range_understanding` proves the opposite bounded fact (`runtime_corpus_unique_sha_count=3`, `runtime_corpus_reused_cases=0`) because each bounded case materializes a different runtime corpus. This remains bounded operational evidence only and is not a general cache/reproducibility maturity gate;
- materialized bounded blocked profile: MemoryAgentBench `memoryagentbench_accurate_retrieval` now has a bounded end-to-end runtime+baseline-score blocked proof through `proof_memory_external_real_bounded_memoryagentbench_accurate_retrieval_blocked.sh`; the current default bounded run (`AMAI_EXTERNAL_MEMORY_REAL_LIMIT=3`) completes with `memoryagentbench_overall_score=1.0` and `exact_match=3/3`, but the truthful bounded retrieval story is mixed rather than positive. The bounded slice materializes repo-owned local semantic retrieval evidence on the local top-ranked-preview judge lane with `question_relevant_cases=0/3` and `gold_answer_supported_cases=0/3`. Runtime proxy/accounting remains blocker-visible secondary evidence only: `retrieval_answer_cases=2`, `fallback_scan_cases=1`, `top_ranked_relevant_retrieval_cases=2`, `gold_answer_supported_retrieval_cases=0`, and `top_ranked_structural_fact_supported_cases=0` on the current bounded slice. The key new state change is still real: benchmark-specific shaping is no longer present in the bounded slice (`benchmark_specific_query_override_cases=0`, `benchmark_specific_window_override_cases=0`, `benchmark_specific_answer_extraction_cases=0`, `benchmark_specific_shaping_present=false`, `generic_runtime_maturity=true`). Query shaping is generic on this bounded slice, answer extraction is generic, and the shaping boundary is driven by explicit runtime metric flags instead of re-deriving shaping from question text. The runtime now also proves identical-corpus reuse on the current default `3-case` slice: `runtime_corpus_unique_sha_count=1`, `runtime_corpus_reused_cases=2`, reused cases keep `index_project_ms=0`. A fresh profiling-guided runtime fix then corrected the synthetic-runtime edge-cache skip gate so it matches the actual `.md` bounded runtime corpus instead of a non-existent `source_kind=markdown` path: on the current bounded slice this drops cold first-case `index_project_ms` to about `0.87s`, bounded `index_project_ms.avg` to about `0.29s`, and bounded `total_case_ms.avg` to about `0.91s`, while preserving the same bounded proof/truth contract. `latency_maturity=false` still remains honest, but the blocker changed shape: the contour is still not latency-grade because this is only a fixed bounded slice, not because `index_project_ms` still dominates the slice average. The remaining blocker is therefore negative primary local semantic evidence on the ranked-preview-set lane, missing benchmark-grade scorer parity, and bounded-only latency evidence. The runtime/restore code path is fail-closed for resume artifacts: `requests.jsonl` must carry non-empty `bench` and `dataset`, and persisted `.case-metrics.jsonl` rows must carry the explicit benchmark-specific shaping flags plus the top-ranked retrieval telemetry fields, otherwise resume/reuse is rejected rather than silently downgrading the shaping boundary. The proof now also re-runs targeted Rust negative tests for those reject paths and for the `paths.txt`/same-hash reuse gate; those tests prove the reject-path contract for malformed identity/reuse artifacts, not a broader filesystem-stability guarantee. `bounded-proof-contract.json` keeps the bounded blocked scope, primary local semantic retrieval verdicts, measured reuse, and non-benchmark-grade maturity machine-readable rather than implicit;
- AMA-Bench keeps this evidence explicitly bounded: prep and small runtime+baseline-score proof are materialized from the manual HF dataset install, but full dataset runtime and benchmark-grade maturity remain separate open work;
- stale runtime attempts under `state/external-benchmarks/memory/**/status.json` are not closure evidence while their stage remains `running`;
- therefore Stage 0-10 status remains an internal-stage claim. External benchmark-grade maturity is intentionally unevaluated/deferred until product readiness and explicit owner authorization; its absence is not a pre-release blocker.

Consensus records for the external memory benchmark audit:
- `AMAI-AUDIT-EXTMEM-001`
  - `claim_owner`: docs previously risked letting internal Stage 0-10 closure imply `external benchmark-grade long-term memory maturity`;
  - `implementation_verifier`: `scripts/proof_memory_external_benchmarks.sh`, `src/external_benchmark.rs`, `config/external_benchmark_targets.toml`, `config/external_benchmark_datasets.toml`;
  - `proof_owner`: current proof covers source/tool preflight, dataset download, adapter workspace, normalized cases for LongMemEval/MemoryAgentBench/LoCoMo, and one synthetic runtime+score smoke;
  - `consensus_verdict`: `partial`;
  - `required_doc_action`: `split_internal_vs_external_maturity`;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-EXTMEM-002`
  - `claim_owner`: LoCoMo normalized-case readiness must not pass with empty question/context/answer fields;
  - `implementation_verifier`: `normalize_json_record` expands `qa[]`/`qas[]`, preserves scalar/adversarial answers and renders `conversation.session_*` as context;
  - `proof_owner`: `proof_memory_external_benchmarks.sh` validates `locomo10` manifest with non-zero total and zero missing question/context/id/answer;
  - `consensus_verdict`: `verified_working` for normalized-case prep only;
  - `required_doc_action`: `keep` the fix claim but keep full benchmark maturity separated;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-EXTMEM-003`
  - `claim_owner`: AMA-Bench must not be implied as normalized/evaluable just because a manual marker or empty placeholder artifacts exist;
  - `implementation_verifier`: `normalize_json_record` expands `qa_pairs[]`, renders `trajectory[]` as context, the shared JSON prep path falls back from full-document parse to JSONL line parsing for multiline object-per-line datasets, bounded prep manifest stats now recompute from written `cases.jsonl` so `limit` stays truthful for multi-QA records, and `prep_validation` now fail-closes on zero cases, missing required fields, duplicate `case_id` values, and invalid normalized case field types/shapes for `bench`, `dataset`, `case_id`, `question`, `context`, `answer`, and `metadata`;
  - `proof_owner`: `proof_memory_external_benchmarks.sh` validates non-empty `ama_bench_manual` normalized cases and a clean manifest from the manual HF dataset install; `proof_memory_external_real_bounded_ama_bench.sh` validates bounded prep, runtime predictions, completed status, retrieval/accounting metrics and baseline score output for `AMAI_EXTERNAL_MEMORY_REAL_LIMIT` cases;
  - `consensus_verdict`: `bounded_real_runtime_score`;
  - `required_doc_action`: `keep_bounded_not_full_maturity`;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-EXTMEM-004`
  - `claim_owner`: `external-memory-run` and `external-memory-score` command availability must not be presented as full evaluator maturity;
  - `implementation_verifier`: CLI commands exist and can index a prepared request context, retrieve a candidate answer and baseline-score predictions;
  - `proof_owner`: current proof uses exactly one synthetic exact-match case;
  - `consensus_verdict`: `internal_closed_proof_refresh_required`;
  - `required_doc_action`: `downgrade` any full-evaluator wording to command-contract smoke wording;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-EXTMEM-005`
  - `claim_owner`: bounded real LongMemEval runtime+score can now be claimed, but only at the named dataset/limit and baseline-scorer scope;
  - `implementation_verifier`: `src/external_benchmark.rs` now retries zero-hit benchmark questions with a relaxed OR query, records retrieval query/attempt metrics, exposes `answer_source_boundary` for retrieval-answer vs fallback-scan accounting, exposes `retrieval_relevance_boundary` for query-overlap relevance proxy accounting, exposes `gold_answer_relevance_boundary` for benchmark-answer lexical support accounting, exposes `official_scorer_boundary` for the LongMemEval upstream scorer contract, exposes `external-memory-official-judge` for official judge execution/log materialization, exposes `external-memory-official-score` for official eval-log reconciliation, allows explicit `external-memory-prepare --source-path` for curated proof samples, and keeps score output fail-closed on `official_upstream_scorer_parity=false` with version-pinned `boundary_version` and explicit `maturity_blocking_reasons`;
  - `proof_owner`: `./scripts/proof_memory_external_real_bounded.sh` validates real `longmemeval_s_cleaned` prep, runtime predictions, completed status, retrieval-backed case metrics, answer-source accounting, query-overlap retrieval relevance accounting, gold-answer lexical support accounting, official scorer contract boundary and baseline score output; `./scripts/proof_memory_external_official_judge.sh` validates official judge no-live, missing-key and non-official-model fail-closed paths; `./scripts/proof_memory_external_official_judge_api_failure.sh` validates fake-provider rate-limit/upstream-error/response-contract/transport fail-closed paths without materializing eval logs; `./scripts/proof_memory_external_official_judge_live_bounded.sh` validates the bounded live-operator path and currently proves fail-closed no-key behavior on the real bounded artifacts, while key-backed runs also invoke the Rust secret verifier across the proof output directory; `./scripts/proof_memory_external_official_judge_live_balanced.sh` validates six official question types, source-path normalization and six Amai runtime predictions before the same no-key/live guard; `./scripts/proof_memory_external_official_score_reconcile.sh` validates official eval-log reconciliation, missing-log and invalid-log fail-closed paths;
  - `consensus_verdict`: `bounded_real_runtime_score`;
  - `required_doc_action`: keep this separate from full external benchmark-grade maturity and from upstream scorer parity;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-EXTMEM-006`
  - `claim_owner`: bounded real MemoryAgentBench runtime+score can now be claimed, but only for the named `memoryagentbench_conflict_resolution`, `memoryagentbench_long_range_understanding`, and `memoryagentbench_test_time_learning` dataset/limit slices and baseline scorer scope;
  - `implementation_verifier`: the shared external-memory runtime/score contour already supports `memoryagentbench_overall_score`, `answer_source_boundary`, `retrieval_relevance_boundary`, `gold_answer_relevance_boundary`, and an `official_scorer_boundary` that stays blocker-visible with `source_kind=official_scorer_contract_unavailable`;
  - `proof_owner`: `./scripts/proof_memory_external_real_bounded_memoryagentbench.sh` validates bounded prep, runtime predictions, completed status, retrieval/accounting metrics, baseline score output, and explicit `runtime_corpus_sha256` / `runtime_corpus_reused_from_previous_case` truth for `AMAI_EXTERNAL_MEMORY_REAL_LIMIT` cases on `memoryagentbench_conflict_resolution`, `memoryagentbench_long_range_understanding`, and `memoryagentbench_test_time_learning`;
  - `consensus_verdict`: `bounded_real_runtime_score`;
  - `required_doc_action`: `keep_bounded_not_full_maturity`;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-EXTMEM-007`
  - `claim_owner`: bounded `memoryagentbench_accurate_retrieval` runtime/score must not be promoted as retrieval-backed bounded maturity just because the 3-case slice completes or because baseline score becomes non-zero;
  - `implementation_verifier`: the bounded slice now materializes prep, runtime completion, generic tight-window runtime shaping, generic bounded answer extraction, generic bounded relaxed-query behavior and perfect bounded baseline score output, but the primary local semantic lane is still negative on the current default bounded run: repo-owned local semantic retrieval evidence yields `question_relevant_cases=0/3` and `gold_answer_supported_cases=0/3`, while runtime proxy/accounting remains mixed with `answer_source_boundary.retrieval_answer_cases=2`, `fallback_scan_cases=1`, `retrieval_relevance_boundary.relevant_retrieval_evidence_cases=2`, `gold_answer_relevance_boundary.gold_answer_supported_retrieval_cases=0`, and `structural_fact_relevance_boundary.top_ranked_structural_fact_supported_cases=0`. `benchmark_specific_shaping_boundary` is now clean in the bounded run (`query_override_cases=0`, `window_override_cases=0`, `answer_extraction_cases=0`, `generic_runtime_maturity=true`), so the old shaping blocker is gone, but the contour still does not show semantic retrieval support on the ranked-preview-set lane;
  - `proof_owner`: `./scripts/proof_memory_external_real_bounded_memoryagentbench_accurate_retrieval_blocked.sh` validates this blocker-visible bounded profile;
  - `consensus_verdict`: `bounded_blocked_profile`;
  - `required_doc_action`: `keep_blocker_visible_not_whitelisted`;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.

Consensus records for the scientific Queue 4/5 status-truth audit:
- `AMAI-AUDIT-SCI-Q45-001`
  - `claim_owner`: Queue 5 `Poisson capacity` docs may say the forecast-only surface is materialized, but must not freeze a volatile live window as durable truth;
  - `implementation_verifier`: `src/capacity_forecast.rs`, `src/dashboard/dashboard_service_cards.rs::build_capacity_forecast_card`, `scripts/proof_observability.sh`;
  - `proof_owner`: `proof_observability.sh` asserts `capacity_forecast.model_version`, read-only guardrails, project-scoped history, `nats_events` family and allowed `measured|insufficient_sample` window states;
  - `consensus_verdict`: `materialized_read_only_surface`;
  - `required_doc_action`: keep implementation claim, but describe exact `history_points`, `sample_count`, `lambda` and `capacity_margin` values only as dated raw snapshot observations, not as permanent status;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-SCI-Q45-002`
  - `claim_owner`: Queue 4 `regression explain surface` docs may say the explain surface is production-visible, but must not imply measured regression quality when the sample pool is one-sided;
  - `implementation_verifier`: `src/regression_explain.rs`, `src/dashboard/dashboard_service_cards.rs::build_regression_explain_card`, `scripts/proof_observability.sh`;
  - `proof_owner`: `proof_observability.sh` asserts `regression_explain.model_version`, read-only guardrails, at least three outcomes and allowed `measured|insufficient_sample|not_materialized` statuses;
  - `consensus_verdict`: `materialized_read_only_surface_quality_insufficient`;
  - `required_doc_action`: keep production-visible/read-only claim, but keep measured-quality claim blocked until two-sided samples produce measured model output;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-SCI-Q45-003`
  - `claim_owner`: Stage 10 `fresh-green` may reference Queue 4/5 dashboard/snapshot guardrails only as bounded observability proof, not as final scientific validation;
  - `implementation_verifier`: `scripts/proof_observability.sh`, `cargo run -- observe snapshot`, dashboard service-card builders;
  - `proof_owner`: current proof checks the cards and raw snapshot contracts, while raw values remain time/window dependent;
  - `consensus_verdict`: `proof_green_for_contract_not_for_measured_quality`;
  - `required_doc_action`: separate `guardrail contract green` from `measured statistical quality achieved`;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.

Compatibility memory bridge consensus records:
- Fresh proof 2026-04-25: `./scripts/proof_memory_bridge_search.sh` passed after rebuilding release `amai` and `memory`; `cargo test --quiet --bin memory` passed (`11 passed`). The accepted claim remains the release compatibility bridge output contract, not a broader retrieval-quality verdict.
- `AMAI-AUDIT-BRIDGE-001`
  - `claim_owner`: docs say local `memory search` through the Amai compatibility bridge prints hits plus `Почему вошло` and `Почему часть не вошла`;
  - `implementation_verifier`: `src/bin/memory.rs::print_search_state`, `included_reason_line`, `excluded_reason_line`, and `src/onboarding.rs::install_memory_bridge`;
  - `proof_owner`: `./scripts/proof_memory_bridge_search.sh` now rebuilds `target/release/amai` and `target/release/memory` before checking the release bridge output, and targeted `cargo test --bin memory` covers explanation fallback lines; both were rerun green on 2026-04-25;
  - `consensus_verdict`: `verified_working`;
  - `required_doc_action`: keep the bridge explainability claim, but require this proof for future edits to bridge output or release-binary install path;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.

Operational MCP launcher freshness consensus records:
- Fresh proof 2026-04-25: `./scripts/proof_mcp_launcher_freshness.sh` passed. The proof bootstrapped the stack, shimmed `cargo`, started `scripts/run_mcp_stdio.sh`, completed JSON-RPC initialize and repeated `amai_continuity_startup`, then asserted the launcher chose `cargo run --release --quiet -- mcp serve`. This refresh proves launcher freshness/protocol-clean startup only, not cross-client live-host behavior.
- `AMAI-AUDIT-MCP-LAUNCHER-001`
  - `claim_owner`: docs say MCP startup is correctness-first and should not silently reuse stale `target/release/amai` when source code has changed;
  - `implementation_verifier`: `scripts/run_mcp_stdio.sh`, `scripts/run_mcp_stdio.ps1`, and generated MCP client configs that point to those launchers;
  - `proof_owner`: `./scripts/proof_mcp_launcher_freshness.sh` shims `cargo`, starts the stdio MCP server, performs JSON-RPC initialize plus repeated `amai_continuity_startup`, and asserts the runner used `cargo run --release --quiet -- mcp serve`; rerun green on 2026-04-25;
  - `consensus_verdict`: `verified_working`;
  - `required_doc_action`: keep the cargo-first claim, but state the binary fallback is only a no-cargo degrade path and stdout must stay protocol-clean before the JSON-RPC handshake;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.

MCP handshake/runtime contract consensus records:
- Fresh proof 2026-04-25: `./scripts/proof_mcp.sh` passed with `proof_scope=full`, `critical=0`, `memory_matrix_tasks_failed=0`, prompts `amai-context-pack`, `amai-continuity-startup`, `amai-onboarding`, and token savings `83.69098712446352%` (`factor=6.131578947368421`). This refresh verifies the MCP handshake/runtime/proof-session contract, not live-client UX.
- `AMAI-AUDIT-MCP-CONTRACT-001`
  - `claim_owner`: docs describe MCP initialize/manifest, prompt list and startup runtime artifact contract for supported clients;
  - `implementation_verifier`: `src/mcp.rs::prompt_definitions`, `src/mcp.rs::verify_mcp`, `src/mcp.rs::protocol_manifest`, `src/token_budget/token_budget_runtime_support.rs::resolve_token_budget_config_path`, `.amai/onboarding/project-chat-startup-contract.json`, `.amai/onboarding/project-chat-startup-agent-contract.json`;
  - `proof_owner`: `./scripts/proof_mcp.sh` validates the prompt set through `prompts/list`, fetches `amai-onboarding` and `amai-continuity-startup`, calls `amai_continuity_startup`, and checks startup summary fields; targeted token-budget config fallback test covers registered project roots without local `config/token_budget_profiles.toml`; contract artifacts currently pin `workspace-startup-runtime-state-v4`; rerun green on 2026-04-25;
  - `consensus_verdict`: `verified_working_with_doc_drift_fixed`;
  - `required_doc_action`: keep MCP prompt/runtime-contract claims, but list all three prompts (`amai-onboarding`, `amai-continuity-startup`, `amai-context-pack`) and keep runtime artifact version at `workspace-startup-runtime-state-v4`;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.
- `AMAI-AUDIT-MCP-CONTRACT-002`
  - `claim_owner`: `proof_mcp.sh` claims to validate MCP token-ledger turn attach through `amai_observe_whole_cycle_turn`;
  - `implementation_verifier`: `src/mcp.rs::spawn_proof_session`, `src/mcp.rs::run_smoke_proof`, `src/token_budget/token_budget_runtime_event_flow.rs::attach_whole_cycle_observed_to_turn_group`;
  - `proof_owner`: `./scripts/proof_mcp.sh` must run its spawned MCP server with an explicit proof-scoped `CODEX_THREAD_ID` and reuse that same id for turn-scoped assistant-generation attach; rerun green on 2026-04-25;
  - `consensus_verdict`: `verified_working`;
  - `required_doc_action`: document this as an MCP proof hermeticity requirement, not as a live-client behavior guarantee;
  - `required_implementation_action`: deferred until product readiness; no pre-release external benchmark execution. After readiness, use a separately authorized evaluation plan.

Обязательное следующее действие для любой команды, которая проверяет соответствие docs и кода:
1. собрать claim inventory по словам `closed / green / materialized / работает / доказано`;
2. для каждого claim указать code surface, proof surface, dashboard/raw lane и freshness timestamp;
3. downgrade-ить claims без fresh evidence в `proof-refresh-required`;
4. снять checkbox только если fresh proof реально failing или implementation surface отсутствует;
5. после правки пройти `agent_preflight`, `maintainability_gate`, `implementation_status_sync_guard` и записать continuity handoff.

Claim inventory snapshot 2026-04-25 for the current status-truth audit cluster:

| Claim id | Current allowed claim | Code surface | Proof surface | Dashboard/raw lane | Freshness | Verdict / downgrade boundary |
|---|---|---|---|---|---|---|
| `AMAI-AUDIT-CLIENT-001` | auto-open clean-surface launch has been eliminated; managed startup artifacts and the direct Rust continuity startup path are materialized, while automatic behavior of a real client remains unproven. | `src/onboarding.rs`, `src/mcp.rs`, `src/continuity.rs`, `config/client_targets.toml` | `./scripts/proof_onboarding.sh`, `./scripts/proof_client_reconnect.sh`, `./scripts/proof_client_auto_startup_vscode.sh`, `./scripts/proof_client_auto_startup_hermes.sh`, `cargo test --quiet onboarding` | managed startup files / profile / startup contract / continuity runtime artifact | 2026-07-12 | Verified for artifact installation and direct Rust startup only. VS Code and Hermes remain Tier-2 until a live client/session proof shows an automatic startup call without direct test invocation. |
| `AMAI-AUDIT-CLIENT-002` | Hermes onboarding creates compact startup/profile artifacts and sticky project profile. | `config/client_targets.toml`, `src/onboarding.rs::ensure_hermes_project_profile`, `src/onboarding.rs::remove_hermes_project_profile` | `./scripts/proof_client_reconnect.sh`, `./scripts/proof_remote_onboarding.sh`, targeted Rust onboarding tests | generated `.hermes.md` / managed profile / client config artifacts | 2026-04-25 | Verified for profile/install contract only; full live Hermes agent behavior remains `proof-refresh-required`. |
| `AMAI-AUDIT-CLIENT-003` | reconnect assist is materialized for supported client configs. | `scripts/reconnect_local.sh`, `scripts/cleanup_mcp_orphans.sh`, `scripts/amai_exec.sh`, startup contract reconnect helper fields | `./scripts/proof_client_reconnect.sh`, `./scripts/proof_mcp_orphan_cleanup.sh` | reconnect helper output, orphan MCP cleanup proof and restored startup artifact files | 2026-04-26 | Verified for reconnect assist and orphan cleanup only; host-triggered clean-chat migration is no longer a project objective after explicit removal of the auto-open surface. |
| `AMAI-AUDIT-CLIENT-004` | remote onboarding proof is offline-deterministic through fake SSH and payload-boundary checks. | `scripts/onboard_remote_client.sh`, `scripts/sync_remote_repo.sh`, `scripts/proof_remote_onboarding.sh`, `scripts/proof_remote_repo_sync_payload.sh` | `./scripts/proof_remote_onboarding.sh`, `./scripts/proof_remote_repo_sync_payload.sh` | fake-ssh run artifacts and sync payload manifest | 2026-04-25 | Verified for offline remote onboarding proof; live remote-host availability/e2e remains a separate proof lane. |
| `AMAI-AUDIT-AUTOSTART-001` | local install materializes and enables `systemd --user` `amai-stack.service` for user-manager startup. | `src/onboarding.rs`, `scripts/install_stack_autostart.sh`, `scripts/run_stack_service.sh`, `scripts/bootstrap_stack.sh` | `./scripts/proof_stack_autostart.sh`, `./scripts/proof_bootstrap_volume_dirs.sh`, `./scripts/proof_onboarding.sh` | rendered user unit and `tmp/onboarding/proof-vscode.out` install output | 2026-04-25 | `partial`: does not prove headless reboot, linger, or system-service semantics. |
| `AMAI-AUDIT-BRIDGE-001` | compatibility `memory search` prints hits plus `Почему вошло` and `Почему часть не вошла`. | `src/bin/memory.rs::print_search_state`, `src/onboarding.rs::install_memory_bridge` | `./scripts/proof_memory_bridge_search.sh`, `cargo test --quiet --bin memory` | release bridge stdout from `target/release/memory search` | 2026-04-25 | Verified output/explainability contract only; retrieval relevance quality remains governed by context-pack/retrieval proofs. |
| `AMAI-AUDIT-MCP-LAUNCHER-001` | stdio MCP launcher prefers `cargo run --release --quiet -- mcp serve` when `cargo` exists and keeps stdout protocol-clean. | `scripts/run_mcp_stdio.sh`, `scripts/run_mcp_stdio.ps1`, generated MCP configs | `./scripts/proof_mcp_launcher_freshness.sh` | JSON-RPC initialize plus cargo-shim command trace | 2026-04-25 | Verified shared stdio launcher path only; cross-client live-host behavior remains separate. |
| `AMAI-AUDIT-MCP-CONTRACT-001/002` | MCP handshake/runtime contract exposes the expected prompts, tools, startup artifact shape and proof-scoped token attach. | `src/mcp.rs`, `src/token_budget/token_budget_runtime_support.rs`, `.amai/onboarding/project-chat-startup-contract.json`, `.amai/onboarding/project-chat-startup-agent-contract.json` | `./scripts/proof_mcp.sh` | MCP `prompts/list`, startup runtime artifact, proof-session token lane | 2026-04-25 | Verified MCP runtime/proof-session contract only; live-client UX is not covered. |
| `AMAI-AUDIT-WORKFLOW-GUARD-001` | before-report workflow guard now validates the execution trace, six-role workflow, stable workline identity, strict startup return gate, signed v2 specialist signoff and evidence-manifest-backed proof artifacts instead of accepting static prose or self-attested hashes. The same guard now also treats continuity ownership and startup/report drift as first-class report blockers rather than side proofs. | `src/workflow_trace.rs`, `src/cli.rs`, `src/continuity.rs`, `src/continuity/continuity_startup_runtime_state.rs`, `src/mcp.rs`, `src/postgres.rs`, `src/token_budget/dashboard_current_session_report.rs`, `src/working_state.rs`, `scripts/materialize_specialist_signoff.sh`, `scripts/proof_workflow_before_report.sh`, `scripts/proof_specialist_signoff.sh`, `scripts/proof_startup_redirect_freshness.sh`, `scripts/proof_startup_runtime_state_fail_closed.sh`, `scripts/proof_continuity_reconcile_reconnect_hostile.sh`, `scripts/proof_continuity_threadless_handoff_fail_closed.sh`, `scripts/proof_graph_first_startup_restore_projection.sh`, `scripts/proof_mcp_continuity_startup_stale_success_reconcile.sh`, `.amai/continuity/specialist-team-signoff-input.json` | `cargo run -- verify workflow-trace`, `cargo test --quiet startup_gate`, `cargo test --quiet continuity_startup_summary_fallback_gate`, `cargo test --quiet inspect_startup_runtime_state_fails_closed_on_missing_execctl_active_lease_source_event_id`, `cargo test --quiet startup_refresh_does_not_rebind_without_live_thread_binding`, `cargo test --quiet startup_refresh_does_not_rebind_threadless_lease_to_foreign_thread`, `cargo test --quiet startup_refresh_reloads_live_source_event_after_scope_lock_wait`, `cargo test --quiet guard_maintenance_does_not_rebind_without_live_thread_binding`, `cargo test --quiet guard_maintenance_does_not_rebind_threadless_lease_to_foreign_thread`, `cargo test --quiet guard_maintenance_reloads_live_owner_after_scope_lock_wait`, `cargo test --quiet restore_context_thread_id_hint_accepts_fresh_lease_bound_restore`, `cargo test --quiet restore_context_thread_id_hint_rejects_unbound_restore_thread_id`, `./scripts/proof_startup_redirect_freshness.sh`, `./scripts/proof_workflow_before_report.sh`, `./scripts/proof_startup_runtime_state_fail_closed.sh`, `./scripts/proof_continuity_reconcile_reconnect_hostile.sh`, `./scripts/proof_continuity_threadless_handoff_fail_closed.sh`, `./scripts/proof_graph_first_startup_restore_projection.sh`, `./scripts/proof_mcp_continuity_startup_stale_success_reconcile.sh`, `./scripts/proof_specialist_signoff.sh`, `./scripts/proof_before_report.sh` | `.amai/continuity/specialist-team-signoff*.json`, `.amai/continuity/workflow-evidence/**`, `.amai/continuity/project-chat-startup-state.json` | 2026-06-03 | Verified local report-gate integrity only: startup gate must keep `must_follow_startup_next_action=true` and `unrelated_work_allowed=false`; startup-contract proof now recomputes the object-scope SHA and matches the literal AGENTS pin before report claims are allowed; missing persisted `execctl_active_lease.source_event_id` must audit as `startup_runtime_state_drift`; continuity handoff/startup/guard now serialize through a shared advisory-lock contour so stale restore cannot win a read-then-write race after a newer live owner/source event lands; current-session budget guard now reuses restore thread identity only after fresh lease-bound validation; evidence hashes must resolve to regular JSON files under `.amai/continuity/workflow-evidence/`, match `workflow-evidence-v1`, bind manifest `kind` to file `kind`, and bind file content to the stage/proof/specialist/final record fields; `proof_before_report.sh` now directly runs the full targeted startup-gate, ownership and graph-first projection bundle plus stale runtime-state fail-closed detection, local startup reconcile, reconnect assist materialization, and stale embedded MCP success replacement; stale-MCP proof now keeps reconnect assist diagnostic-only, requires `same_session_continuation_allowed=true` plus `operator_action_required=false`, and proves same-session follow-up startup calls return without a second reconcile payload after the first self-heal; this is still a local trust-root boundary, not non-repudiation against a compromised local signer. |
| `AMAI-AUDIT-EXTMEM-001..005` | Historical/deferred external memory evaluation inventory: prior dataset prep, normalized cases, synthetic smoke and bounded runtime/score artifacts. Ollama/Gemma judge artifacts are deprecated. This inventory is not current release evidence and does not block internal product readiness. | `src/external_benchmark.rs`, `config/external_benchmark_targets.toml`, `config/external_benchmark_datasets.toml`, `docs/MEMORY_BENCH_RUNBOOK.md` | Deferred external proof scripts; do not execute before product readiness and explicit owner authorization. | Historical artifacts under `state/external-benchmarks/` and `tmp/external-memory-*` | Historical only | `external benchmark maturity intentionally unevaluated/deferred; no pre-release blocker; do not claim external benchmark-grade maturity without a separately authorized post-readiness evaluation.` |

No checkbox is removed by this snapshot: current audit found downgraded broad claims and open internal proof lanes, but not a fresh failing proof or absent implementation surface for the internal Stage 0-10 checkboxes. External benchmark work remains deferred and is not a pre-release blocker.

## Готовые механизмы проверки по этапам

Это уже существующие рабочие механизмы проекта.

Их смысл:
- агент видит их прямо рядом с этапами;
- не догадывается по именам;
- не ищет по всему `scripts/`;
- берёт сначала готовый harness, а не выдумывает локальную проверку.

### Этап 0. Общая модель memory fabric

Использовать:
- ручную cross-doc review;
- `git diff`;
- `./scripts/proof_agent_preflight.sh`
- `./scripts/proof_app_db_role_read_only.sh`
- `./scripts/proof_offline_no_run_build.sh`
- `./scripts/proof_nats_auth_render.sh`
- `./scripts/proof_security_hardening_contract.sh`
- `./scripts/proof_ops_security_defaults.sh`
- `./scripts/proof_repo_hygiene_guard.sh`
- `./scripts/proof_maintainability_gate.sh`
- `./scripts/proof_maintainability_stage_close_guard.sh`
- `./scripts/proof_implementation_status_sync_guard.sh`
- continuity handoff после документных правок.

### Этап 1. Scope и identity control plane

Использовать:
- `./scripts/proof_scope_identity_control_plane.sh`
- `./scripts/proof_project_registration_canonicalization.sh`
- `./scripts/proof_project_relocation_contour.sh`
- `./scripts/proof_hostile.sh`
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_accuracy.sh`
- `./scripts/proof_performance.sh`
- `./scripts/proof_cold_benchmark_self_contained.sh` (internal pre-readiness cold proof)
- optional legacy sibling-repository proof only when its configured repo is present
- canonical remote-repository-pool benchmark deferred until product readiness
- `./scripts/proof_load.sh`
- dashboard-check через `/api/dashboard` для четырёх внутренних retrieval benchmark-card;
- external benchmark environment/adapter/harvest scripts are deferred until product readiness and must not be run in the current workflow.

### Этап 2. Typed memory envelope + provenance

Текущий честный статус:
- этап закрыт;
- literal envelope/provenance contract materialized first-class в PostgreSQL;
- Stage-2 proof bundle снова зелёный после выделения отдельного stable setup contour без service restarts.

Что уже materialized в рамках этапа:
- `ami.memory_items` расширен до полного typed envelope c `owner_agent_id`, `sensitivity_class`, `trust_state`, `source_event_ids`, `artifact_refs`, `message_refs`, `evidence_span`, `derivation_kind`, `ingest_seq`, `object_version`, `causation_id`, `correlation_id`, `utility_score`, `freshness_score`, `retention_class`, `ttl`, `imported_from`, `schema_version`;
- `ami.memory_provenance` теперь несёт first-class `message_refs`, `evidence_span`, `derivation_kind`, `schema_version`;
- `memory_provenance.details.write_pipeline` теперь materialize-ит общий write-path как machine-readable contour (`raw_event_append`, `memory_candidate_extraction`, `policy_and_scope_filter`, `verification_conflict_check`, `truth_write`, `async_indexing`, `cache_invalidation_fan_out`);
- `ami.memory_envelopes` materialized как canonical typed contract view для envelope/payload reads;
- `ami.retrieval_traces` больше не пустой stage-2 placeholder: durable context-pack path теперь пишет `candidate_summary`, `rerank_summary`, `evidence_sufficiency`, `final_decision`;
- retrieval `decision_trace` materialized как явный read-pipeline contour с `intent_classifier`, `scope_resolver`, `candidate_generation`, `rerank_legality_relevance`, `evidence_ladder`, `escalate_if_needed`, `abstain_if_insufficient` и honest `final_decision`;
- retrieval read-path теперь дополнительно materialize-ит heuristic Stage-2 `intent_classifier` (`continuity / factual_recall / procedural_recall / policy_check / artifact_lookup`), grouped `candidate_generation` surface (`exact / lexical / graph / vector / temporal`) и дублирует `cheapest_sufficient_layer` в `evidence_sufficiency_check` для честного durable trace persistence;
- `verified_write_back` теперь fail-closed: truth-layer требует verified states, non-empty evidence, explicit `metadata.writeback_evidence` и raw/artifact/log/temporal confirmation вместо summary-only write-back;
- proof contour теперь явно проверяет post-stage guarantees: source lineage и temporal truth не теряются, `current / superseded / retracted / unverified` различаются как разные runtime states, retrieval умеет спускаться `summary -> structured -> raw`, а `verified_write_back` без evidence escalation остаётся fail-closed;
- truth-layer surface для roadmap-списка теперь канонизирован жёстче: в PostgreSQL materialized exact alias `ami.project_links` и machine-readable registry `ami.truth_layer_surface_registry`, так что `workspace / project / project_link / memory_item / memory_edge / memory_conflict / memory_provenance / skill_card / policy_rule / retrieval_trace / restore_pack / import_packet / quarantine_item` теперь сверяются через один SQL registry surface, а `memory_relation_edges` и `access_policies` явно помечены как adjunct/control-plane contours, а не скрытые конкуренты canonical truth list;
- добавлен machine-readable guard `./scripts/truth_layer_surface_guard.sh`, который fail-closed проверяет existence exact canonical surfaces и coverage всех roadmap truth entities.
- `trg_ami_memory_items_touch_envelope` и ingest sequence держат temporal ordering / versioning contract;
- write-path для `memory_relation_edges` теперь несёт Stage-2 preflight (`policy_and_scope_filter`, `verification_conflict_check`) и пишет `stage2_runtime` в `evidence_span`;
- write-path для `memory_link_decisions` и `pending_link_proposals` теперь несёт Stage-2 preflight (`policy_and_scope_filter`, `verification_conflict_check`) и пишет `stage2_runtime` в `evidence_span`;
- dedicated Stage-2 setup/proof contour materialized через `./scripts/proof_stage2_setup.sh`, `./scripts/typed_memory_envelope_guard.sh --json`, `./scripts/proof_typed_memory_envelope_contract.sh`.

Использовать:
- `./scripts/typed_memory_envelope_guard.sh --json`
- `./scripts/proof_typed_memory_envelope_contract.sh`
- `./scripts/proof_context_decision_trace.sh`
- `./scripts/proof_working_state_decision_trace.sh`
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_observability.sh`

### Этап 3. Commitment / task graph

Использовать:
- `./scripts/proof_execctl_pending_return.sh`
- `./scripts/proof_execctl_restore_stress.sh`
- `./scripts/proof_execctl_resolved_task_ids.sh`
- `./scripts/proof_execctl_resolved_task_identity.sh`
- `./scripts/proof_commitment_task_graph_integrity.sh`

Текущий честный статус:
- stage-local duplicate/resume defects, которые вскрылись ручной проверкой, исправлены;
- `task_node` больше не допускает duplicate `task_key` в пределах одного `project + namespace`, даже если старая линия уже не `hot`;
- `create_task_event` теперь materialize-ит `resumed / reopened / closed / archived` обратно в current `ami.task_nodes`, а не оставляет это только в append-only `ami.task_events`;
- `create_memory_link_decision` теперь materialize-ит graph-effect для `continue / child / new`, а не остаётся только explainability-record:
  - `continue` поднимает candidate-ветку через `continued / resumed`;
  - `child` репэрентит incoming node под candidate и обновляет parent rollups;
  - `new` отцепляет incoming line в самостоятельную workline;
- ambiguity contour больше не рвётся на write-side:
  - `abstain / escalate` уже materialize-ятся как `state_change / evidence_request`;
  - `decision_outcome = pending_link_proposal` теперь тоже materialize-ится в `ami.task_events` как `evidence_request` с `pending_link_ttl_epoch_ms` и `additional_evidence_request`;
  - `pending_link_proposal` в `memory_link_decision` теперь fail-closed без `decision_reason`;
- `create_pending_link_proposal` теперь materialize-ит `evidence_request` в `ami.task_events`, чтобы low-confidence routing не висел только в отдельной truth-table без task-graph следа;
- dedicated Stage 3 proof surface `./scripts/proof_commitment_task_graph_integrity.sh` materialized под roadmap-checklist:
  - система не теряет линии;
  - не плодит лишние дубли;
  - поднимает старую ветку, если это реально она;
  - видит `open / closed / archive` честно.
  - low-confidence routing тоже зафиксирован в bundle:
    - `abstain` обязан писать `state_change` на task-graph слой;
    - `escalate` обязан писать `evidence_request` на task-graph слой с точным `additional_evidence_request`;
    - `pending_link_proposal` через `memory_link_decision` обязан писать `evidence_request` на task-graph слой с `pending_link_ttl_epoch_ms` и `additional_evidence_request`.
- Stage 3 mandatory proof bundle снова целиком зелёный:
  - `./scripts/proof_execctl_pending_return.sh`
  - `./scripts/proof_execctl_restore_stress.sh`
  - `./scripts/proof_execctl_resolved_task_ids.sh`
  - `./scripts/proof_execctl_resolved_task_identity.sh`
  - `./scripts/proof_commitment_task_graph_integrity.sh`
- startup/runtime slice для multi-task obligations ужесточён:
  - `continuity_startup_summary` и `workspace-startup-runtime-state-v4` теперь больше не имеют права
    silently терять `required_task_set` между `chat_start_restore`, summary и startup audit;
  - startup runtime audit теперь fail-closed проверяет не только `required_return_task`, но и
    согласованность `required_task_set_count / required_task_set_present /
    must_preserve_required_task_set`;
  - negative-path regression tests теперь фиксируют, что ложный `required_task_set_count` или
    полностью пропавший `required_task_set` краснят startup runtime state вместо тихого drift.
  - companion startup contract / onboarding / proof surfaces тоже ужесточены:
    `required_task_set` и `required_task_set_summary` теперь обязаны присутствовать в
    `required_summary_fields` и `restored_obligations`, generated startup instructions больше не
    имеют права умалчивать multi-task restore contour, а `proof_onboarding /
    proof_client_lifecycle / proof_art_continuity_startup` теперь ловят такой drift явно.
  - human/prompt surface синхронизирован как projection слой: CLI может показать
    `required_task_set` человеку отдельной строкой, но truth остаётся в machine-readable restore,
    runtime artifact и startup audit.
  - `execctl_resume_obligation` projection path тоже ужесточён: если contract object уже есть,
    но внутри него отсутствует `required_task_set_count`, surface больше не подставляет ложный `0`
    и оставляет `null`, чтобы missing field не маскировался под empty state.
  - человекочитаемый `execctl_resume_contract_summary` тоже перестал лгать о пустоте:
    если `pending_return_count` отсутствует, summary показывает `?`, а не `0`;
    если `required_task_set_count` пропал, но сам `required_task_set` ещё есть,
    summary восстанавливает счётчик по массиву и не теряет multi-task смысл.
  - `startup_runtime_state` CLI-аудит больше не рисует ложный `false`, когда bool-поле аудита
    вообще отсутствует: human output теперь показывает `n/a`, а не маскирует missing state под
    отрицательный verdict. Это же правило теперь покрывает и строку про `startup_contract_sha`,
    так что отсутствие значения не выглядит как “контракт точно не совпал”.
  - обычный human startup summary тоже перестал тихо дорисовывать `0`, когда continuity counters
    отсутствуют: `documents_imported`, `rendered_transcript_files` и `thread_count` теперь
    показывают `n/a`, а `session_memory_files` больше не теряется молча как “как будто bridge-notes нет”.
    То же правило теперь применяется и к `thread_count` в human `chat_start_restore` выводе:
    отсутствие temporal-index count больше не выглядит как реальный `0`.
  - prompt-summary для `execctl_resume_obligation` тоже выправлен: если `resume_state` или
    `pending_return_count` не surfaced, compact restore prompt больше не сочиняет `clear(1)`,
    а показывает честный `n/a(?)` до тех пор, пока точные значения не materialized.
  - display surfaces `client-budget-target` и `compact-chat` тоже перестали тихо подставлять
    пустой `repo_root` или служебный fallback namespace-код: в human output такие поля теперь
    показывают `ещё нет данных`, если payload их реально не surfaced.
  - тем же sweep-проходом дочищены `rotate-chat` и human `chat_start_restore`: пустые
    `last_request`, `client_limits`, `local_path`, `headline` и `next_step` больше не выглядят
    как валидный текст, а честно surfaced как `ещё нет данных`.
  - тем же display/projection sweep-пакетом выправлены и `continuity_answer` JSON surfaces:
    пустые `handoff_summary.headline/next_step` теперь нормализуются в `ещё нет данных`,
    а пустые `chat_lookup.summary_headline/summary_next_step` и такие же поля во
    `selected_time_slice` больше не притворяются осмысленным текстом и surfaced как `null`.
  - этот же закон теперь проведён и по соседним continuity surfaces: `continuity_restore`,
    прямой `render_direct_answer` и `latest_handoff_summary` больше не пропускают пустые
    `headline/next_step` как “валидный текст”, а нормализуют их в `ещё нет данных`.
  - тот же sweep добрался и до `continuity_thread_index` snapshot projection:
    пустые `summary_headline/summary_next_step` теперь не пишутся в observability snapshot
    как “как будто summary есть”, а нормализуются в `null`.
  - в `continuity_import` больше не используется пустая строка как псевдопуть для
    `active_workline_file`: когда файла нет, snapshot и startup import-surface держат
    это состояние как `null/отсутствует`, а не как `""`.
  - startup human/prompt surfaces тоже выровнены по тому же правилу:
    `bootstrap_file`, `latest_rendered_transcript` и blank `handoff headline/next_step`
    больше не проходят через сырые fallback-строки, а нормализуются единообразно как
    `ещё нет данных` во всём `chat_start_restore/startup` слое.
  - в `continuity_thread_index` тот же закон теперь покрывает и path-поля:
    пустые `rendered_transcript`, `source_rollout` и `raw_rollout` больше не пишутся
    как `""`, а нормализуются в `null`.
  - тем же sweep-проходом выровнены и optional text поля `continuity_thread_index` snapshot:
    пустые `title`, `first_user_message`, `last_user_message` и `last_assistant_message`
    больше не сериализуются как осмысленные пустые строки, а нормализуются в `null`.
  - markdown continuity snapshot больше не запускает write→parse drift для пустого
    `rendered_transcript`: пустой путь не печатается как будто это реальный артефакт,
    а parser bootstrap-слоя дополнительно игнорирует blank `rendered_transcript` entries
    вместо того, чтобы затаскивать их обратно как “валидный путь”.
  - тот же fail-closed sweep дошёл и до structured `canonical_eval` details:
    missing `headline/current_goal/next_step/authoritative_event_id/summary` в
    `continuity_startup`, `continuity_restore` и соседних eval-probe payload больше не
    маскируются как `""`, а surfaced как `null`; рядом обновлены stale-тесты, которые
    ждали лишний `recovered_useful` без полного `workspace_restore_pack`.
  - рядом выровнен и startup/verification projection слой:
    `continuity_startup.handoff_summary` теперь нормализует blank `headline/next_step`
    так же, как соседние continuity surfaces, а replay/verification probes больше не пишут
    `selected_headline: ""` там, где по смыслу должен быть либо реальный headline, либо
    нормализованное отсутствие значения.
  - верхний `continuity_verification` payload тоже перестал расходиться с этим законом:
    его `handoff_summary` теперь проходит через тот же canonical normalizer, а
    `working_state_restore.current_goal/next_step/state_lineage.authoritative_event_id`
    больше не вылезают как пустые строки в machine-readable verification snapshot.
  - такой же drift убран и из верхнего `continuity_restore` payload:
    top-level `working_state_restore` теперь нормализуется тем же helper-контуром,
    поэтому blank `current_goal/next_step/authoritative_event_id` больше не проходят
    наружу как осмысленные пустые строки.
  - тот же helper теперь проведён и в `client_budget_target_update`:
    этот structured surface больше не тащит сырой `working_state_restore` наверх,
    а использует ту же blank-to-null нормализацию, что уже применена в
    `continuity_verification` и `continuity_restore`.
  - такой же top-level drift убран и из `continuity_startup`:
    верхний `working_state_restore` теперь тоже идёт через общий normalizer, поэтому
    blank `current_goal/next_step/authoritative_event_id` больше не расходятся между
    `startup`, `restore`, `verification` и соседними structured surfaces.
  - дополнительно выровнен и сам source path для `handoff_summary` в startup context:
    fallback через `active_workline_summary.details` теперь сразу проходит через
    canonical handoff normalizer, а не разносит raw blank `headline/next_step` дальше
    по downstream startup surfaces.
  - top-level `workspace_restore_pack` теперь тоже выровнен по тому же закону:
    в `continuity_startup` и `continuity_restore` blank `summary` больше не проходит
    наружу как пустая строка, а нормализуется через общий projection helper.
  - тот же canonical handoff normalizer теперь применён и в `continuity_import`:
    `active_workline_summary.details` больше не тащит raw blank
    `headline/next_step`, а сохраняет честное projection-состояние
    `ещё нет данных`, если текста реально нет.
  - тот же принцип теперь доведён и до `startup_runtime_state` artifact:
    compact `chat_start_restore.headline/next_step` больше не копируются сырым
    `clone()`-путём и не сохраняют blank text как будто это нормальный restore
    summary; пустое значение теперь остаётся `null`.
  - continuity-answer temporal replay теперь тоже не принимает whitespace-only
    `summary_headline/summary_next_step` за реальные данные: human answer surface
    честно отбрасывает такие псевдо-summary и падает обратно на реальный текст
    сообщения/next-step fallback.
  - startup human summaries теперь так же не считают whitespace-only значения
    реальными данными: `last_request`, `client_limits`, `recent_actions` и
    `active_files` больше не протекают в display/prompt layer как пустой шум.
  - тот же whitespace-only drift убран и из rotate/compact/startup prompt surfaces:
    advisory `last_request`, `client_limits`, `note`, `current_goal` и сводочные
    startup summary-поля больше не попадают в human/prompt output как будто это
    реальные данные, если там только пробелы.
  - execctl startup/resume summaries теперь тоже не считают whitespace-only
    `active_task_headline`, `required_return_headline`, `required_return_next_step`
    и `required_task_set_summary` реальными данными: default/fallback startup
    action больше не строится на таком пустом шуме.
  - соседний prompt/display drift тоже закрыт: whitespace-only blocked-reply
    template и whitespace-only `startup_next_action.headline/required_task_set_summary`
    больше не surface-ятся в rotate/startup prompt как будто там есть осмысленный
    текст.
  - startup restore bundle тоже дочищен: whitespace-only
    `startup_next_action_summary`, `execctl_active_lease_summary`,
    `project_task_tree_summary`, `project_task_ledger_summary`,
    `required_task_set_summary` и fallback `required_return_task.headline`
    больше не surface-ятся как реальные summary-данные.
  - startup runtime gate больше не сочиняет спокойный дефолт, когда самого
    `startup_next_action` нет: вместо ложных
    `action_kind=continue_active_workline`, `blocking=false`,
    `must_follow_startup_next_action=false` и `unrelated_work_allowed=true`
    artifact теперь честно сохраняет `null`, то есть "данных нет".
  - ещё один `canonical_eval`-хвост дочищен в startup/restore ветках:
    `workspace_restore_pack.procedural_surface` больше не становится fake text
    `missing`, если `materialized_surface` реально отсутствует; теперь и там
    сохраняется честный `null`.
  - соседний `canonical_eval` drift тоже закрыт: если `working_state_restore`
    узел вообще не поднят, probe больше не сочиняет строку `missing` для
    `restore_confidence`; теперь отсутствие restore-узла даёт честный `null`,
    а реальное значение `missing/high/...` сохраняется только если оно пришло
    из самих данных.
  - prompt-related projection тоже выровнен: `canonical_eval` больше не
    сочиняет `prompt_length = 0`, если prompt-текста нет вообще, а prompt
    renderer больше не таскает внутрь себя ложный `thread_count=0`, который
    по смыслу там не использовался.
  - top-level `chat_start_restore.restore_confidence` тоже выровнен: слово
    `preliminary` больше не возникает просто из-за отсутствия restore-узла;
    теперь оно остаётся только если реально пришло из данных, а пустой
    no-restore path даёт честный `null`.
  - ещё один source-of-truth хвост закрыт: если `continuity_source_mode` вообще
    отсутствует, startup/eval больше не сочиняют `scoped_import`; теперь
    machine-readable payload даёт честный `null`, а human summary пишет
    `ещё нет данных` вместо выдуманного происхождения.
  - соседнее поле происхождения тоже выровнено: если самого
    `continuity_source_mode` нет, `continuity_source_namespace_code` больше не
    подставляется как текущий namespace; теперь и оно остаётся `null`, а не
    создаёт ложную уверенность в источнике данных.
  - human compact-chat вывод тоже дочищен: если `startup_instruction_mode`
    отсутствует, оператор больше не видит fake label `unknown`, а получает
    честное `ещё нет данных`.
  - соседняя human compact-chat заглушка тоже убрана: если `prompt_text` для
    compact restore отсутствует, вывод больше не притворяется содержимым
    `CHAT_START_RESTORE ...`, а честно пишет `ещё нет данных`.
  - runtime fallback для compact-chat тоже выровнен: если startup runtime
    artifact не принёс `project_code` или `namespace_code`, система больше не
    сочиняет `unknown`/`continuity`, не печатает в human output fake
    `Amai (amai)` и не строит startup command из выдуманного scope; вместо
    этого остаются честные `null` и `ещё нет данных`.
  - соседний human output `client-budget-target` тоже выровнен: если project
    scope в payload отсутствует, вывод больше не подставляет fake
    `Amai (amai)`, а показывает честное `ещё нет данных (ещё нет данных)` через
    общий helper форматирования project-scope.
  - человекочитаемый `client_budget_guard` status тоже выровнен: если у guard
    нет реального `status_label`, ни `rotate-chat`, ни `client-budget-target`
    больше не сочиняют advisory-текст вроде `сожми текущий чат`; теперь human
    output честно пишет `ещё нет данных`.
  - соседний fallback headline тоже выровнен: если и `restore.current_goal`, и
    `handoff.headline` отсутствуют или являются placeholder-текстом, `compact`
    и `rotate` больше не сочиняют рабочую линию `Продолжить активную рабочую
    линию`; теперь там остаётся честное `ещё нет данных`.
  - machine-readable bootstrap summary тоже выровнен: если rendered transcript
    отсутствует, `latest_rendered_transcript` больше не заполняется текстом
    `ещё нет данных` как будто это реальное значение, а сохраняется как честный
    `null`.
  - human compact-chat тоже выровнен по reply-prefix: если `reply_prefix` в
    payload отсутствует или пуст, оператор больше не видит fake KPI-строку
    `Burn guard: н/д`, а получает честное `ещё нет данных`.
  - prompt-level `execctl` summary тоже выровнен: если `resume_state`
    отсутствует, prompt больше не сочиняет псевдо-состояние `n/a`, а использует
    честный neutral marker `?`, не выдавая это за реальное runtime state.
  - synthetic runtime fallback тоже выровнен: если и `handoff`, и `restore`
    не дают meaningful headline/next_step, machine-readable continuity больше не
    подставляет текст `ещё нет данных` внутрь `active_workline_summary.details`,
    а сохраняет там честные `null`.
  - соседний helper-level `next_step` fallback тоже выровнен: `compact` и
    `rotate` больше не сочиняют `продолжить работу ...` как обязательный шаг,
    если meaningful `next_step` нет ни в `restore`, ни в `handoff`; теперь там
    остаётся честное `ещё нет данных`.
  - human startup/runtime diagnostics тоже выровнены по языку и смыслу: если
    текстовые поля отсутствуют, `startup` больше не печатает `bridge-notes: n/a`,
    а `startup runtime state` больше не показывает `resume_state/action_kind/lease_owner_state`
    как `n/a`; теперь в этих user-facing местах пишется честное
    `ещё нет данных`.
  - prompt-level `execctl_resume_contract` summary теперь тоже не принимает
    whitespace-only `resume_state`, `required_return_headline` и
    `required_return_next_step`: если там нет реального текста, summary не
    делает вид, что это валидное resume-сообщение.
  - startup runtime gate тоже выровнен по fail-closed логике: если
    `chat_start_restore.execctl_resume_state` или
    `required_return_task.headline/next_step` отсутствуют либо состоят только из
    пробелов, `startup_execution_gate` больше не подставляет ложный `clear` или
    пустые строки, а сохраняет `null`, чтобы отсутствие данных не маскировалось
    под “всё чисто”.
  - тот же drift убран и из верхнего startup surface: structured
    `execctl_resume_obligation`, top-level `chat_start_restore.execctl_resume_state`
    и startup prompt больше не подставляют `clear`, если `resume_state`
    отсутствует или состоит только из пробелов; теперь такое состояние
    сохраняется как `null` и prompt не делает вид, что возврат “чисто закрыт”.
  - соседний no-restore fallback тоже выровнен: если самого
    `execctl_resume_contract` нет, `chat_start_restore` и startup prompt больше
    не сочиняют `execctl_resume_obligation.resume_state = clear`; теперь в этом
    контуре сохраняется честный `null`, чтобы отсутствие restore-contract не
    маскировалось под “возврат точно чист”.
  - исправлен front-door drift для `continuity handoff`: если локальный
    `observe /api/continuity-handoff` недоступен, `./scripts/continuity_handoff.sh`
    теперь уходит в канонический launcher `scripts/amai_exec.sh`, а не в
    устаревший прямой contour по похожему локальному binary path. Это
    сохраняет единый freshness/build policy: launcher переиспользует свежий
    local binary и rebuild-ит только когда binary отсутствует или устарел.
    Добавлен regression proof `./scripts/proof_continuity_handoff_frontdoor.sh`,
    который специально ломает API bind и требует быстрый успешный handoff через
    тот же launcher contour с реальным обновлением
    `state/continuity-imports/amai/live-handoff.md`.
  - соседний `observe` front-door contour тоже materialized безопасно:
    `./scripts/ensure_observe_frontdoor.sh` теперь может быстро поднять
    `observe serve` только когда bind реально отсутствует, а
    `./scripts/proof_observe_frontdoor_autostart.sh` требует не только
    успешный shell `continuity_handoff`, но и проход соседних read-side
    wrappers `client_budget_root_cause.sh` и `client_budget_gate.sh`, чтобы
    front-door не был “зелёным” только для одного handoff-path.
  - базовые shell continuity wrappers выровнены на один канонический launcher:
    `continuity_startup.sh`, `continuity_startup_state.sh`,
    `continuity_restore.sh`, `continuity_answer.sh`,
    `continuity_compact_chat.sh`, `continuity_client_budget_target.sh` и
    hidden fallback branch внутри `continuity_handoff.sh` теперь всегда
    делегируют в `scripts/amai_exec.sh`, а не держат рядом собственные прямые
    `./target/release/amai` fast-path. Это убирает stale startup/runtime drift,
    когда wrapper мог обойти общий freshness/build policy и записать старый
    startup artifact после уже обновлённого source tree. Missing `--details-file`
    в `continuity_handoff.sh` по-прежнему возвращает каноническую ошибку
    `failed to read ...`, но уже через тот же launcher contour. Обновлён
    regression proof `./scripts/proof_continuity_shell_release_fallback.sh`
    (legacy filename сохранён), который теперь проверяет не release-only
    fallback, а launcher-routing/integrity truth: все перечисленные wrappers
    обязаны пройти через `scripts/amai_exec.sh`, а proof дополнительно ловит
    missing-details negative path для handoff.
  - **Архив удалённого compact-chat contour (не current proof surface):** следующие записи до handoff transport matrix описывают прежний `continuity_compact_chat.sh` и связанные proof-файлы; они сохранены только как история и не должны использоваться как действующий gate.
  - соседний front-door payload contract был выровнен и для delivery wrappers:
    `continuity_compact_chat.sh` и `continuity_client_budget_target.sh` больше
    не принимают любой non-empty API body как будто это валидный projection.
    Если `/api/client-budget-compact-chat` или `/api/client-budget-target`
    возвращают non-empty, но structurally invalid JSON surface, wrappers теперь
    explicit fail-closed пишут `continuity compact chat: invalid API payload`
    или `continuity client budget target: invalid API payload` и завершаются
    кодом `12`, вместо неявного jq/set-e abort либо `null`-projection. Добавлен
    hostile proof `./scripts/proof_continuity_frontdoor_invalid_payload_fail_closed.sh`,
    который stub-ит front-door и подсовывает malformed payload для обоих
    delivery surfaces.
  - этот же front-door contract теперь дотянут и до semantic-invalid payload:
    `continuity_compact_chat.sh`, `continuity_client_budget_target.sh` и
    `continuity_handoff.sh` больше не считают успехом JSON, где top-level key
    есть, но обязательные вложенные поля отсутствуют или имеют неправильный
    тип. Такие ответы теперь explicit fail-closed surface-ят
    `invalid API payload` с кодом `12`, вместо того чтобы пропустить частичный
    projection как “валидный”. Добавлен hostile proof
    `./scripts/proof_continuity_frontdoor_semantic_invalid_payload_fail_closed.sh`,
    который подсовывает syntactically valid, но structurally/semantically
    неполный payload для всех трёх wrappers.
  - semantic-invalid boundary tightened дальше, а не оставлен на уровне “есть
    объект и несколько полей”: `continuity_compact_chat.sh` теперь режет blank
    `handoff.headline/next_step`, `continuity_client_budget_target.sh` режет
    boundary-invalid и type-invalid `target_percent` вне канонического набора
    `0..100 step 10` и blank operator text, а `continuity_handoff.sh` требует
    не только nested handoff object, но и `status == ok` плюс непустые
    `headline/next_step` и project/namespace codes. Это значит, что front-door
    больше не считает успехом “формально JSON, но по смыслу сломанный” payload
    с пустыми строками, ложным статусом, blank optional-field values,
    отсутствующими core identifiers или неканоническим/неправильного типа
    `target_percent`; hostile proof
    `./scripts/proof_continuity_frontdoor_semantic_invalid_payload_fail_closed.sh`
    теперь доказывает именно эти boundary/optional-field/type/id negative paths,
    включая blank handoff summary, missing/blank `project.code` и
    `namespace.code`, string/out-of-range `target_percent` и false-positive
    `status`.
  - соседний inter-script transition contract тоже теперь доказан отдельно:
    `./scripts/proof_continuity_frontdoor_transition_contract.sh` materialize-ит
    один валидный front-door sequence `compact-chat -> client-budget-target ->
    handoff` и одновременно hostile-доказывает, что payload shape одного шага не
    может быть silently принят следующим шагом как “свой” projection. То есть
    `compact-chat` отвергает `client-budget-target` shape, `client-budget-target`
    отвергает `compact-chat` shape, а `handoff` отвергает `client-budget-target`
    shape, вместо ложного зелёного межоболочечного перехода.
  - state-integrity boundary для этого же sequence теперь тоже materialized:
    `./scripts/proof_continuity_frontdoor_state_integrity.sh` доказывает, что
    при валидных `compact-chat` и `client-budget-target`, но fail-closed
    `continuity_handoff` на invalid API payload, canonical
    `state/continuity-imports/amai/live-handoff.md` не меняется вообще. То есть
    частичный межскриптовый sequence не оставляет Amai в полузаписанном
    continuity state и не маскирует failed handoff как “как будто запись уже
    произошла”.
  - transport-fallback sequence теперь тоже доказан на том же контуре:
    `./scripts/proof_continuity_frontdoor_transport_fallback_sequence.sh`
    materialize-ит валидные `compact-chat` и `client-budget-target` через
    front-door, затем ломает `/api/continuity-handoff` transport-level exit code
    (`curl` failure path) и доказывает, что shell `continuity_handoff.sh`
    уходит в быстрый local release fallback, успевает записать canonical
    handoff и не оставляет sequence в подвешенном состоянии. То есть transport
    failure на последнем шаге теперь доказан как recoverable continuity path, а
    не как тихая потеря handoff.
  - **Текущий handoff proof surface начинается здесь:** transport failure matrix для handoff fallback прикрыт:
    `./scripts/proof_continuity_handoff_transport_failure_matrix.sh` прогоняет
    как минимум `curl` exit `7`, `28` и `56` на `/api/continuity-handoff` и
    доказывает, что shell `continuity_handoff.sh` не завязан на один timeout
    case, а уходит в тот же быстрый local release fallback на нескольких
    реальных transport failure ветках, каждый раз записывая корректный canonical
    handoff в bounded latency budget.
  - success-path isolation для этого же handoff contour теперь тоже отдельным
    proof-ом зафиксирован: `./scripts/proof_continuity_handoff_frontdoor_success_path.sh`
    временно убирает и `target/release/amai`, и `scripts/amai_exec.sh`, оставляя
    только валидный front-door payload, и доказывает, что shell
    `continuity_handoff.sh` успешно завершает API path без неявной зависимости от
    local fallback. Это закрывает риск “fallback механизм тихо вмешивается даже в
    normal success path”.
  - concurrent write race для canonical handoff теперь тоже прикрыт отдельным
    hostile proof `./scripts/proof_continuity_frontdoor_concurrent_handoff_race_condition.sh`:
    два одновременных thread-bound Rust handoff writer работают в уникальном
    временном proof-проекте и должны вернуть валидный JSON, а итоговый
    `state/continuity-imports/<proof-project>/live-handoff.md` обязан остаться
    цельным, без дублированных `headline/next_step` линий и без изменения
    рабочей continuity-линии проекта `amai`.
  - bounded soak для repeated transport-fallback handoff тоже теперь materialized:
    `./scripts/proof_continuity_handoff_transport_fallback_bounded_soak.sh`
    прогоняет `12` подряд shell `continuity_handoff.sh` запусков при сломанном
    `/api/continuity-handoff` transport path (`curl exit 28`), требует валидный
    JSON и fresh canonical handoff на каждой итерации, не допускает drift в
    `live-handoff.md`, и дополнительно держит bounded latency contract
    (`max_single_ms <= 5000`, `total_ms <= 25000`). Это уже не разовая fallback
    демонстрация, а proof, что repeated recoverable handoff path остаётся
    устойчивым и не расползается под короткой серией последовательной нагрузки.
  - short burst transport-failure layer теперь тоже материализован:
    `./scripts/proof_continuity_handoff_transport_failure_burst.sh` поднимает
    `8` одновременных `continuity_handoff.sh` при принудительном front-door
    `curl exit 56`, требует валидный JSON от каждого процесса, bounded total
    latency и целостный canonical `live-handoff.md` без дублированных
    `headline/next_step` линий. Это закрывает не только serial soak, но и
    короткий burst fallback path под одновременным transport failure давлением.
  - restart-like idempotency boundary для canonical handoff тоже теперь
    зафиксирован: `./scripts/proof_continuity_handoff_restart_idempotency.sh`
    повторяет один и тот же `continuity_handoff.sh` input дважды через тот же
    fallback-capable shell path и доказывает, что canonical `live-handoff.md`
    остаётся single-entry и не меняет semantic payload для идентичного replay.
    Это не crash-safe durability proof, но уже закрывает важный restart-like
    хвост: identical replay не плодит дубликаты и не искажает последний
    canonical handoff.
  - отдельно materialized и более глубокий state-side-effect слой той же
    идемпотентности: `./scripts/proof_continuity_handoff_state_side_effect_idempotency.sh`
    повторяет идентичный `continuity handoff` на одном и том же
    `project/namespace/agent_scope/thread` и доказывает, что replay больше не
    создаёт новый `authoritative_event_id`, не раздувает
    `continuity_handoff`/`working_state_event` snapshots, не плодит ledger/history
    записи и не меняет semantic restore state. Разрешён только lease heartbeat
    refresh, а не новый смысловой handoff.
  - после этого был найден и закрыт ещё более глубокий resource-growth хвост:
    identical replay всё ещё наращивал `working_state_restore` snapshots
    (`1 -> 2 -> 3 -> ...`) из-за того, что persisted restore payload не имел
    стабильного `source_event_id`, а observability insert трактовал каждый
    refresh как новую snapshot-строку.
  - fix materialized в двух местах:
    - persisted `working_state_restore` payload теперь несёт
      `_observability.source_event_id = authoritative_event_id` и
      `source_kind = working_state_restore_runtime`;
    - `insert_observability_snapshot` теперь для `working_state_restore`
      разрешает update-in-place той же mutable snapshot-строки при том же
      `source_event_id` и более новом `captured_at_epoch_ms`, вместо silent row
      growth.
  - новый bounded soak
    `./scripts/proof_continuity_handoff_state_side_effect_bounded_soak.sh`
    прогоняет `12` одинаковых replay подряд и доказывает, что теперь не растут
    ни `continuity_handoff`, ни `working_state_event`, ни
    `working_state_restore`, а lease heartbeat продолжает честно обновляться.
  - отдельный более глубокий runtime fix materialized и на уровне observability:
    persisted `working_state_restore` snapshot теперь получает стабильный
    `_observability.source_event_id = authoritative_event_id`, а insert-path для
    `working_state_restore` допускает только узкое update-in-place той же mutable
    snapshot-строки при том же `source_event_id` и более новом
    `captured_at_epoch_ms`. Это закрывает реальный resource-growth defect, где
    identical replay уже не плодил новые `continuity_handoff` и
    `working_state_event`, но всё ещё раздувал `working_state_restore`
    snapshot-count (`1 -> 2 -> 3 -> ...`).
  - regression закреплён Rust-native runtime test
    `working_state_restore_snapshot_reuses_same_row_for_newer_same_authoritative_event`
    и bounded soak
    `./scripts/proof_continuity_handoff_state_side_effect_bounded_soak.sh`:
    одинаковый replay теперь удерживает `continuity_handoff = 1`,
    `working_state_event = 1`, `working_state_restore = 1`, не искажает restore
    payload и не ломает bounded latency contract.
  - boundary-path coverage для этого же narrow rule тоже materialized:
    - `persisted_restore_snapshot_payload` не проставляет fake
      `_observability.source_event_id`, если `authoritative_event_id` реально нет;
    - `working_state_restore` с тем же `source_event_id`, но без нового
      `captured_at_epoch_ms`, всё равно reuse-ит ту же snapshot-строку, а не
      наращивает count;
    - другой `source_event_id` при том же timestamp по-прежнему создаёт новую
      строку и не схлопывается ошибочно в старую.
  - temporal regression тоже закрыт отдельно: replay со старым
    `captured_at_epoch_ms` и тем же `source_event_id` больше не имеет права
    перетирать более новый `working_state_restore` payload. Он засчитывается как
    replay для observability history, но сохраняет более свежий payload как
    authoritative runtime snapshot.
  - следующий узкий корень тоже materialized, а не оставлен на словах:
    `prepare_observability_payload("working_state_restore", ...)` теперь
    fail-closed режет malformed update payload, если:
    - нет `working_state_restore` object root;
    - нет непустых `project.code` / `namespace.code`;
    - `captured_at_epoch_ms` не integer;
    - `_observability.source_event_id` не совпадает со
      `state_lineage.authoritative_event_id`.
  - concurrent boundary-path тоже прикрыт Rust-native runtime test:
    одновременный newer/older replay одного и того же
    `authoritative_event_id` удерживает single-row `working_state_restore`
    snapshot и оставляет authoritative payload за более новым состоянием, а не
    даёт гонке перетереть его старым replay.
  - partial malformed path и mixed-quality concurrent path тоже отдельно
    закрыты:
    - частично битый payload с живым root, но без `namespace.code`, теперь
      fail-closed отвергается так же жёстко, как и полностью malformed shape;
    - одновременный valid + malformed replay одного и того же
      `authoritative_event_id` больше не может испортить stored row: valid
      payload materialize-ится, malformed ветка падает с ошибкой, а snapshot
      остаётся single-row без ложного replay-growth.
  - combined invariant drift тоже не оставлен серой зоной: payload, который
    одновременно ломает `namespace.code` и `source_event_id /
    authoritative_event_id` agreement, fail-closed отвергается детерминированно,
    а не проходит частично из-за того, что проверка сработала только по одному
    инварианту.
  - same-timestamp collision policy для одного и того же
    `authoritative_event_id` теперь тоже выведена из неявной гонки в явный
    контракт: `working_state_restore` при одинаковом
    `captured_at_epoch_ms` больше не делает silent last-writer-wins. Первый
    authoritative payload сохраняется, последующие same-timestamp divergent
    replays учитываются как `replay_count`, но не имеют права перетирать stored
    payload.
  - update-path atomicity тоже отдельно доказана: malformed
    `update_observability_snapshot_payload` fail-closed ломается до mutation,
    existing row не меняется, `replay_count` не растёт и в snapshot не остаётся
    полу-обновлённое состояние.
  - same-timestamp mixed-quality collision тоже не оставлена серой зоной:
    если у одного `authoritative_event_id` одновременно приходят valid payload и
    malformed same-timestamp payload, valid row materialize-ится как
    authoritative, malformed ветка fail-closed падает, а stored snapshot не
    получает ни overwrite, ни ложный replay-growth.
  - infrastructure-level write failure path для `observability_snapshots` тоже
    теперь доказан отдельными hostile runtime tests:
    - если connection теряется до `working_state_restore` initial insert, новая
      snapshot-строка не materialize-ится вообще;
    - если connection теряется перед update существующей snapshot-строки,
      existing payload и `replay_count` остаются прежними, то есть write failure
      не оставляет полусостояние и не портит already authoritative row.
  - ambiguity layer для исхода insert теперь тоже перестал быть немой:
    `observability insert` получил отдельную test-only error classification с
    различением `before_write` и `outcome_unknown_after_write`, по тому же
    принципу, который уже materialized в `replace_document_index`.
  - это прикрыто отдельными hostile runtime tests:
    - forced `before_write` гарантирует, что строка не появилась вообще;
    - forced `outcome_unknown_after_write` гарантирует, что строка уже
      materialized в базе, даже если caller получил ambiguous failure вместо
      normal success-path.
  - после этого был закрыт следующий caller-side разрыв:
    `refresh_restore_snapshot` и оба force-refresh пути для
    `working_state_restore` больше не обрываются на ambiguous insert, оставляя
    truth в `observability_snapshots` уже обновлённой, а `restore_pack`
    устаревшим. Теперь при `outcome_unknown_after_write` caller восстанавливает
    `snapshot_id` по canonical `event_key` и всё равно materialize-ит
    `workspace_restore_pack`, то есть верхний runtime surface догоняет уже
    состоявшуюся truth-запись вместо silent divergence.
  - это прикрыто отдельным runtime test:
    `force_refresh_restore_snapshot_outcome_unknown_after_write_still_materializes_restore_pack`
    доказывает, что ambiguous insert не рвёт связку
    `working_state_restore snapshot -> restore_pack`.
  - следующий нижний race-layer для `restore_pack` тоже закрыт:
    `create_restore_pack` больше не делает голый `check-then-insert` для одного
    и того же `source_snapshot_id`. Теперь этот путь сериализуется
    PostgreSQL advisory lock-ом по `namespace_id + pack_kind + source_snapshot_id`,
    поэтому два параллельных materialize-вызова не могут quietly наплодить две
    одинаковые canonical restore-pack строки.
  - это прикрыто hostile runtime test
    `create_restore_pack_concurrent_same_source_snapshot_reuses_single_row`:
    он специально растягивает окно между `lookup` и `insert` и потом запускает
    два concurrent `create_restore_pack` на одном snapshot; обе ветки обязаны
    вернуть один и тот же `restore_pack_id`, а count по
    `project/namespace/pack_kind/source_snapshot_id` должен остаться `1`.
  - соседний semantic-conflict слой для того же `source_snapshot_id` тоже больше
    не тихий: если второй `create_restore_pack` несёт уже другой canonical
    payload/headline/summary/evidence, путь теперь режется fail-closed вместо
    молчаливого возврата первой строки.
  - это прикрыто двумя отдельными hostile runtime tests:
    - `create_restore_pack_same_source_snapshot_conflicting_payload_is_rejected`;
    - `create_restore_pack_concurrent_same_source_snapshot_conflicting_payload_preserves_first_row`.
  - success-path contract для точного replay теперь тоже явно доказан:
    одинаковый `workspace_restore_pack` на том же `source_snapshot_id` обязан
    вернуть тот же `restore_pack_id`, не плодить вторую строку и не мутировать payload.
  - это прикрыто runtime test
    `create_restore_pack_exact_replay_reuses_same_row_without_mutation`.
  - DB-native boundary за ложным `source_snapshot_hint.verified_exists` тоже теперь
    доказан отдельно: если caller соврал про существование `source_snapshot_id`,
    app-layer может пропустить lookup, но PostgreSQL `FOREIGN KEY` всё равно режет
    запись fail-closed и не оставляет строки.
  - это прикрыто runtime test
    `create_restore_pack_missing_snapshot_behind_verified_hint_fails_before_write`.
  - соседние DB-native `CHECK` boundaries для `pack_kind` и `derivation_kind`
    тоже теперь доказаны отдельно: если caller подаёт недопустимое enum-значение,
    `create_restore_pack_detailed` обязан вернуть `BeforeWrite`, а truth-row не
    должна появиться вообще.
  - это прикрыто runtime tests:
    - `create_restore_pack_invalid_pack_kind_fails_before_write`;
    - `create_restore_pack_invalid_derivation_kind_fails_before_write`.
  - delete-path identity bypass через `source_snapshot_id` тоже теперь закрыт
    на уровне schema migration: `restore_packs_source_snapshot_id_fkey` переведён
    с `ON DELETE SET NULL` на `ON DELETE RESTRICT`, поэтому canonical
    `workspace_restore_pack` больше нельзя silently orphan-ить удалением
    `observability_snapshot`.
  - это прикрыто runtime test
    `restore_pack_schema_rejects_source_snapshot_delete_while_restore_pack_depends_on_it`,
    который materialize-ит `workspace_restore_pack`, применяет live migration
    block для FK и доказывает `FOREIGN_KEY_VIOLATION` на delete-path с
    сохранением `source_snapshot_id` у canonical row.
  - тот же identity-law теперь materialized и как прямой schema `CHECK`:
    `workspace_restore_pack` больше нельзя держать с `NULL source_snapshot_id`
    даже через raw SQL или будущий app-bypass.
  - это прикрыто runtime test
    `restore_pack_schema_rejects_raw_workspace_restore_pack_without_source_snapshot`,
    который после migration block доказывает `CHECK_VIOLATION` на raw insert.
  - historical dirty orphan rows для этого же инварианта теперь не просто
    запрещаются на будущее, а канонически вычищаются самой migration-логикой
    перед установкой `CHECK`.
  - это прикрыто runtime test
    `restore_pack_workspace_source_snapshot_check_migration_deletes_dirty_orphans_and_is_idempotent`,
    который вставляет raw orphan `workspace_restore_pack` с `NULL source_snapshot_id`,
    прогоняет migration дважды и доказывает, что строка удаляется, а повторный
    прогон остаётся идемпотентным.
  - destructive cleanup этого migration contour теперь доказан и как
    transactional fail-closed path: если migration падает после cleanup шага,
    orphan row не теряется частично, а откатывается вместе со всем batch.
  - это прикрыто runtime test
    `restore_pack_workspace_source_snapshot_check_migration_failure_rolls_back_cleanup`,
  - live `bootstrap_schema()` и `bootstrap_schema_is_current()` для этого же
    source-identity law теперь доказаны не только текстовым drift-guard, но и
    functional-equivalence proof: если schema искусственно деградировать обратно
    до `ON DELETE SET NULL` и убрать conditional `CHECK`, а затем вставить dirty
    orphan `workspace_restore_pack`, bootstrap обязан восстановить оба закона и
    вычистить orphan до passing currentness-state.
  - это прикрыто runtime test
    `bootstrap_schema_restores_restore_pack_source_identity_law_and_cleans_dirty_orphans`,
  - raw read-path для `restore_pack` теперь тоже fail-closed: `get_restore_pack`
    больше не имеет права сериализовать исторически грязный
    `workspace_restore_pack` с `NULL source_snapshot_id` как будто это валидная
    canonical запись.
  - это прикрыто runtime test
    `get_restore_pack_rejects_dirty_workspace_restore_pack_without_source_snapshot`,
  - same-source read/recovery selector для `workspace_restore_pack` теперь
    выровнен с bootstrap dedupe policy: lookup и ambiguity-recovery больше не
    выбирают строку только по `created_at DESC`, а используют тот же canonical
    порядок `captured_at_epoch_ms DESC NULLS LAST, created_at DESC, restore_pack_id DESC`.
  - смысл этого закона явный: recovery/read-path обязан предпочитать наиболее
    свежую и наиболее полно surfaced source-time строку, а `created_at` и
    `restore_pack_id` разрешены только как deterministic fallback tie-breakers,
    а не как замена source-time semantics.
  - это прикрыто runtime test
    `lookup_restore_pack_by_source_snapshot_id_prefers_canonical_newer_source_time_for_dirty_duplicates`
    и companion-case
    `lookup_restore_pack_by_source_snapshot_id_prefers_non_null_source_time_for_dirty_duplicates`,
  - следующий consumer-side gap вокруг `restore_pack` тоже теперь закрыт: для
    non-core writer paths (`client_budget_target_update`,
    `host_current_thread_control_feedback`, `retrieval_context_pack`) truth больше
    не схлопывается в ложный total failure, если primary `working_state_event`
    уже durably записан, а derivative `refresh_restore_snapshot` сломался.
  - вместо generic `Err` эти paths теперь возвращают явный
    `working_state_write_status = degraded_after_primary_write` и пробрасывают
    warning в user-facing payload/JSON surface, чтобы оператор видел честное
    `event persisted, restore refresh degraded`, а не фиктивное «ничего не
    произошло».
  - это прикрыто runtime test
    `record_client_budget_target_event_reports_degraded_refresh_after_primary_write`,
    `record_context_pack_event_reports_degraded_refresh_after_primary_write` и
    unit guard
    `client_budget_host_control_launch_api_summary_preserves_working_state_write_status`,
  - companion outer-surface contract тоже теперь зафиксирован: `working_state_write_status`
    не теряется на summary-first host-control payload и не срезается на
    model-visible context-pack compaction.
  - это прикрыто тестами
    `thread_bound_host_control_feedback_payload_stays_summary_first`,
    `non_thread_host_control_feedback_payload_stays_summary_first` и
    `context_pack_payload_preserves_working_state_write_status_marker`,
  - consumer-side last-mile for these degraded markers тоже теперь закрыт:
    dashboard/observe surfaces, которые раньше смотрели только на
    `chat_notice/operator_notice.message_text`, теперь доклеивают
    `working_state_write_status.warning` в реально показываемый notice/toast text
    вместо того, чтобы silently держать warning только в JSON.
  - это означает, что degraded marker теперь не просто preserved-in-payload, а
    уже реально surfaced оператору на `client_budget_target_update`,
    `host_current_thread_control_launch` и `host_current_thread_control_feedback`
    путях, даже если consumer читает notice-first surface.
  - source-level direct-payload gap для `client_budget_target_update` тоже теперь
    закрыт: producer в `continuity` больше не отдаёт «чистый»
    `operator_notice.message_text` с warning только в соседнем поле.
  - теперь `client_budget_target_update.operator_notice.message_text` сам уже
    доклеивает degraded `working_state_write_status.warning`, а
    `operator_notice` ещё и несёт сам `working_state_write_status`, так что
    summary-first/direct-payload consumers не обязаны ждать downstream
    observe/dashboard enrichment, чтобы увидеть degraded-after-primary-write.
  - companion downstream correction тоже materialized сразу: после source-level
    enrichment `observe_page_api` для `client_budget_target_update` больше не
    доклеивает тот же warning второй раз поверх уже enriched
    `operator_notice.message_text`, а предпочитает source-level notice как
    canonical message и уходит в fallback append только если source-level text
    отсутствует или пустой.
  - companion dashboard correction тоже теперь pinned: UI target/host-control
    consumers больше не используют raw append helper для already-enriched notice
    paths, а предпочитают source notice как canonical message и используют
    warning-only fallback только при пустом source notice.
  - notice-first summary gap у `client_budget_host_control_launch` тоже теперь
    закрыт: API-level `chat_notice` больше не теряет
    `working_state_write_status`, если consumer читает только notice и не
    разбирает sibling `client_budget_host_control_launch`.
  - companion runtime-summary gap тоже теперь закрыт: compact
    `latest_repo_working_state_restore` budget projection больше не выкидывает
    `working_state_write_status` из `recent_actions[*].host_current_thread_control_feedback`,
    если degraded marker уже присутствует в authoritative restore payload.
  - это значит, что summary-first runtime consumers не теряют degraded
    `after_primary_write` signal при compaction working-state history до
    client-budget surfaces.
  - companion `observe` contract proof теперь тоже pinned на том же инварианте:
    existing broad test для compact budget restore больше не проверяет только
    trimming critical fields, а ещё и требует сохранения degraded
    `working_state_write_status` внутри
    `recent_actions[*].host_current_thread_control_feedback`.
  - wrapper preview gap над тем же contour тоже теперь закрыт: broad proof для
    `compact_budget_snapshot_preview_payload` требует, чтобы degraded
    `working_state_write_status` дошёл и через top-level
    `latest_repo_working_state_restore` preview path, а не только через direct
    `compact_working_state_restore_for_budget`.
  - отдельный source-of-truth drift в preview builder тоже теперь закрыт:
    `collect_client_budget_snapshot_from_db` больше не игнорирует
    `latest_repo_restore_override` при materialization поля
    `latest_repo_working_state_restore`, а использует тот же authoritative
    override/payload contour, который уже был выбран для lease-maintenance.
  - это убирает риск тихого stale DB refetch в preview path, когда caller
    специально передал свежий in-memory restore override.
  - sibling summary-first drift в compact-chat API summary тоже теперь закрыт:
    `compact_chat_api_summary` больше не режет `operator_notice.kind`, так что
    compact-chat notice identity не теряется при summary reshaping и остаётся
    симметричной соседним notice-first surfaces.
  - отдельный delivery-surface drift в том же compact-chat contour тоже теперь
    закрыт: observe API больше не пересчитывает `delivery_surface_notice.kind`
    поверх уже materialized `operator_notice.kind`, а предпочитает source notice
    как authoritative и уходит в `host_launch.status` fallback только если
    source kind отсутствует или пустой.
  - аналогичный source-first drift в `client_budget_target_update` path тоже
    теперь закрыт: `observe_page_api` больше не держит отдельный hardcoded
    `chat_notice.kind`, а предпочитает canonical producer-side
    `operator_notice.kind` и уходит в старый literal fallback только если source
    kind отсутствует или пустой.
  - тот же target-update notice contour теперь выровнен и по thread identity:
    continuity payload materialize-ит `operator_notice.thread_id`, а
    `observe_page_api` предпочитает source thread-id для `chat_notice` и уходит
    в query fallback только если source значение blank/missing.
  - тот же drift-class закрыт и для `client_budget_host_control_launch`
    chat-notice wrapper: он больше не держит отдельно hardcoded `kind` /
    `feedback_kind`, а предпочитает canonical producer-side `operator_notice`
    fields и уходит в старый fallback только при missing/blank source values.
  - этот же launch chat-notice wrapper теперь выровнен до полного source-first
    контракта: `command_id` и `message_text` тоже больше не считаются
    implicitly canonical из sibling payload, а предпочитают
    producer-side `operator_notice` и уходят в старый computed fallback только
    если source поля blank/missing.
  - тот же launch helper теперь добит и по thread identity: `thread_id` /
    `thread_id_hint` больше не доверяют аргументу wrapper-а сильнее, чем уже
    materialized `operator_notice.thread_id`, и уходят в arg fallback только
    если source thread-id blank/missing.
  - sibling source-first drift теперь закрыт и для non-thread
    `client_budget_host_control_feedback` top-level `chat_notice`: observe API
    больше не держит отдельную локально собранную identity/message ветку поверх
    уже materialized `operator_notice`, а предпочитает source
    `kind` / `message_text` / `feedback_kind` и уходит в старый computed
    fallback только если source поля пустые или отсутствуют.
  - этот же feedback chat-notice helper теперь добит до полного source-first
    identity contour: `command_id` тоже больше не берётся только из sibling
    payload, а предпочитает producer-side `operator_notice.command_id` и
    уходит в старый fallback только если source значение blank/missing.
  - feedback chat-notice contour теперь симметрично выровнен и по thread
    identity: producer-side `operator_notice` materialize-ит `thread_id`, а
    helper предпочитает `operator_notice.thread_id` и падает назад на arg
    fallback только если source thread-id blank/missing.
  - этот же source-first law теперь симметрично закрыт и по `reply_prefix`:
    `client_budget_target_update`, `client_budget_host_control_launch` и
    non-thread `client_budget_host_control_feedback` больше не тянут
    `chat_notice.reply_prefix` только из sibling guard/payload, а materialize-ят
    `operator_notice.reply_prefix` на producer-side и предпочитают source
    notice в observe wrappers, уходя в старый guard fallback только при
    blank/missing source.
  - sibling compact-chat contour теперь тоже выровнен по thread identity:
    `continuity_compact_chat` materialize-ит `operator_notice.thread_id`, а
    observe wrapper для `delivery_surface_notice/chat_notice` предпочитает
    source thread-id и уходит в query fallback только если source значение
    blank/missing, то есть compact-chat notice больше не держит thread identity
    только как outer wrapper projection.
  - последний прямой top-level notice builder в `observe_page_api` тоже больше
    не живёт отдельно от source-of-truth: `agent_display_name_update` теперь
    materialize-ит canonical `operator_notice` внутри payload и уже от него
    строит `chat_notice`, вместо локального inline-JSON без canonical notice
    surface.
  - non-observe retrieval contour тоже выровнен на тот же truth-law:
    same-thread cache-reuse payload для context pack теперь materialize-ит
    `working_state_write_status` прямо в reuse builder, а не полагается молча
    на более поздний token-budget side-effect; из-за этого degraded marker не
  - target-update observe wrapper теперь тоже выровнен до одного
    source-first builder: top-level `chat_notice` больше не собирается
    полуручным inline JSON прямо в handler, а materialize-ится через общий
    helper `client_budget_target_chat_notice_payload`, который предпочитает
    canonical producer-side `operator_notice` fields и уходит в старые
  - compact-chat observe wrapper теперь тоже выровнен до одного helper-level
    source-of-truth contour: `delivery_surface_notice` / `chat_notice` больше
    не живут как локальная inline-ветка в handler, а materialize-ятся через
    `compact_chat_delivery_surface_notice_payload`, так что canonical source
    fields и existing kind/thread fallbacks закреплены в одном месте, а не в
    ручной дублирующей сборке.
  - после этого full observe-sweep по `src/observe` больше не находит живых
    top-level `chat_notice` / `delivery_surface_notice` inline builders этого
    drift-класса: остаются только helper-based сборки
    (`client_budget_target_chat_notice_payload`,
    `client_budget_host_control_launch_chat_notice`,
    `client_budget_host_control_feedback_chat_notice`,
    `compact_chat_delivery_surface_notice_payload`) и один прямой
    pass-through `chat_notice = operator_notice` для
    `agent_display_name_update`.
  - следующий non-observe consumer contour тоже теперь прикрыт единым
    contract-proof: `amai_context_pack` в `mcp.rs` больше не полагается только
    на разрозненные helper-тесты для warning/payload preservation, а собирает
    итоговый tool surface через `context_pack_tool_result_payload`; отдельный
    regression теперь доказывает, что degraded
    `working_state_write_status` одновременно сохраняется в
    `structuredContent.context_pack` и доезжает до compact `content[0].text`
    summary-warning.
  - соседний `continuity_startup` MCP surface тоже теперь прикрыт end-to-end
    contract-test: помимо alias `delivery_surface_restore == chat_start_restore`
    теперь отдельно доказано, что compact `content[0].text`,
    `continuity_startup_summary` и delivery-surface alias остаются согласованы
    между собой, то есть startup tool-result больше не опирается только на
    разрозненные structural assertions.
  - следующий summary-first MCP слой тоже добит пакетом, а не по одному tool:
    `amai_token_report`, `amai_memory_matrix` и `amai_observe_snapshot` теперь
    имеют end-to-end `tool_result` contract-tests, которые связывают compact
    `content[0].text` с соответствующими `*_summary` блоками в
    `structuredContent`, вместо прежнего summary-only покрытия.
  - low-priority informational MCP surfaces тоже теперь выровнены тем же
    contract pattern: `amai_list_projects`, `amai_list_namespaces`,
    `amai_stack_preflight` и `amai_benchmark_coverage` получили end-to-end
    `tool_result` assertions, так что compact text и summary blocks больше не
    живут как независимые непроверенные projections.
    message/kind/thread/reply-prefix fallbacks только при blank/missing source
    значениях.
    теряется на CLI/model-visible cache-reuse path, если caller читает payload
    до attach-side-effects.
  - отдельно закрыт и no-notice dashboard fallback для
    `host_current_thread_control_feedback`: если direct payload уже несёт
    enriched `message_text`, dashboard больше не переаппендит тот же warning в
    fallback toast path; warning append остаётся только для truly missing source
    message.
  - это прикрыто unit-тестами
    `append_working_state_warning_to_message_preserves_base_without_warning`,
    `append_working_state_warning_to_message_appends_degraded_warning` и
    `append_working_state_warning_to_message_ignores_whitespace_warning`,
    plus observe-page guards
    `client_budget_target_notice_message_prefers_source_level_notice_without_reappending`
    , `client_budget_target_notice_message_falls_back_to_default_with_warning`
    и `client_budget_target_notice_message_falls_back_when_source_notice_is_null`,
    plus dashboard structural guard
    `dashboard_html_uses_source_notice_fallback_helper_for_enriched_write_status_surfaces`,
    plus host-control launch notice guard
    `client_budget_host_control_launch_chat_notice_preserves_working_state_write_status`
    , `client_budget_host_control_launch_chat_notice_preserves_missing_write_status_as_null`
    и `client_budget_host_control_launch_chat_notice_falls_back_when_source_fields_blank`,
    plus host-control feedback identity guards
    `client_budget_host_control_feedback_chat_notice_prefers_source_notice_fields`
    и
    `client_budget_host_control_feedback_chat_notice_falls_back_when_source_notice_blank`,
    plus runtime compaction guards
    `compact_working_state_restore_for_budget_preserves_host_feedback_write_status`
    и
    `compact_working_state_restore_for_budget_preserves_missing_host_feedback_write_status_as_null`,
    plus companion broad contract proof
    `compact_working_state_restore_for_budget_keeps_only_budget_critical_fields`,
    plus top-level preview proof
    `compact_budget_snapshot_preview_payload_trims_hourly_burn_and_alignment_to_essential_fields`,
    plus override-precedence guards
    `compact_latest_repo_working_state_restore_from_optional_payload_preserves_override_payload`
    и
    `compact_latest_repo_working_state_restore_from_optional_payload_preserves_missing_payload_as_empty_restore`,
    plus compact-chat summary guard
    `compact_chat_api_summary_drops_heavy_runtime_fields`,
    plus compact-chat delivery-surface notice-kind guards
    `compact_chat_delivery_surface_notice_kind_prefers_source_notice_kind`
    и
    `compact_chat_delivery_surface_notice_kind_falls_back_to_host_launch_status`,
    plus target-update notice-kind guards
    `client_budget_target_notice_kind_prefers_source_notice_kind`
    и
    `client_budget_target_notice_kind_falls_back_when_source_kind_missing`,
    plus host-control launch notice identity guards through
    `client_budget_host_control_launch_chat_notice_preserves_working_state_write_status`
    и
    `client_budget_host_control_launch_chat_notice_preserves_missing_write_status_as_null`,
    plus host-control feedback notice identity guards
    `client_budget_host_control_feedback_chat_notice_prefers_source_notice_fields`
    и
    `client_budget_host_control_feedback_chat_notice_falls_back_when_source_notice_blank`.
  - non-dashboard MCP consumer gap вокруг `retrieval_context_pack` тоже теперь
    закрыт: `amai_context_pack` plain-text summary больше не теряет degraded
    `working_state_write_status.warning`, если structured `context_pack` уже
    знает, что primary write persisted, а `refresh_restore_snapshot` degraded.
  - теперь compact MCP summary сохраняет свой короткий `ctx d=...` stats-prefix,
    но при degraded write-state честно доклеивает warning text, так что
    summary-first consumers не зависят от structured JSON, чтобы увидеть
    degraded-after-primary-write состояние.
  - это прикрыто unit-тестами
    `context_pack_tool_summary_appends_working_state_warning_when_present`,
    `append_working_state_warning_to_compact_summary_keeps_compact_summary_without_warning`
    и companion guard `context_pack_tool_payload_stays_compact_for_model_visible_output`.
  - соседний proof-harness для schema-sensitive `restore_pack` migration tests
    теперь serializes shared DDL contour через advisory lock на весь critical
    section, а не только на отдельные `ALTER TABLE` шаги, поэтому companion tests
    не ловят ложный `deadlock` при параллельных cargo-process проверках.
    который вставляет dirty orphan, запускает custom migration string с
    intentional SQL failure после `DELETE`, и доказывает, что orphan row
    остаётся на месте после rollback.
  - source-of-truth drift внутри самого bootstrap SQL для `restore_packs` тоже
    теперь закрыт: оба `CREATE TABLE IF NOT EXISTS ami.restore_packs` блока
    выровнены на один и тот же закон `ON DELETE RESTRICT` + conditional
    `workspace_restore_pack` source identity `CHECK`, так что свежий bootstrap
    и upgrade-path больше не расходятся по этой политике.
  - это прикрыто текстовым regression test
    `bootstrap_sql_restore_packs_create_blocks_keep_source_identity_law_aligned`,
    который проверяет обе create-секции `sql/000_bootstrap.sql` и fail-closed
    краснеет, если хотя бы один блок снова уйдёт в `ON DELETE SET NULL` или
    потеряет conditional `source_snapshot` invariant.
  - schema-layer truth boundary для same-source canonical row теперь materialized
    уже не только в Rust helper-логике, но и в PostgreSQL:
    `sql/000_bootstrap.sql` сначала канонически дедуплицирует старые
    `restore_packs` по `(project_id, namespace_id, pack_kind, source_snapshot_id)`,
    оставляя самую новую строку, а затем поднимает partial unique index
    `idx_ami_restore_packs_same_source_snapshot`.
  - это прикрыто raw runtime test
    `restore_packs_schema_rejects_raw_duplicate_same_source_snapshot`, который
    обходит helper `create_restore_pack` и доказывает, что вторая строка с тем же
    `source_snapshot_id` режется уже самим PostgreSQL `UNIQUE`-барьером.
  - bootstrap/migration-safety для этого schema-layer тоже теперь доказан:
    тот же dedupe+index блок можно безопасно прогонять на грязной базе с уже
    существующим same-source дублем и потом повторять второй раз без побочных
    эффектов.
  - это прикрыто runtime test
    `restore_packs_bootstrap_dedupe_prefers_newer_source_time_over_later_insert_and_is_idempotent`,
    который доказывает две вещи сразу:
    - dirty same-source duplicate схлопывается по канонической политике
      `captured_at_epoch_ms DESC NULLS LAST, created_at DESC, restore_pack_id DESC`;
    - повторный прогон bootstrap-блока остаётся идемпотентным и не ломает уже
      очищенное состояние.
  - это же теперь согласовано и с project law из `docs/OPERATIONS.md`: для
    historical delayed imports canonical row определяется сначала по semantic
    source-time (`captured_at_epoch_ms`), а не по позднему времени записи в БД.
  - это прикрыто ещё одним runtime test
    `restore_packs_bootstrap_dedupe_prefers_higher_source_time_even_if_inserted_earlier`,
    который доказывает, что более свежий по source-time пакет выживает даже если
    его строка была записана раньше, чем более поздний DB insert.
  - второй ключ этого же canonical `ORDER BY` тоже теперь доказан явно: если
    `captured_at_epoch_ms` совпал, bootstrap переключается на `created_at DESC`,
    и более новый DB row выигрывает tie честно и предсказуемо.
  - это прикрыто runtime test
    `restore_packs_bootstrap_dedupe_uses_created_at_when_source_time_ties`.
  - соседний schema-upgrade hazard с equal `created_at` тоже теперь закрыт:
    если у исторически грязных same-source дублей одинаковый `created_at`,
    canonical row больше не выбирается по случайному `UUID`, а предпочитает
    более высокий `captured_at_epoch_ms`.
  - это прикрыто runtime test
    `restore_packs_bootstrap_dedupe_prefers_higher_captured_at_when_created_at_ties`.
  - null/битый `captured_at_epoch_ms` в исторических дублях тоже уже закрыт тем
    же migration-контуром: поскольку в bootstrap такой случай деградирует в `NULL`,
    dedupe при равном `created_at` теперь предпочитает строку с реальным
    `captured_at_epoch_ms`, а `NULL` уходит вниз через `NULLS LAST`.
  - это прикрыто runtime test
    `restore_packs_bootstrap_dedupe_prefers_non_null_captured_at_when_created_at_ties`.
  - этот `NULLS LAST` path теперь отдельно доказан и для более жёсткого случая,
    когда строка без source-time приходит позже по `created_at`: даже тогда
    поздний DB insert не может вытеснить строку с реальным `captured_at_epoch_ms`,
    потому что bootstrap остаётся source-time-first.
  - это прикрыто runtime test
    `restore_packs_bootstrap_dedupe_prefers_non_null_source_time_over_later_created_at_with_null_source_time`.
  - самый нижний historical fallback тоже теперь доказан явно: если у same-source
    дублей одновременно нет semantic source-time с обеих сторон и `created_at`
    тоже совпал, bootstrap не оставляет выбор случайности, а детерминированно
    доходит до последнего tie-break `restore_pack_id DESC`.
  - это прикрыто runtime test
    `restore_packs_bootstrap_dedupe_uses_restore_pack_id_as_last_tiebreak_when_source_time_missing`.
  - соседний ambiguity-layer самого `create_restore_pack` тоже больше не немой:
    если `workspace_restore_pack` уже успел записаться, а caller получил
    `outcome_unknown_after_write`, `materialize_restore_pack` теперь
    восстанавливает canonical row по
    `project/namespace/pack_kind/source_snapshot_id` и не обрывает refresh path
    ложной ошибкой.
  - это прикрыто тремя отдельными тестами:
    - `create_restore_pack_forced_outcome_unknown_after_write_keeps_row_materialized`;
    - `create_restore_pack_forced_before_write_failure_leaves_no_row`;
    - `force_refresh_restore_snapshot_outcome_unknown_restore_pack_create_still_completes`.
  - после hostile proof был пойман отдельный runtime defect: worktree launcher
    `scripts/amai_exec.sh` оказался повреждённым как `0-byte` файл без
    executable bit. Канонический launcher восстановлен, а
    `./scripts/proof_continuity_shell_release_fallback.sh` усилен явной
    проверкой целостности launcher-а до proof и после trap-restore, чтобы
    следующий такой drift не проходил незаметно. Дополнительно добавлен
    hostile regression `./scripts/proof_continuity_shell_launcher_integrity_guard.sh`,
    который специально портит launcher до `0-byte` и требует немедленного
    fail-closed по preflight check, а не позднего зависания внутри proof.
  - соседний budget guard fail-open закрыт: `client_budget_reply_gate.sh`
    больше не имеет права тихо вернуть `0`, если не смог получить вообще
    никакой gate payload. Теперь он fail-closed пишет
    `client budget reply gate: no gate payload available` и завершаетcя
    отдельным кодом ошибки. Добавлен regression proof
    `./scripts/proof_client_budget_reply_gate_fail_closed.sh`, который
    временно выключает cache/gate helper и принудительно проверяет blocking-mode;
    при этом старый `./scripts/proof_client_budget_reply_gate_cache_fallback.sh`
    остаётся зелёным и доказывает, что нормальный cache fallback не сломан.
    Отдельно добавлен hostile malformed-payload proof
    `./scripts/proof_client_budget_reply_gate_invalid_payload_fail_closed.sh`,
    который подсовывает битый `client_budget_gate_cache.json` и требует
    explicit `client budget reply gate: invalid gate payload`, а не молчаливый
    проход или неявное падение глубже по jq/read path.
  - соседний `client_budget_system_markers.sh` тоже больше не имеет права
    quietly succeed без `root_cause` payload. Если ни shell helper, ни cache,
    ни direct binary fallback не смогли materialize `client_budget_root_cause`,
    script теперь fail-closed пишет
    `client budget system markers: no root cause payload available` и
    завершаетcя отдельным кодом ошибки вместо пустого “успешного” выхода.
    Добавлен hostile proof
    `./scripts/proof_client_budget_system_markers_fail_closed.sh`; при этом
    обычный `./scripts/client_budget_system_markers.sh` по-прежнему строит
    валидный marker JSON в нормальном runtime path.
  - deeper sibling drift закрыт и в самом `client_budget_gate.sh`: раньше при
    `--enforce-reply-gate` и полном отсутствии всех источников (`API`, cache,
    `client_budget_root_cause.sh`, `amai_exec.sh`, release/debug binary) script
    падал только неявно через `set -e` после пустого `gate_json`, без
    contract-level ошибки и без отдельного regression guard. Теперь он
    fail-closed пишет `client budget gate: no gate payload available` и
    завершаетcя кодом `12`. Добавлен hostile proof
    `./scripts/proof_client_budget_gate_fail_closed.sh`, который специально
    убирает все источники payload и требует именно этот explicit fail-closed.
    Отдельно добавлен hostile malformed-payload proof
    `./scripts/proof_client_budget_gate_invalid_payload_fail_closed.sh`,
    который подсовывает битый `client_budget_gate_cache.json` и требует тот же
    explicit fail-closed, а не неявное падение глубже по пайплайну.
  - ещё один соседний runtime хвост закрыт в `client_budget_root_cause.sh`:
    раньше при полном отсутствии всех источников (`API`, cache, `amai_exec.sh`,
    release/debug binary) script завершался грязным launcher-path error вроде
    `timeout: failed to run ... scripts/amai_exec.sh: No such file or directory`
    с кодом `127`, а не контрактной ошибкой. Теперь он explicit fail-closed
    пишет `client budget root cause: no root cause payload available` и
    завершаетcя кодом `12`. Добавлен hostile proof
    `./scripts/proof_client_budget_root_cause_fail_closed.sh`, а существующий
    `./scripts/proof_client_budget_root_cause_cache_fallback.sh` остаётся
    зелёным и подтверждает, что живой cache fallback не сломан.
  - соседние fallback-контуры тоже выровнены: `default_startup_next_action` и
    `rotate-chat` больше не считают отсутствие `resume_state` эквивалентом
    `clear`; resume-обязательство сохраняется только когда состояние реально
    присутствует, а missing-state больше не превращается в ложный “чистый”
    startup/rotate режим.
  - compact runtime summary тоже перестал подменять unknown-state ложным `false`:
    если `reply_execution_gate.preserves_return_obligation` не surfaced из
    action-bundle или top-level gate, compact startup runtime artifact теперь
    сохраняет `null`, а не делает вид, что обязанность возврата точно не
    сохраняется.
  - structured `execctl_resume_obligation` теперь тоже fail-closed по count:
    если `pending_return_count` в contract отсутствует, summary больше не
    подставляет ложный `0`, а сохраняет `null`, чтобы unknown-state не
    маскировался под “возвратов точно нет”.
  - top-level `chat_start_restore.thread_count` теперь тоже честный: если
    bootstrap summary не surfaced число thread-ов, restore pack больше не
    подставляет `0`, а сохраняет `null`, чтобы отсутствие данных не звучало как
    “индекс точно пуст”.
  - synthetic continuity fallback из `working_state + handoff` тоже перестал
    сочинять нули: при отсутствии continuity import он больше не пишет
    `documents_imported = 0`, `rendered_transcript_files = 0`,
    `session_memory_files = 0` и `thread_count = 0`, а сохраняет `null`, чтобы
    fallback не выдавал unknown-state за “точно пусто”.
  - `continuity_answer.chat_lookup.messages_count` теперь тоже честный: если
    chat lookup не нашёл чат, payload больше не подставляет `0`, а сохраняет
    `null`, чтобы “чат не найден” не звучало как “в найденном чате точно ноль
    сообщений”.
  - та же правка проведена и в blocked continuity-answer ветке: когда ответ
    fail-closed блокируется client-budget guard и chat lookup не выполнялся,
    `chat_lookup.messages_count` больше не surface-ится как `0`, а остаётся
    `null`, чтобы blocked-path не расходился с обычным continuity-answer JSON.
    притворяется валидным resume-contract сообщением.
  - рядом всплыл и был устранён stale-test drift: canonical fixture для
    `inspect_startup_runtime_state_reports_gate_semantics_consistent` доведена до реального
    startup/runtime payload shape (`required_task_set*`, task tree/ledger, client budget guard),
    чтобы тест проверял текущий контракт, а не устаревшую урезанную заготовку.
- bootstrap lane больше не ломает Stage 3 identity-proof на повторном schema apply:
  - `sql/000_bootstrap.sql` переведён с неидемпотентного `DROP/ADD CONSTRAINT` на guarded `pg_constraint`-aware add-path для `import_packets_derivation_kind_check`;
  - после этого `proof_execctl_resolved_task_identity.sh` снова materialize-ит зелёный verdict, а не падает раньше на schema bootstrap.

### Этап 3A. Ранний procedural seed contour

Уже materialized:
- `./scripts/proof_procedural_seed.sh`
- `./scripts/proof_procedural_shadow_review.sh`
- `./scripts/proof_restore_execution_card.sh`
- `./scripts/proof_shared_promotion_by_approval.sh`
- `./scripts/review_procedural_shadow_mode.sh`
- `./scripts/proof_observability.sh`
- evaluator/debug traces (`amai skill review --skill-card-id ...`)
- manual shadow-mode review (`./scripts/review_procedural_shadow_mode.sh amai continuity`)

Дополнительно добито:
- dedicated Stage 3A proofs больше не живут на устаревшем basis-free happy-path:
  - `proof_procedural_seed.sh` и `proof_procedural_shadow_review.sh` теперь протаскивают recorded basis (`source_event_ids / artifact_refs / evidence_span / source_kind`) через `skill_trigger_match`, `skill_trial_run` и `skill_eval`;
  - negative contour в `proof_procedural_seed.sh` теперь проверяет именно нужный fail-closed path: candidate с recorded basis materialize-ится, но `promote_verified` без evidence bundle и successful trial по-прежнему запрещён;
- ручная live-проверка Stage 3A заново подтверждена на реальном CLI/SQL path:
  - все roadmap-поля `skill_card` materialized в truth-layer и возвращаются через `amai skill review`;
  - truth tables `skill_evidence_bundles / skill_trigger_matches / skill_trial_runs / skill_evals / skill_reuse_logs` реально наполняются, а не остаются nominal schema shell;
  - `execution-card` по-прежнему скрывает `candidate/shadow/trial` из default path и surface-ит `trial` только через explicit `--allow-trial`;
  - `execution-card` теперь materialize-ит operational metadata, а не только минимальный apply shell:
    - `--context` реально фильтрует по `skill_context_constraints`;
    - payload теперь несёт `skill_trigger_conditions`, `skill_scope_type`, `skill_owner_scope`;
    - выдача ранжируется по `skill_trust_state -> skill_utility_score -> reuse/success/failure`, а не идёт в произвольном порядке из list-surface;
  - evaluator/trial/reuse paths стали stricter (fail-closed) против накрутки и ложной промоции:
    - `promote_shadow / promote_trial / promote_verified` требуют хотя бы один `skill_trigger_match` с `matched=true`;
    - `record-trial-run` больше не считает `success/failure`, если `matched=false` или (не shadow) `applied=false`;
    - `record-reuse` требует `matched=true` и `applied=true` в evidence-span для non-neutral outcome;
    - `candidate_only` запрещает менять utility, а `reject/quarantine/deprecate` запрещают увеличивать utility.
  - `promote_verified` без evidence/trial остаётся fail-closed и вручную, не только в proof.
  - dedicated `negative procedural memory` proof теперь materialize-ит и прогоняет весь verified path не только для `anti_pattern / failure_playbook / repair_sequence`, но и для `failure_pattern`, а затем проверяет их coexistence рядом с success-skill на общем execution surface:
    - `./scripts/proof_negative_procedural_memory.sh`
    - Rust non-regression: negative procedural classes реально поднимаются через `build_skill_execution_cards`, а не только существуют как schema labels.
  - `skill patching instead of clone explosion` больше не висит как design-only обещание:
    - похожий skill без explicit refinement decision теперь fail-closed отклоняется;
    - patch требует `--patch-parent-skill-card-id`, сохраняет version lineage и пишет `skill_patch_parent_id`;
    - merge пишет `skill_merge_group_id`;
    - explicit `new` допускается, но только как осознанное отклонение и материализуется в `skill_refinement_decision` внутри evidence span;
    - CLI proof: `./scripts/proof_skill_refinement_contour.sh`
  - `versioned skill history` больше не ограничивается одним полем `skill_version`:
    - `skill create-candidate` принимает `--changed-by` и `--change-reason`, и эти данные materialize-ятся в durable evidence span;
    - `skill review` теперь surface-ит ordered `history` по lineage/merge-group с actor, reason, refinement action и patch parent;
    - отдельный proof contour: `./scripts/proof_skill_version_history.sh`;
    - proof contour теперь проверяет не только `v1 -> v2`, но и merge-group lineage, а также то, что history не теряется после `add-evidence -> record-trigger-match -> promote_shadow -> promote_trial -> record-reuse`;
    - ручная CLI-сверка подтвердила и patch-history, и merge-history в живом review JSON, а не только в unit-test.
  - `restore as execution card` теперь materialized в реальном restore path, а не только в отдельном `skill execution-card` surface:
    - `working_state_restore` теперь поднимает `skill_execution_card`, `skill_execution_card_summary` и `skill_execution_card_binding`;
    - `chat_start_restore` теперь surface-ит ту же компактную карточку и добавляет строку `Карточка: ...` в prompt;
    - selection идёт fail-closed: без runtime/model/tool binding или без релевантного trial-card restore не подсовывает procedural note вместо execution card;
    - отдельный proof contour: `./scripts/proof_restore_execution_card.sh`;
    - ручная CLI-сверка подтверждает, что в prompt поднимается именно компактная карточка для текущего шага, а не длинная procedural простыня.

Security superseding note — 2026-11-08:
- the internal restore producer still materializes `skill_execution_card`, but the model-visible
  `amai_continuity_startup` projection now omits both `working_state_restore.skill_execution_card`
  and `skill_execution_card_summary` fail-closed;
- reason: the current restore selector filters by project/namespace/trust/shared approval and
  runtime/model/tool constraints, but does not prove that an agent-private skill belongs to the
  authenticated caller principal. A shared project/namespace is not an authorization boundary;
- this is not a claim that a live cross-agent disclosure occurred. It is a source-level admission
  gap; no private skill procedure is surfaced to model-visible startup until a principal-bound
  reader and cross-principal isolation proof exist;
- the public prompt aliases `chat_start_restore` and `delivery_surface_restore`, plus the persisted
  startup runtime artifact's `chat_start_restore.prompt_text`, strip the derived `Карточка:` line;
  internal `continuity startup` CLI/operator prompt rendering is unchanged;
- internal persistence, explicit skill CLI review, and other operator-only surfaces are unchanged.
  - `shared promotion by approval` теперь materialized как отдельный truth-layer gate, а не implicit side-effect от `promote_verified`:
    - `project_shared` skill после `promote_verified` остаётся `skill_shared_promotion_state = pending_approval`;
    - `build_skill_execution_cards` fail-closed скрывает `project_shared` verified skill, пока evaluator/trust contour не запишет `approve_shared_promotion`;
    - после explicit approval карточка начинает surface-иться в shared execution path и сохраняет `skill_shared_approved_by / skill_shared_approval_reason / skill_shared_approved_at`;
    - отдельный proof contour: `./scripts/proof_shared_promotion_by_approval.sh`;
    - ручная live-сверка на отдельном namespace подтвердила exact переход `pending_approval + execution_card_hits=0 -> approved + execution_card_hits=1`.

Закрывающий non-regression bundle:
- `./scripts/proof_working_state_decision_trace.sh`
- `./scripts/proof_execctl_resolved_task_identity.sh`

Важно:
- dedicated proof и review surface теперь materialized как first-class contour, а checkbox закрывается только после shadow-mode review и честной stage-сверки;
- seed contour не равен full procedural memory из Этапа 8.

### Этап 4. Workspace restore pack

Текущий честный статус:
- этап закрыт;
- startup/restore/observed continuity bundle прогнан полностью;
- raw continuity verifier для `art/continuity` зелёный;
- следующий implementation focus теперь переносится на `Этап 5`.

Что уже прошло:
- `./scripts/proof_art_continuity_startup.sh`;
- `./scripts/proof_art_continuity_restore.sh`;
- `./scripts/proof_workspace_restore_pack_acceptance.sh`;
- `./scripts/proof_workspace_restore_pack_hardening.sh`;
- `./scripts/proof_token_continuity_restore_observed.sh`;
- `cargo run --quiet -- verify continuity --project art --namespace continuity`.

Что подтвердило закрытие этапа:
- startup и restore больше не расходятся по proof-критичным полям;
- новая рабочая поверхность поднимает не только headline, а полезный рабочий пакет;
- observed continuity contour честно видит restore без token-truth drift.
- отдельный acceptance-proof принудительно проверяет:
  - `blocked/waiting` как непустой bucket;
  - `relevant_procedures` как `compact execution card`, а не raw procedural archive;
  - ручной startup/restore surface на isolated namespace, а не только live `art/continuity`.
- отдельный hardening-proof принудительно проверяет:
  - stale replay suppression для handoff/import selection;
  - reject на missing/mismatched `source_snapshot_id`;
  - reject на poisoned evidence span;
  - fail-closed поведение builder-а на malformed restore surface и raw procedural note без execution card.

### Этап 5. Semantic + temporal memory strengthening

Текущий честный статус:
- этап закрыт;
- closing proof bundle прогнан полностью и зелёный:
  - `./scripts/proof_semantic_temporal_memory.sh`
  - `./scripts/proof_semantic_temporal_manual_acceptance.sh`
  - `./scripts/proof_accuracy.sh`
  - `./scripts/proof_text_compare.sh`
  - `./scripts/proof_text_compare_real_projects.sh`
  - `cargo run --release -- verify accuracy --project project_alpha --related-project project_beta --namespace review`
- observability truth sync для surfaced accuracy/isolation contour перепроверен на том же persisted snapshot source, который читает dashboard benchmark card `Точность и изоляция`: `ami.observability_snapshots.snapshot_kind = retrieval_accuracy -> latest_retrieval_accuracy.accuracy_verification`.
- temporal factual recall и temporal truth теперь доказаны не только unit/fixture path, но и live manual acceptance contour:
  - `context pack --at-epoch-ms ...` больше не режет исторически валидные `superseded/retracted` memory objects только из-за их current-state;
  - cache isolation для temporal queries починен: `at_epoch_ms` теперь входит в local/fast context-pack cache key и старый временной срез не переиспользуется как replay для нового.
  - retrieval `decision_trace` теперь materialize-ит explicit `rerank_legality_relevance.temporal_legality`, чтобы было видно, что historical-but-valid candidates остались допустимыми именно на запрошенном timestamp, а не всплыли как обычный latest-state hit.
  - temporal legality explainability усилен до prefilter/exclusion surface: в живом retrieval trace теперь видны `prefilter_memory_cards` и `excluded_*_by_temporal_window`, так что руками можно отличить surviving historical hit от кандидата, который совпал по тексту, но был вырезан time-slice filter.
  - temporal legality explainability усилен ещё на один уровень: durable retrieval trace теперь показывает и `excluded_memory_card_candidates`, так что в ручной проверке виден не только факт exclusion, но и конкретный title/id кандидата, вырезанного как `outside_requested_time_slice`.
  - semantic `knowledge update` для `memory_card` больше не оставляет старый current fact жить рядом с новым только потому, что поменялся `fact_object`: same `fact_subject + fact_predicate` теперь честно ведут к supersession old fact, relation edge `supersedes` и recorded truth-state transition.
  - manual retrieval boundary на generic factual NL query устранён: memory-card retrieval теперь матчится не только по `title/summary/body`, но и по `fact_subject / fact_predicate / fact_object`, а query-side normalizer вычищает шумовые question/stop words; из-за этого `context pack --at-epoch-ms ...` больше не требует искусственный lexical anchor вроде `server region`, чтобы поднять semantic fact по вопросу вида `What is the current region of infra.server.region?`.
  - negative guard для этого factual NL path тоже materialized: future-only wording вроде `When did ... move to us-east?` больше не протекает назад в pre-update time-slice, а stage proof bundle теперь явно держит и generic-NL factual retrieval, и stale-cache bypass для `verify_context_pack`.
  - `update_memory_card_truth_state(..., truth_state = retracted|superseded, ...)` теперь автоматически закрывает `valid_to_epoch_ms`, если temporal window ещё не был закрыт; за счёт этого retract path больше не оставляет ложный “бесконечно валидный” historical window и не всплывает ни в latest retrieval, ни в future slice после момента retract.
  - latest factual retrieval теперь rank-ит truth-quality выше голой свежести: `current + verified + active` card получает приоритет перед `conflicted/disputed` кандидатом, даже если conflicted claim новее или текстово “богаче”; это закрыто exact regression на mixed-state search result.
  - exact-time semantic slice теперь закрыт не только explainability trace-ом, но и live Rust proof на path `knowledge update -> supersession -> transition -> historical retrieval`.
  - verify contour больше не переиспользует stale fast-cache для `verify_context_pack`, если related-project visibility изменилась после relation/access-policy update: Stage-5 compare/proof path теперь читает честный live scope, а не старый local-only replay.
  - real-project text-compare proof теперь materialize-ит explicit `cross_project_linked` read-policy для source project, так что related-project retrieval проверяется на реальном access-policy contour, а не на случайном baseline state.

Использовать:
- `./scripts/proof_semantic_temporal_memory.sh`
- `./scripts/proof_semantic_temporal_manual_acceptance.sh`
- `./scripts/proof_accuracy.sh`
- `./scripts/proof_text_compare.sh`
- `./scripts/proof_text_compare_real_projects.sh`
- `cargo run --release -- verify accuracy ...`

### Этап 6. Multi-agent shared/private memory

Сейчас дополнительно зацементировано:
- обычный `memory_item` write-path больше не принимает cross-project basis без controlled `import_packet`;
- `memory_item` truth write теперь fail-closed, если `import_packet` указывает не в тот target contour;
- borrowed cross-project `memory_item` теперь materialize-ится с `visibility_scope = imported`, а не тихо наследует `target project` scope; из-за этого controlled transfer больше не ломается на DB trigger и не маскирует borrowed state под local truth;
- обычные `memory_item / memory_card / task_node / skill_card` write-path не могут materialize-иться внутрь `quarantine` contour; для этого нужен dedicated quarantine lane;
- для Stage 6 появился отдельный hardening proof на quarantine/shared-transfer bypass path.
- `shared_asset` contour теперь explicit-proof-ом держит `org_global`: asset обязан идти через transfer policy, same-workspace binding проходит с stage2 provenance, а cross-workspace duplicate `asset_code` больше не может тихо увести bind в чужой workspace, потому что lookup теперь workspace-scoped по target project contour.
- tester-style live acceptance теперь materialized отдельным harness: он вручную проверяет `agent_private` vs `project_shared`, controlled `cross_project_linked` transfer, `visible_projects` isolation, `org_global` same-workspace binding и duplicate-code split across workspaces.

Использовать:
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_mcp_task_matrix.sh`
- `./scripts/proof_hostile.sh`
- `./scripts/proof_load.sh`
- `./scripts/proof_shared_private_memory_hardening.sh`
- `./scripts/proof_shared_private_memory_manual_acceptance.sh`

### Этап 7. Compare + benchmark plane

Использовать:
- `./scripts/proof_token_benchmark.sh`
- `./scripts/proof_token_benchmark_suite.sh`
- `./scripts/proof_token_live_turn_savings_matrix.sh`
- `./scripts/proof_token_art_live_turn_savings.sh`
- `./scripts/proof_benchmark_matrix.sh`
- `./scripts/proof_procedural_benchmark.sh`

### Этап 8. Procedural memory

Сейчас честный статус такой:
- dedicated procedural benchmark/proof уже materialized в compare-plane:
  - `./scripts/proof_procedural_benchmark.sh`;
- compare-plane для procedural benchmark теперь materialize-ит обе benchmark-линии:
  - `with_amai`;
  - `without_amai_but_measuring` через explicit procedural bypass-run;
  - snapshot и dashboard больше не держат procedural compare в ложном `pending`, а показывают dual-line state и honest run-state;
- richer scored reporting и persisted benchmark history для procedural metrics теперь materialized:
  - `observe snapshot` поднимает `procedural_benchmark_history`;
  - dashboard-card несёт persisted history counts и separate time-series для `with Amai` и `without Amai`.

Значит:
- Stage 8 internal checkbox можно считать закрытым только как historical/internal stage verdict;
- fresh claim `full procedural memory сейчас green` нельзя повторять без rerun отдельного procedural benchmark/proof и companion evaluator/trust traces.

Fresh proof-refresh bundle:
- `./scripts/proof_procedural_seed.sh`
- `./scripts/proof_procedural_benchmark.sh`
- evaluator/trust verification через `skill review`, shared approval gate и execution-card surface;
- shadow -> trial -> verified trace review;
- dashboard/raw parity для procedural benchmark history.

Если хотя бы один пункт этого bundle падает:
- Stage 8 checkbox снимается;
- claim `full procedural memory already closed` заменяется на `partial / proof-refresh-required`;
- профильный gap описывается здесь и в `IMPLEMENTATION_GATES.md`.

### Этап 9. Forgetting, consolidation, pruning

Использовать:
- `./scripts/proof_forgetting_consolidation.sh`
- `./scripts/proof_observability.sh`

Status-truth rule:
- Stage 9 internal checkbox остаётся valid только при свежем подтверждении forgetting proof и observability companion;
- если proof не прогнан в текущей рабочей линии, свежий claim должен звучать как `proof-refresh-required`, а не как новый green verdict.

Ручная сверка реальности:
- `memory explain-forgetting` обязан возвращать action/reason/retention_class/decay_policy;
- named jobs обязаны быть surfaced через `memory run-job --job-kind de_duplication_job|summarization_job|compaction_job|pruning_job|cold_archive_job|revalidation_job`;
- `summarization_job` исполняет `episode-summarization-v1`: формирует provenance-связанные сводки зрелых эпизодов; подпись источников включает содержимое, версии, evidence/provenance и поля ранжирования, поэтому edit существующей записи инвалидирует сводку. Пока memory-card retrieval не применяет sensitivity-фильтр, конфигурация и валидатор разрешают только `public`; internal/confidential и свежие эпизоды исключены. Isolated proof проверяет идемпотентность, refresh/supersede, смену алгоритма, retraction неактуальной сводки и сохранность source items;
- governance/dashboard surface обязан показывать forgetting breakdown по pruning/archive/revalidation/dedup, а не только общий audit-count;
- stale `truth_state=current` item обязан уходить в `pending_review`, а не оставаться `active/current`;
- `raw_capture / operator_write / verified_write_back / durable / legal_hold / retain_forever` не имеют права auto-prune/archive.

### Этап 10. Governance, safety, evaluator loop

Использовать:
- `./scripts/proof_hostile.sh`
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_mcp_task_matrix.sh`
- `./scripts/proof_observability.sh`

Status-truth rule:
- Stage 10 internal checkbox не заменяет свежую safety/governance/evaluator проверку;
- hostile, memory matrix, MCP matrix и observability proof должны быть прогнаны вместе перед любым claim `governance/safety/evaluator loop сейчас green`;
- privacy/safety specific traces, quarantine and override paths считаются обязательными ручными audit lanes, если изменение касается shared/import/procedural/governance contour.

## Как понять, где этап начинается и где заканчивается

Простое правило:
- строка в чеклисте ведёт в точный раздел roadmap, где этот этап описан подробно;
- этап начинается не в момент, когда о нём просто поговорили, а когда он объявлен текущим focus в этом статус-документе и по нему реально пошли изменения;
- этап заканчивается не в момент, когда код написан, а только когда его stage gate реально закрыт.

Правило обновления:
- этап закрыт только тогда, когда у него есть stage gate;
- stage gate считается закрытым только после полного цикла:
  - tests;
  - manual check;
  - debug/fix;
  - retest;
- и после benchmark/proof-проверки, что не просели:
  - скорость;
  - точность;
  - качество;
  - правдивость;
- если что-то просело:
  - checkbox не ставится;
  - сначала нужен root-cause;
  - потом восстановление baseline;
  - потом повторная проверка;
- кроме этого должны быть выполнены общие правила из roadmap:
  - [stage gate](AMAI_GLOBAL_MEMORY_ROADMAP.md#1-у-каждого-этапа-должен-быть-stage-gate);
  - [migration и kill-switch plan](AMAI_GLOBAL_MEMORY_ROADMAP.md#2-у-каждого-этапа-должен-быть-migration-и-kill-switch-план);
- если этот файл обновлялся как часть значимого этапа, status snapshot нельзя считать честно обновлённым без passing:
  - `./scripts/implementation_status_sync_guard.sh --json`;
- если этап значимый, checkbox нельзя ставить без passing:
  - `./scripts/maintainability_stage_close_guard.sh --json`;
- после этого здесь меняется checkbox;
- если этап только начат, но не закрыт, checkbox не ставится.

### Что ещё не materialized в коде

Пока ещё не materialized полностью:
- полностью бесшовный host-side переход длинной рабочей линии в новую рабочую поверхность во всех клиентах и средах.
- при этом prompt-side часть этого gap уже усилена:
  - `chat_start_restore` теперь поднимает не только headline/step;
  - новая рабочая поверхность уже видит `pending_return`, `ExecCtl return contract` и `required_task_set` явно и компактно.
  - canonical compact-chat path теперь уже сам запрашивает clean chat surface, если host launch bridge доступен.
  - startup/onboarding front-door снова materialized fail-closed:
    - `.amai/onboarding/project-chat-startup-contract.json` снова materialized на canonical пути;
    - compact-chat contract уже имеет отдельные host-launch states, а runtime/API теперь различают `available_not_requested`, `bridge_unavailable`, `disabled_by_policy`, `requested` и `launch_failed`; `requested` / `launch_failed` доказаны только как opt-in shell command-contract и не считаются seamless client UX.
    - clean-chat launch support больше не generic: VS Code имеет отдельный `vscode_code_chat_cli` command-contract, non-VSCode clients surface-ят `manual_only` / `client_has_no_automatic_clean_chat_bridge`.
    - локальный one-script install/onboarding теперь ещё и materialize-ит managed `systemd --user` unit `amai-stack.service`; он закрывает восстановление stack при старте user manager, но не является доказанным headless reboot guarantee без login/linger/system-service lane.
  - operator/API surface тоже подтянут:
    - compact-chat notice больше не притворяется generic success, если automatic launch отключён политикой;
    - unavailable/not-requested/policy-disabled states теперь emitted через fail-closed runtime/API branches; failed/requested states теперь покрыты opt-in command-contract tests и всё равно не должны документироваться как seamless UX.
  - non-VSCode fallback стал конкретнее:
    - compact-chat теперь знает текущий client surface;
    - manual fallback note может показать не только `prompt_text`, но и конкретный startup/manual path клиента (`AGENTS.md`, `.cursor/rules/...`, `tmp/onboarding/...` и т.д.).
    - для fresh-chat front-door materialized и client-specific reconnect assist:
      - `./scripts/reconnect_local.sh --client ...`
      - `./scripts/amai_exec.sh bootstrap reconnect --client ... --yes`
    - dashboard KPI selector теперь тоже surface-ит этот assist прямо в compact-chat tooltip:
      - какой именно client/fresh-chat surface выбран;
      - где лежит startup surface;
      - какими reconnect/open-new-chat командами поднимать clean chat fallback вручную.

Host-side clean-chat / client startup consensus records:
- Auto-open clean-surface launch has been removed from the codebase: VS Code public bridge extension install/package/publish scripts, the OpenVSX bridge sync workflow and the related proof contour are deleted. New or resumed chat surfaces rely on managed startup instructions that call `amai_continuity_startup` before any substantive reply.
- 2026-07-12 correction: `proof_continuity_frontdoor_concurrent_handoff_race_condition.sh` was restored as an independent handoff atomicity proof. The other removed `proof_continuity_frontdoor_*` scripts remain deleted because they called the removed compact-chat contour; current handoff transport guarantees are covered by `proof_continuity_handoff_transport_*`.
- Fresh proof current work: `./scripts/proof_onboarding.sh`, `./scripts/proof_mcp_orphan_cleanup.sh`, `./scripts/proof_client_reconnect.sh` verify orphan MCP cleanup, reconnect assist, managed startup instruction materialization for VS Code/Hermes, and repo file restore after proof mutation.
- `AMAI-AUDIT-CLIENT-001`
  - `claim_owner`: auto-open clean-surface and VS Code/OpenVSX bridge contours are removed;
  - `implementation_verifier`: managed startup artifacts in `src/onboarding.rs`, startup contract in `src/mcp.rs`, restore path in `src/continuity.rs`;
  - `proof_owner`: `proof_onboarding.sh`, `proof_client_reconnect.sh` and `proof_client_auto_startup_{vscode,hermes}.sh` prove installation and direct Rust startup only;
  - `consensus_verdict`: `bridge_removed__managed_startup_contract_verified__live_client_auto_start_unproven`;
  - `required_doc_action`: do not restore bridge/host-launch claims and do not call VS Code or Hermes Tier-1 without live client/session evidence;
  - `required_implementation_action`: add live client/session proof before any future automatic or seamless UX claim.
- `AMAI-AUDIT-CLIENT-002`
  - `claim_owner`: Hermes startup/onboarding claim is stronger than generic MCP config writing because it also creates sticky project profile;
  - `implementation_verifier`: `config/client_targets.toml`, `src/onboarding.rs::ensure_hermes_project_profile`, `src/onboarding.rs::remove_hermes_project_profile`;
  - `proof_owner`: `proof_client_reconnect.sh` and `proof_remote_onboarding.sh` validate compact `.hermes.md`, config install/remove and reconnect helpers; Rust tests validate sticky active-profile install/remove;
  - `consensus_verdict`: `verified_working_for_profile_install_contract`;
  - `required_doc_action`: keep Hermes profile/install claim but do not equate it with full live Hermes chat behavior;
  - `required_implementation_action`: add live Hermes CLI/session proof only before claiming a fully agentic Hermes runtime behavior.
- `AMAI-AUDIT-CLIENT-003`
  - `claim_owner`: client reconnect assist is materialized, but it is not the same as seamless clean-chat migration across all hosts;
  - `implementation_verifier`: `scripts/reconnect_local.sh`, `scripts/cleanup_mcp_orphans.sh`, `scripts/proof_client_reconnect.sh`, startup contract reconnect helper fields;
  - `proof_owner`: reconnect proof kills orphan MCP process whose argv0 contains `amai mcp serve`, including spaced `/proc/<pid>/stat` command names, and verifies install/remove lifecycle for VSCode, Cursor, Codex, Claude Code, Hermes and OpenClaw;
  - `consensus_verdict`: `verified_working_for_reconnect_assist`;
  - `required_doc_action`: keep reconnect helper claim separated from host-side clean-chat auto-launch claim;
  - `required_implementation_action`: add per-client clean-chat launch proofs before calling the transition seamless.
- `AMAI-AUDIT-CLIENT-004`
  - `claim_owner`: remote onboarding proof must validate remote SSH config and repo-sync integration without depending on live DNS or a real `example-host`;
  - `implementation_verifier`: `scripts/onboard_remote_client.sh`, `scripts/sync_remote_repo.sh`, `scripts/proof_remote_onboarding.sh`, `scripts/proof_remote_repo_sync_payload.sh`;
  - `proof_owner`: `proof_remote_onboarding.sh` now uses a local fake-ssh harness for cleanup, tar extraction and post-sync file checks; `proof_remote_repo_sync_payload.sh` validates the synced payload excludes runtime-heavy paths;
  - `consensus_verdict`: `verified_working_for_offline_remote_onboarding_proof`;
  - `required_doc_action`: keep remote onboarding proof claims tied to deterministic fake-ssh/payload evidence, not to availability of a live remote host;
  - `required_implementation_action`: keep any future live-SSH/e2e proof as a separate optional environment-bound lane, not as the default offline proof.

Local stack autostart consensus records:
- Fresh proof 2026-04-25: `./scripts/proof_stack_autostart.sh`, `./scripts/proof_bootstrap_volume_dirs.sh` and `./scripts/proof_onboarding.sh` passed. The onboarding proof also produced `tmp/onboarding/proof-vscode.out` with `Amai stack autostart ready: amai-stack.service` and the rendered user-unit path. This refresh verifies the user-manager autostart contract only; it does not add a reboot/linger/headless proof.
- `AMAI-AUDIT-AUTOSTART-001`
  - `claim_owner`: docs previously said local one-script install/onboarding makes stack return after ordinary reboot without manual `./scripts/bootstrap_stack.sh`;
  - `implementation_verifier`: `src/onboarding.rs` calls `scripts/install_stack_autostart.sh`; the script renders `amai-stack.service` with `WantedBy=default.target`, `ExecStart=scripts/run_stack_service.sh`, `Type=oneshot`, `RemainAfterExit=yes` and `systemctl --user enable --now`;
  - `proof_owner`: `./scripts/proof_stack_autostart.sh` verifies deterministic unit rendering; `./scripts/proof_bootstrap_volume_dirs.sh` verifies the bootstrap launcher prepares required volume/config artifacts before compose startup; `./scripts/proof_onboarding.sh` checks the human install output when real user-systemd is available; all three were rerun green on 2026-04-25;
  - `consensus_verdict`: `partial`;
  - `required_doc_action`: downgrade reboot wording to `systemd --user unit is materialized and enabled for the user manager`, and state that unattended boot without login requires a separate linger/system-service proof lane;
  - `required_implementation_action`: add explicit `loginctl enable-linger` detection/opt-in or a system-level service mode, plus a proof that validates post-reboot/headless semantics before restoring a broad reboot guarantee.

### Что сейчас в работе

Сейчас активный implementation focus:
- удержание Stage 0-10 bundle в зелёном non-regression состоянии после закрытия MCP matrix / observability red-state;
- scientific reinforcement overlay поверх Stage 7/9/10:
  - [AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md](AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md);
  - это уже не просто synthesis-note, а authoritative execution-spec для advisory/proof-grade probabilistic/statistical contours;
  - `Candidate Queue 4A` в этом документе now holds the KAN/context-pack utility
    explain contract; until `shadow_approved`, any new session must treat it as
    spec-only and not as a materialized feature;
  - document authorizes production materialization только для:
    - statistical benchmark honesty;
    - lifecycle transition discipline;
    - `Markov / hazard lifecycle v1` advisory contour;
    - regression explain surface;
    - Poisson/arrival capacity forecast;
  - document explicitly не authorizes:
    - truth-authoritative Bayesian promotion;
    - destructive probabilistic auto-decision;
    - replacement of `verified truth` with projection.
- Phase A плана «Amai как нескончаемый чат»:
  - статус: ✅ Phase A пройдена;
  - цель: упростить и упрочить универсальный MCP startup contract, разрешить `amai_continuity_startup` без явного project/repo_root, дать Generic-клиентам готовую system-prompt-затравку и ввести Tier-1/Tier-2 модель клиентов;
  - выполнено:
    - `server_instructions()` и `amai-continuity-startup` prompt/tool теперь поддерживают вызов без project/repo_root: Amai автоопределяет проект по cwd и остаётся fail-closed при неоднозначном binding;
    - для `--client generic` onboarding теперь materialize-ит `tmp/onboarding/generic-amai-system-prompt.txt` — одна строка для вставки в system prompt;
    - в `config/client_targets.toml` добавлено поле `tier`, а `describe_client_surface()` публикует `tier` и `auto_start_ready`;
    - `docs/MCP_INTEGRATION.md` обновлена разделом «Модель Tier-1 / Tier-2»;
    - `proof_onboarding.sh` и `proof_client_reconnect.sh` проверяют generic onboarding/disconnect symmetry;
  - проверено:
    - `cargo test --quiet onboarding` — 35 passed;
    - `cargo test --quiet mcp` — 111 passed;
    - `./scripts/proof_onboarding.sh` — ok;
    - `./scripts/proof_client_reconnect.sh` — ok;
    - `./scripts/proof_remove_amai_full.sh` — PASS;
    - `./scripts/proof_mcp_orphan_cleanup.sh` — PASS;
    - `./scripts/maintainability_gate.sh --json`, `./scripts/implementation_status_sync_guard.sh --json`, `./scripts/agent_preflight.sh --json` — ok.
- Phase B плана «Amai как нескончаемый чат»:
  - статус: ✅ installation/direct-startup contract materialized; live Tier-1 certification remains open;
  - цель: проверить managed startup artifact, client MCP config и прямой Rust continuity startup без приписывания автоматического поведения реальному клиенту;
  - выполнено:
    - добавлены `scripts/proof_client_auto_startup_vscode.sh` и `scripts/proof_client_auto_startup_hermes.sh`;
    - скрипты проверяют managed startup artifact и клиентскую MCP-конфигурацию, затем вызывают штатный Rust CLI `continuity startup` и требуют `gate_semantics_consistent = true` в runtime state; MCP initialize/prompts/tool-call контракт отдельно покрыт Rust-тестами `src/mcp.rs`;
    - `vscode` и `hermes` остаются `tier = 2` до отдельного live client/session proof;
    - таблица в `docs/MCP_INTEGRATION.md` явно отделяет установочный контракт от Tier-1 certification;
  - проверено:
    - `./scripts/proof_client_auto_startup_vscode.sh` — ok;
    - `./scripts/proof_client_auto_startup_hermes.sh` — ok.
- Phase C плана «Amai как нескончаемый чат»:
  - статус: ✅ Phase C materialized;
  - цель: сделать pre-reply stale/fresh reconcile client-agnostic и добавить hostile fallback для Tier-2 клиентов;
  - выполнено:
    - generic system-prompt seed (`render_generic_system_prompt_body`) расширен правилом stale/fresh reconcile: после успешного MCP startup проверять runtime artifact и при дрейфе делать локальный reconcile;
    - все managed startup instructions (vscode, cursor, codex, claude-code, hermes, openclaw, claude-desktop, generic) содержат правило stale-success reconcile — покрыто unit-тестом `all_client_startup_instruction_bodies_contain_stale_success_rule`;
    - `docs/MCP_INTEGRATION.md` дополнена разделом «Phase C: client-agnostic stale/fresh reconcile»;
    - добавлен `scripts/proof_client_auto_startup_generic.sh` — доказывает, что Tier-2 generic client с system-prompt seed может произвести runtime state через `amai_continuity_startup`;
  - проверено:
    - `cargo test --quiet onboarding` — проходит, включая новые тесты stale-success coverage и generic system prompt;
    - `cargo test --quiet mcp` — проходит;
    - `./scripts/proof_client_auto_startup_generic.sh` — ok;
    - `./scripts/proof_mcp_continuity_startup_stale_success_reconcile.sh` — ok;
    - `./scripts/maintainability_gate.sh --json`, `./scripts/implementation_status_sync_guard.sh --json`, `./scripts/agent_preflight.sh --json` — ok.

- Phase D плана «Amai как нескончаемый чат»:
  - статус: ✅ Phase D materialized;
  - цель: обогатить рабочий restore pack доступным контекстом точно совпавшего потока и эвристикой активных файлов;
  - выполнено:
    - в `WORKSPACE_RESTORE_PACK_VERSION` выполнен bump на `workspace-restore-pack-v2`;
    - `build_workspace_restore_pack()` включает `recent_thread_highlights` только при точном совпадении `thread_id` (до `MAX_THREAD_HIGHLIGHT_MESSAGES = 3`) и `active_editor_state` из working-state file hints;
    - summary пака теперь отражает bucket `editor(...)` наряду с commitments/waiting/paused-buckets;
    - `compact_workspace_restore_pack_for_startup()` публикует счётчики/флаги обоих новых полей для runtime startup state;
    - unit-тесты `workspace_restore_pack` и `continuity` обновлены до v2 и проверяют оба новых bucket;
  - проверено:
    - `cargo test --quiet workspace_restore_pack` — проходит;
    - `cargo test --quiet continuity` — проходит;
    - `./scripts/proof_workspace_restore_pack_enrichment.sh` — ok;
    - `./scripts/maintainability_gate.sh --json`, `./scripts/implementation_status_sync_guard.sh --json`, `./scripts/agent_preflight.sh --json` — ok.

- Phase E плана «Amai как нескончаемый чат» (OpenCode target):
  - статус: ✅ installation/direct-startup contract materialized; live Tier-1 certification remains open;
  - цель: добавить OpenCode как полноценный client target — MCP config, managed startup block и session hook; затем Kimi Code;
  - выполнено:
    - в `config/client_targets.toml` добавлен `[clients.opencode]` (workspace-local `opencode.json`, startup block в `AGENTS.md`, tier = 2 до live client/session proof);
    - `src/mcp.rs` поддерживает `ConfigShape::OpenCodeJson`: render/merge/exists/remove для top-level `mcp` блока OpenCode (`type = "local"`, `command` array, `enabled = true`, `environment.AMAI_PROJECT_ROOT`);
    - `src/onboarding.rs` materialize-ит `.opencode/plugins/amai-continuity.js` — project plugin, который на событии `session.created` запускает canonical `./scripts/continuity_startup.sh` с точным `AMAI_PLATFORM_THREAD_ID = sessionID` OpenCode-сессии;
    - добавлен `scripts/proof_client_auto_startup_opencode.sh`: чистый temp-проект, onboarding, проверка `opencode.json`, managed block в `AGENTS.md`, plugin session hook и `gate_semantics_consistent = true` в runtime state;
  - проверено:
    - `cargo test --bin amai onboarding` — 38 passed;
    - `cargo test --bin amai mcp` — 112 passed;
    - `cargo test --bin amai opencode` — 2 passed;
    - `./scripts/proof_client_auto_startup_opencode.sh` — ok;
    - `./scripts/proof_onboarding.sh` — ok;
    - `./scripts/proof_client_reconnect.sh` — ok;
  - честная граница claim: OpenCode остаётся Tier-2 — plugin session hook проверен как materialized artifact, но live OpenCode session, который сам вызывает startup, ещё не поднят; Kimi Code target ещё не добавлен.
- Phase F плана «Amai как нескончаемый чат» (Kimi Code target):
  - статус: ✅ installation/direct-startup contract materialized; live Tier-1 certification remains open;
  - цель: добавить Kimi Code как полноценный client target — MCP config, managed startup block и SessionStart hook;
  - выполнено:
    - в `config/client_targets.toml` добавлен `[clients.kimi-code]` (workspace-local `.kimi-code/mcp.json`, startup block в `AGENTS.md`, tier = 2 до live client/session proof);
    - `src/mcp.rs`: kimi-code подключён к существующему `ConfigShape::McpServersJson` (top-level `mcpServers`, stdio `command`/`args`) — shape совпадает с официальной схемой Kimi Code; добавлен в smoke-proof список клиентов;
    - `src/onboarding.rs` materialize-ит SessionStart hook: исполняемый `scripts/kimi_code_session_start_hook.sh` (читает hook event JSON из stdin, извлекает `session_id`, запускает canonical `scripts/continuity_startup.sh` с точным `AMAI_PLATFORM_THREAD_ID`; observation-only — всегда exit 0, hook не может заблокировать сессию пользователя) + managed блок `[[hooks]] event = "SessionStart"` в `~/.kimi-code/config.toml` (маркеры `AMAI MANAGED KIMI SESSION HOOK v1`, идемпотентное слияние с существующим конфигом, override через `KIMI_CODE_HOME`);
    - добавлен `scripts/proof_client_auto_startup_kimi_code.sh`: чистый temp-проект, `KIMI_CODE_HOME` в temp-каталог, onboarding, проверка `.kimi-code/mcp.json`, managed block, hook-конфига, реальное исполнение hook-скрипта с Kimi session payload и runtime artifact gates;
  - проверено:
    - `cargo test --bin amai onboarding` — 40 passed (включая `renders_kimi_code_session_hook_script_with_exact_thread_binding` и `kimi_code_session_hook_merges_into_existing_config_toml`);
    - `cargo test --bin amai mcp` — 112 passed;
    - `cargo test --bin amai kimi` — 2 passed;
    - `./scripts/proof_client_auto_startup_kimi_code.sh` — ok;
  - честная граница claim: Kimi Code остаётся Tier-2 — SessionStart hook проверен как materialized artifact и реально исполняет startup в proof, но live Kimi Code session, которая сама вызывает hook, ещё не поднята.

### Ближайший следующий этап

Stage status после fresh proof-refresh 2026-04-24:
- Этап 0-10: ✅ закрыты;
- `Этап 10. Governance, safety, evaluator loop` снова fresh-green после fix MCP matrix / observability red-state и clean rerun полного Stage 10 bundle.

Этап 10A: `Skill-system production-grade hardening` (incremental upgrade contour):
- статус: ✅ proof-closed;
- цель: закрыть авторизационные дыры в UUID-мутациях skill-карт, заменить stub-evaluator на детерминированный rule-based evaluator и добавить семантический lane ранжирования skill-карт в `build_skill_execution_cards`;
- выполнено:
  - `assert_skill_card_scope` helper + fail-closed scope-проверка внутри БД для `create_skill_evidence_bundle`, `record_skill_trigger_match`, `record_skill_trial_run`, `record_skill_eval`, `record_skill_reuse_log`;
  - у 5 UUID-мутаций и CLI-команд появились `--project`/`--namespace`;
  - CLI fail-closed: `require_skill_scope` отказывает, если scope не передан;
  - rule-based `evaluate_skill_card` + CLI `skill evaluate [--apply]`;
  - семантический rank в `build_skill_execution_cards` поверх нового модуля `embed.rs` (`multilingual_e5_small`, 384 dim, cosine), soft fallback при недоступности эмбеддера;
- проверено:
  - `cargo test skill` — все skill-тесты зелёные;
  - `cargo test build_skill_execution_cards_ranks_by_semantic_query` — новый тест семантического ранжирования проходит на обоих бинарниках;
  - `./scripts/proof_skill_production_grade.sh` — end-to-end proof проходит на живом стеке: cross-namespace mutation rejection и `execution-card --query`;
  - `./scripts/maintainability_gate.sh --json` и `./scripts/implementation_status_sync_guard.sh --json` — зелёные;
- full `cargo test` по-прежнему содержит 67 не-SMME-related failure в старых модулях (continuity, dashboard, external_benchmark, indexer, observe, onboarding, working_state, restore_packs); это pre-existing flaky/race drift, не введённая этим этапом регрессия.

Коротко:
- scope/identity уже закрыт;
- typed envelope/provenance уже закрыт;
- graph/task layer уже закрыт;
- ранний procedural seed contour уже закрыт;
- workspace restore pack уже закрыт;
- semantic + temporal strengthening уже закрыт;
- multi-agent shared/private memory уже закрыт;
- compare + benchmark plane уже закрыт;
- full procedural memory уже закрыт;
- forgetting/consolidation/pruning уже закрыт;
- governance/safety/evaluator loop закрыт fresh-green: implementation surfaces есть, свежий proof bundle зелёный;

Параллельно с удержанием Stage 10 в clean-green следующий честный надстроечный contour такой:
- scientific reinforcement memory layer как queue-driven execution overlay;
- это не новый отдельный stage и не override текущего roadmap;
- это execution program поверх уже закрытых Stage 7 / 9 / 10 с canonical order:
  - Queue 0: preflight and baseline freeze;
  - Queue 1: statistical benchmark honesty;
  - Queue 2: lifecycle transition discipline;
  - Queue 3: `Markov / hazard lifecycle v1`;
  - Queue 4: regression explain surface;
  - Queue 5: Poisson / arrival capacity forecast.

Текущий честный статус направлений из scientific execution-spec:
- `Queue 0 baseline freeze launcher`
  - `materialized`
  - canonical `v1` launcher теперь есть: `./scripts/scientific_queue0_baseline_freeze.sh`
  - он уже пишет machine-readable manifest baseline artifact set, exact command ledger, checksums, initial/final worktree fingerprints и strict `--require-clean-worktree` preflight-fail path.
  - dedicated launcher-contract proof теперь тоже materialized: `./scripts/proof_scientific_queue0_baseline_freeze.sh`
    - он держит `--print-plan` contract, dirty-worktree fail-closed path, symlink на `latest` run и machine-readable manifest shape для `preflight_failed_dirty_worktree`.
  - fresh proof-refresh 2026-06-02:
    - `./scripts/proof_scientific_queue0_baseline_freeze.sh` — green;
    - `./scripts/scientific_queue0_baseline_freeze.sh` — green, wrote `state/scientific/queue0_baseline_freeze/run_20260602T084149Z/queue0_baseline_manifest.json`;
    - manifest status: `baseline_captured_green`, command_count `7`, passed `7`, current_failure `0`, pre_existing_known_failure `0`, initial/final worktree fingerprints match.
- `confidence/calibration`
  - `materialized`
  - measured approval overlay уже materialized как отдельный layer поверх compare/promotion plane; final promotion проверяет benchmark gates, human sign-off не требуется.
- `benchmark significance + drift`
  - `in_progress`
  - materialized Queue 1 slices сейчас такие:
    - `memory_task_matrix` и `mcp_task_matrix` теперь публикуют unified fail-closed `statistics` block (`benchmark-statistics-v1`);
    - block теперь несёт `sample_size`, explicit `baseline_run_id / candidate_run_id`, measured Wilson 95% CI для success-rate, measured bootstrap percentile 95% intervals для pairwise deltas и measured JSD/KS drift methods по second-run baseline pair, включая отдельный `score_distribution_drift`;
    - applicability теперь surface-ится truthfully:
      - `memory_task_matrix` materialize-ит measured `score_delta`, `median_latency_delta`, `p95_latency_delta`, `verdict_distribution_drift`, `latency_distribution_drift`, `score_distribution_drift`, а `mean_delta` честно маркирует `not_applicable`;
      - `mcp_task_matrix` materialize-ит measured `mean_delta`, `median_latency_delta`, `p95_latency_delta`, `verdict_distribution_drift`, `latency_distribution_drift`, а `score_delta` и `score_distribution_drift` честно маркирует `not_applicable`;
    - promotion внутри этого block больше не fail-closed из-за missing pairwise contour, но остаётся compatibility/completeness signal, а не final approval law:
      - отдельный `promotion_law` block (`benchmark-promotion-law-v1`) теперь materialized рядом со `statistics` и fail-closed различает:
        - `blocked_statistics_incomplete`
        - `blocked_benchmark_gates`
        - `candidate_ready_for_measured_approval`
      - compare-plane больше не смешивает completeness `statistics` с final promotion decision.
    - measured approval policy тоже уже materialized отдельным block:
      - `memory_task_matrix` и `mcp_task_matrix` теперь публикуют `measured_approval`;
      - когда `statistics` и `promotion_law` готовы и benchmark gates пройдены, verdict честно становится `approved`;
      - automatic promotion разрешён после pass benchmark gates; human sign-off не является отдельным gate.
    - новый compare/drift contour уже surfaced наружу:
      - `observe snapshot` теперь публикует `latest_memory_task_matrix` и `latest_mcp_task_matrix`;
      - MCP tool summary для `amai_observe_snapshot` теперь тоже не скрывает scientific lifecycle внутри raw snapshot only:
        - `observe_snapshot_summary.latest_memory_task_matrix_summary` и `latest_mcp_task_matrix_summary` materialize-ят compact lifecycle string вида `compare=<drift_status> promotion=<promotion_law_state> approval=<measured_approval_state>`;
        - `verify mcp` теперь держит этот raw-result contract явно, а не только green SLA/unknown=0;
      - dashboard benchmark plane теперь честно materialize-ит отдельные карточки `Memory task matrix compare` и `MCP task matrix compare`, где видны `baseline/candidate` pair state, measured/not_applicable/not_measured methods, `Score drift`, `drift_summary` и separate `promotion_law` state/reason вместо старого implicit promotion summary.
      - MCP tool summary для `amai_memory_matrix` теперь тоже больше не остаётся на old point-estimate headline only:
        - high-signal summary string materialize-ит `compare=<drift_status>`, `promotion=<promotion_law_state>` и `approval=<measured_approval_state>`;
        - structured `memory_matrix_summary` тоже surface-ит эти три поля, так что operator не обязан раскрывать весь raw payload, чтобы увидеть scientific lifecycle state.
  - companion proof status после fresh proof-refresh 2026-04-24:
    - `./scripts/proof_memory_task_matrix.sh` — green;
    - `./scripts/proof_benchmark_contamination_preflight.sh` — green;
    - `./scripts/proof_mcp_task_matrix.sh` — green after strict-heavy contamination preflight and explicit failed-run artifact handling;
    - `./scripts/proof_observability.sh` — green; dashboard `MCP task matrix compare` no longer degrades to `ещё нет данных` after the MCP matrix proof path.
  - fresh proof-refresh 2026-06-02:
    - Queue 0 baseline freeze reran the Queue 1 companion bundle through `./scripts/scientific_queue0_baseline_freeze.sh`;
    - `./scripts/proof_benchmark_contamination_preflight.sh` reran green;
    - `amai_observe_snapshot` surfaced `latest_memory_task_matrix_summary = compare=measured promotion=candidate_ready_for_measured_approval approval=pending_human_review`;
    - MCP task matrix root cause was localized in `observe snapshot` selection semantics: the public `latest_mcp_task_matrix` row used raw latest `snapshot_kind=mcp_task_matrix`, so the later `mcp_universe_local` blocked first-run row hid the already measured `live_mcpbench_local` compare lane.
    - `observe snapshot` now selects the latest `live_mcpbench_local` row for the public compare lane and preserves raw chronological truth separately as `latest_mcp_task_matrix_raw_latest`;
    - the public MCP compare selector is scoped, not global-by-matrix: it must select `scope_project_code=amai` and `scope_namespace_code=live_mcpbench_local`, while a foreign project row with the same matrix name must not be eligible for `latest_mcp_task_matrix`;
    - `./scripts/proof_mcp_task_matrix.sh` now proves both sides of that contract: public `latest_mcp_task_matrix` is `matrix=live_mcpbench_local`, `compare=measured`, `approval=pending_human_review`, while `latest_mcp_task_matrix_raw_latest` remains `matrix=mcp_universe_local` with `blocked_statistics_incomplete`;
  - Queue 1 hardening proof-refresh 2026-06-02:
    - `src/benchmark_statistics.rs` now materializes `score_distribution_drift`;
    - `src/benchmark_promotion.rs` now fail-closes forged ready statistics when required method statuses are missing or unaccepted, including missing `score_distribution_drift`;
    - `./scripts/proof_memory_task_matrix.sh` now asserts memory `score_distribution_drift.status == measured` and numeric `lower / upper / delta / value` fields for measured statistics methods;
    - `./scripts/proof_mcp_task_matrix.sh` now asserts MCP `score_distribution_drift.status == not_applicable`, numeric measured method fields, an exact MCP-facing summary string and a hostile foreign `live_mcpbench_local` row that must not be selected by the public compare lane;
    - dashboard benchmark cards now surface `source_identity` for the raw snapshot key, payload root, matrix, scope, source event, captured time, payload SHA and baseline/candidate ids;
    - `./scripts/proof_observability.sh` now fail-closes if dashboard `Memory task matrix compare` or `MCP task matrix compare` stays on missing baseline after the matrix proof path, and now checks Score drift dashboard parity, numeric method integrity and dashboard `source_identity` equality with raw `/api/snapshot`;
    - default dashboard exporter on `127.0.0.1:9464` was restarted after a liveness timeout; post-restart `/healthz` returned `status=up`, `cache_stale=false`, and both Queue 1 dashboard cards showed measured compare with pending human review.
    - `./scripts/proof_observability.sh` reran green after the selection fix;
    - after `./scripts/reconnect_local.sh --client codex` and Codex `Reload Window`, live `amai_observe_snapshot` surfaced `latest_mcp_task_matrix_summary = compare=measured promotion=candidate_ready_for_measured_approval approval=pending_human_review`.
    - historical fixed tails, still useful as root-cause context:
      - первый честный latency tail был локализован не в matrix threshold, а в `observe_snapshot_green -> token_budget_dashboard_report -> assistant_scope`;
      - его корень был в false cache-miss law: `assistant_scope` source cache инвалидировался по global `working_state_event / token_budget_event / assistant_generation_turn_observed` summaries и ловил чужой observability noise;
      - после переключения на targeted context-pack summaries live `assistant_scope` pre-cache path вернулся к honest hit contour примерно `~0.52s` вместо ложных `~6s` miss-path spikes;
      - следующий реальный MCP tail оказался уже в `observe_snapshot_green -> active_agent_budget -> exact_client_limits_resolution`;
      - корень там был в repeated `5s` negative exact-limit lookup: при `Err(timeout)` без stale observation resolution не materialize-ил fresh missing cache, и каждый новый process/session снова платил timeout tax;
      - после fail-closed negative shared-cache path companion MCP proof historically returned green without changing `max_p95_ms`, but this is no longer a fresh 2026-04-24 green claim.
- `Queue 2 lifecycle transition discipline`
  - `materialized_minimal_slice`
  - canonical minimal Queue 2 contour теперь materialized end-to-end:
    - `sql/000_bootstrap.sql` теперь публикует:
      - `ami.lifecycle_transition_events_v1`
      - `ami.lifecycle_transition_stats_v1`
    - forgetting CLI теперь даёт exact lifecycle stats path:
      - `cargo run -- memory transition-stats --project ... --namespace ...`
    - lifecycle report now surfaces:
      - `observed_state`
      - `next_state`
      - `derivation_kind`
      - `retention_class`
      - `decay_policy`
      - `freshness_band`
      - `utility_band`
      - `access_band`
      - `transition_count`
      - `total_dwell_ms`
      - `avg_dwell_ms`
      - `p50_dwell_ms`
      - `p90_dwell_ms`
      - `last_recorded_at`
    - bootstrap currentness law now fail-closes on lifecycle stats type drift too, instead of checking only object existence;
    - `./scripts/proof_forgetting_consolidation.sh` is green with explicit Queue 2 assertions for `pruned`, `archived`, `pending_review` and conditional `compacted` rows.
  - what is still intentionally pending:
    - observe/dashboard lifecycle projection surfaces from later Queue 2/4 contours;
    - no premature Queue 3 hazard/Markov overbuild inside this minimal slice.
- `Markov/hazard lifecycle`
  - `materialized_minimal_slice`
  - canonical Queue 3 minimal advisory contour теперь materialized поверх Queue 2 transition dataset:
    - новый CLI path:
      - `cargo run -- memory cohort-risk --project ... --namespace ...`
    - advisory report now surfaces:
      - `expected_next_state`
      - `pending_review_risk_7d`
      - `archive_risk_30d`
      - `prune_risk_30d`
      - `expected_residency_ms`
      - `cohort_reason_summary`
      - plus explicit `transition_probabilities` and `dwell_p50/p75/p90_ms`
    - cohort split remains exact and bounded to:
      - `observed_state`
      - `derivation_kind`
      - `retention_class`
      - `decay_policy`
      - `freshness_band`
      - `utility_band`
      - `access_band`
    - probability block is honest `v1`:
      - empirical transition counts from `ami.lifecycle_transition_events_v1`
      - Laplace smoothing with `alpha = 1.0`
      - no hidden states, HMM or black-box replacement
    - horizon risks stay advisory-only:
      - derived from smoothed transition probability multiplied by observed within-horizon fraction for the target next-state
      - no direct authority to run prune/archive/policy actions
    - `./scripts/proof_forgetting_consolidation.sh` now includes Queue 3 cohort-risk assertions and is green.
    - follow-up visibility slice now materializes Queue 3 advisory summary into read-only observability surfaces:
      - `governance_surface.lifecycle_risk_summary`
      - dashboard governance card `Жизненный цикл памяти` now shows scoped advisory block with `expected_next_state`, `pending_review_risk_7d`, `archive_risk_30d`, `prune_risk_30d`
      - MCP/`observe snapshot` compact summary now surfaces `lifecycle_risk_summary`
    - targeted Rust tests for dashboard/MCP summary rendering are green.
  - follow-up approval slice now materialized as bounded advisory CLI:
    - `cargo run -- memory policy-simulate --project ... --namespace ...`
    - output stays `advisory_only_no_runtime_authority` and maps cohort-risk rows into explicit review recommendations (`review_revalidation_queue / review_archive_candidate / review_prune_candidate / observe_only / hold_current_policy`)
    - protected cohorts stay blocker-visible instead of being silently promoted to automation
  - what is still intentionally pending:
    - measured validation that the recommendation contour improves forgetting/revalidation discipline
    - broader Queue 3 approval/policy workflow beyond this bounded advisory CLI slice
  - current companion proof state:
    - `./scripts/proof_forgetting_consolidation.sh` = green after the policy-simulate slice.
    - `./scripts/proof_observability.sh` = green after the neighboring MCP matrix/dashboard no-data defect was reconciled.
- `Poisson capacity`
  - `materialized_minimal_slice`
  - execution path materialized как Queue 5 forecast-only contour.
  - canonical bounded Queue 5 surface теперь materialized end-to-end:
    - новый module/runtime path:
      - `src/capacity_forecast.rs`
    - новый CLI surface:
      - `cargo run -- observe capacity-forecast --window 5m`
    - scoped observability history now materialized for this contour:
      - `system_snapshot` now persists project-local `_observability.scope_project_code / scope_namespace_code`
      - Queue 5 history source now resolves as `project_scoped_observe_history`
    - first supported queue family for `v1` is surfaced truthfully:
      - `nats_events`
    - supported forecast fields for `v1` now surfaced exactly as planned:
      - `lambda`
      - `expected_arrivals`
      - `poisson_interval_95`
      - `observed_service_rate`
      - `capacity_margin`
    - dashboard now materializes read-only card `Capacity forecast`;
    - `observe snapshot` now materializes separate `capacity_forecast` block;
    - surface contract remains fail-closed:
      - `runtime_authority = false`
      - `routing_authority = false`
      - `truth_authority = false`
      - insufficient sample windows remain explicit, not promoted to success.
  - live runtime state is intentionally window-dependent:
    - latest `system_snapshot` already carries `capacity_forecast`;
    - durable status-truth claim is the scoped history basis:
      - `history_scope.mode = project_scoped_observe_history`
    - measured/insufficient state is not stable proof of completion, because it depends on recent `system_snapshot` density;
    - exact `history_points`, `sample_count`, `lambda`, `capacity_margin` and per-window status values belong to the dated raw snapshot/proof artifact for that run;
    - this keeps Queue 5 `materialized_minimal_slice / forecast-only`, but forbids documenting `5m = measured` or a fixed capacity-quality number as a durable live state until a stable measured-window validation lane exists.
  - current companion proof state:
    - targeted Rust tests for Poisson interval and bucket aggregation are green;
    - targeted Rust tests for Queue 5 dashboard-card fallback and measured-window rendering are green;
    - `./scripts/proof_observability.sh` is green after the 2026-04-25 rerun.
      - the proof now also asserts the `Capacity forecast` dashboard card and `observe snapshot.capacity_forecast` guardrails.
- `regression explain surface`
  - `materialized_minimal_slice`
  - execution path materialized как Queue 4 read-only explain contour.
  - canonical bounded Queue 4 surface теперь materialized end-to-end:
    - новый module/runtime path:
      - `src/regression_explain.rs`
    - новый CLI surface:
      - `cargo run -- observe regression-explain --surface ...`
    - supported outcomes для `v1` now surfaced exactly as planned:
      - `benchmark_pass`
      - `stale_error`
      - `retrieval_helpful`
    - `observe snapshot` теперь materialize-ит отдельный `regression_explain` block;
    - dashboard теперь materialize-ит read-only card `Regression explain`;
    - surface contract fail-closed:
      - `routing_authority = false`
      - `truth_authority = false`
      - `forgetting_authority = false`
      - `insufficient_sample` выводится явно, а не маскируется под success.
  - live runtime state after proof/rerun remains sample-dependent:
    - канонический dashboard после restart уже показывает `Regression explain`;
    - `api/snapshot.regression_explain` now populated;
    - exact sample-pool size, measured/insufficient counters and per-outcome class mix belong to the raw snapshot/proof artifact for that run;
    - when the outcome mix is one-sided, the surface must stay fail-closed with `insufficient_sample` instead of pretending measured regression quality exists;
  - current companion proof state:
    - `./scripts/proof_memory_task_matrix.sh` = green;
    - `./scripts/proof_mcp_task_matrix.sh` = green after strict-heavy contamination preflight and explicit failed-run artifact handling;
    - `./scripts/proof_observability.sh` = green after the 2026-04-25 rerun.
      - the proof now also asserts the `Regression explain` dashboard card and `observe snapshot.regression_explain` guardrails.
  - remaining honest gap:
    - Queue 4 уже production-visible как explain surface, но measured regression quality на live sample пока не достигнута;
    - следующий meaningful gain здесь будет не новый code-path, а накопление двустороннего sample contour, чтобы `insufficient_sample` сменился на measured model output.

### Фундаментальные blocker-ы

На текущий момент фундаментальных blocker-ов к старту scientific execution overlay не зафиксировано.

Есть только нормальные дисциплинарные риски:
- drift между current-state docs и target-state docs;
- попытка перепрыгнуть через очереди `Queue 0-5`;
- попытка кодить без stage gate;
- попытка принять compare-plane или procedural seed за уже завершённый full procedural memory contour;
- попытка трактовать `AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md` как обзор идей, а не как executable playbook.

### 2026-05-06 — GitHub-first one-command install bootstrap materialized

- закрыт конкретный beta-blocker, из-за которого product install path всё ещё начинался только после ручного `git clone`;
- добавлен [scripts/install_from_github.sh](../scripts/install_from_github.sh):
  - он сам клонирует или обновляет repo;
  - default clone target = `~/.local/share/amai/repo`;
  - затем запускает канонический `scripts/install_amai.sh` уже внутри clone;
  - canonical public source теперь materialized прямо в shell front-door как default `https://github.com/neo-2022/amai.git`, а `--repo-url` остаётся override path для fork/local checkout install.
- добавлен proof [scripts/proof_install_from_github.sh](../scripts/proof_install_from_github.sh) на path `clone -> install -> rerun without duplicate config`.
- добавлен proof [scripts/proof_install_from_github_public_default_source.sh](../scripts/proof_install_from_github_public_default_source.sh) на path `canonical public default source -> clone -> install` без явного `--repo-url`.
- proof bundle для этого install slice:
  - `./scripts/proof_install_from_github.sh`
  - `./scripts/proof_install_from_github_public_default_source.sh`
  - `./scripts/proof_install_auto.sh`

### 2026-05-06 — Install prerequisite front-door fail-closed materialized

- закрыт следующий public-beta blocker после GitHub bootstrap: clean-machine install больше не должен проваливаться слишком поздно и слишком технично при отсутствии локальных prerequisite binaries;
- [scripts/install_amai.sh](../scripts/install_amai.sh) теперь до `cargo run` обязан:
  - fail-closed на отсутствующем `cargo`;
  - fail-closed на отсутствующем `rustc`;
  - для local stack path fail-closed на отсутствующем `docker` или `docker compose`;
  - не требовать `docker` для `--skip-stack` и remote-host onboarding path;
- добавлен hostile proof [scripts/proof_install_prereq_frontdoor.sh](../scripts/proof_install_prereq_frontdoor.sh) на missing `cargo`, missing `rustc`, missing `docker`, missing `docker compose` и safe bypass через `--skip-stack`.

### 2026-05-06 — Compact-chat front-door now rejects unusable clean-surface payloads

- закрыт следующий behavioral beta-blocker в `continuity_compact_chat` shell front-door: API payload больше не считается успехом, если в нём нет реального `chat_start_restore.prompt_text` или нет ни auto-launch команды, ни честного manual clean-surface action;
- scripts/continuity_compact_chat.sh теперь fail-closed принимает compact-chat projection только если сохранены:
  - project/namespace identity;
  - `operator_notice.kind`;
  - `handoff.headline` и `handoff.next_step`;
  - непустой `chat_start_restore.prompt_text`;
  - хотя бы один usable clean-surface transition surface: `operator_notice.launch_clean_chat_command` или `operator_notice.required_host_action`;
- hostile proof scripts/proof_continuity_frontdoor_semantic_invalid_payload_fail_closed.sh расширен отдельными negative-path на missing prompt и missing launch/manual guidance.

### 2026-05-06 — Compact-chat delivery/chat notice now preserves actionable clean-surface fields

- закрыт следующий user-path gap после shell front-door: top-level `delivery_surface_notice/chat_notice` для compact-chat больше не теряет actionable clean-surface fields и не заставляет notice-only consumer разбирать sibling payload вручную;
- [src/observe/observe_control_api.rs](../src/observe/observe_control_api.rs) теперь сохраняет в `compact_chat_delivery_surface_notice_payload` не только `prompt_text/prompt_file/required_host_action`, но и:
  - `launch_clean_chat_command`;
  - `launch_clean_chat_fallback_command`;
  - `launch_clean_chat_command_kind`;
  - `clean_chat_launch`;
  - `manual_fallback_steps`;
- это удержано companion unit-покрытием на source-preserving и blank-fallback ветках notice payload.

### 2026-05-06 — Dashboard compact-chat selector now surfaces actual launch commands

- закрыт следующий compact-chat assist gap: dashboard target selector больше не ограничивается `Auto-launch status` / `Launch bridge`, а показывает и сами actionable clean-surface launch commands;
- [src/dashboard/dashboard_client_budget_support.rs](../src/dashboard/dashboard_client_budget_support.rs) теперь кладёт в selector state:
  - `compact_chat_launch_command`;
  - `compact_chat_launch_fallback_command`;
- [src/dashboard/dashboard_template.html](../src/dashboard/dashboard_template.html) теперь выводит обе команды в compact-chat tooltip как `tooltip-target-picker-command`, а [src/dashboard/dashboard_renderer.rs](../src/dashboard/dashboard_renderer.rs) держит это structural regression guard-ом.

### 2026-05-06 — Compact-chat dashboard assist/toast now includes launch commands

- закрыт ещё один remaining user-path drift: dashboard compact-chat assist/toast раньше включал `note / required_host_action / prompt_file`, но терял actual `launch_clean_chat_command` и `launch_clean_chat_fallback_command`, даже когда notice payload их уже содержал;
- [src/dashboard/dashboard_template.html](../src/dashboard/dashboard_template.html) теперь прокидывает обе команды в `buildCompactChatAssistText(...)` и materialize-ит их в assist text как:
  - `Launch command: ...`
  - `Launch fallback: ...`
- [src/dashboard/dashboard_renderer.rs](../src/dashboard/dashboard_renderer.rs) держит это structural regression guard-ом.

### 2026-05-06 — Compact-chat observe surface now has one final response contract

- закрыт ещё один beta-readiness proof gap: `/api/client-budget-compact-chat` раньше собирал final response inline, и launch/prompt contract держался на разрозненных helper-тестах вместо одного канонического response builder-а;
- [src/observe/observe_control_api.rs](../src/observe/observe_control_api.rs) теперь materialize-ит final payload через `compact_chat_response_payload(...)`, который сводит:
  - compact summary;
  - `delivery_surface_notice`;
  - `chat_notice`;
  - shared launch/prompt/manual-fallback contract;
- там же новый regression `compact_chat_response_payload_keeps_summary_and_notice_launch_contract_aligned` доказывает, что launch commands, command kind, prompt text, thread identity, `clean_chat_launch` и `manual_fallback_steps` доходят до итогового observe surface согласованно, а не теряются между summary и notice lanes.
- companion bundle scripts/proof_client_clean_chat_launch.sh теперь тоже включает:
  - `compact_chat_response_payload_keeps_summary_and_notice_launch_contract_aligned`;
  - `dashboard_html_keeps_compact_chat_assist_path_source_first`;
  так что clean-chat launch contour больше не держится только на helper/runtime unit lanes без broad user-path companion proof.
- final observe response теперь pinned не только для `requested`, но и для оставшихся fail-closed delivery states:
  - `launch_failed`;
  - `available_not_requested`;
  через новые regressions в [src/observe/observe_control_api.rs](../src/observe/observe_control_api.rs), чтобы top-level `chat_notice/delivery_surface_notice` не теряли truth о том, почему clean-surface launch не дошёл до auto-open.
- тем же способом теперь pinned и последние два host-launch verdict-а:
  - `bridge_unavailable`;
  - `disabled_by_policy`;
  так что final response contour закрыт по всей canonical state-линейке `requested / launch_failed / available_not_requested / bridge_unavailable / disabled_by_policy`, а не только по happy-path и одному failure классу.

### 2026-05-06 — Compact-chat success path no longer overclaims seamless launch

- закрыт следующий truth-sensitive defect: simple `code chat` exit-zero больше не трактуется как доказанный seamless clean-surface transition;
- bounded local live-process check показал только `launch command exited zero`, но не дал доказательства новой видимой clean surface в `code --status`, поэтому source contract переведён в fail-closed форму;
- src/continuity/continuity_compact_chat_helpers.rs теперь на `requested`:
  - сохраняет `required_host_action` вместо его silent drop;
  - меняет operator notice/message на verification-first wording;
  - больше не говорит, что manual injection шаг уже точно не нужен;
- [src/continuity.rs](../src/continuity.rs) human CLI surface теперь тоже говорит не “уже готово”, а “launch requested, verification still required”, пока live-client proof не materialized;
- companion regressions в [src/continuity.rs](../src/continuity.rs) и [src/observe/observe_control_api.rs](../src/observe/observe_control_api.rs) закрепляют, что `requested` surface сохраняет `required_host_action` и не теряет truthful fallback/verification contract.

### 2026-05-07 — VS Code Codex extension bridge candidate is now pinned as local proof, not folklore

- закрыт ещё один proof gap перед beta-readiness audit: наличие extension-native bridge candidate для clean-surface continuation больше не держится на устном предположении после ручного bundle-reading;
- добавлен scripts/proof_vscode_compact_chat_extension_bridge.sh, который на живой локальной машине fail-closed проверяет, что установленный `openai.chatgpt` extension bundle действительно содержит:
  - contributed commands `chatgpt.newChat` и `chatgpt.newCodexPanel`;
  - runtime command registration в `out/extension.js`;
  - internal webview bridge `open-vscode-command` + `shared-object-set composer_prefill` в `use-start-new-conversation-*.js`;
- это proof не повышает claim до seamless UX и не подменяет live-client transition evidence; он лишь закрепляет, что следующий кандидат на честный automatic clean-surface bridge реально существует в установленном extension bundle, а не выдуман из воздуха.

### 2026-05-07 — VS Code external bridge boundary is now pinned as local blocker evidence

- закрыт ещё один beta-readiness proof gap: remaining blocker по VS Code clean-surface path больше не описывается расплывчато как “наверное, внешний bridge ещё не materialized”;
- добавлен scripts/proof_vscode_compact_chat_external_bridge_boundary.sh, который на живой локальной машине fail-closed проверяет, что:
  - `code --help` всё ещё не даёт внешнего `--command` front-door для вызова extension commands;
  - установленный `openai.chatgpt` extension `onUri` handler всё ещё маршрутизирует только `uri.path` в `navigateToRoute(path)`;
  - более сильный `composer_prefill` bridge по-прежнему живёт только внутри webview bundle, а не как внешний public launch contract;
- это не “доказательство отсутствия всех возможных путей”, а честное local blocker evidence для текущей поддерживаемой машины и установленного extension bundle.

### 2026-05-07 — Amai public VS Code clean-surface bridge is now materialized

- закрыт крупный beta-blocker: Amai больше не зависит только от upstream route-only `onUri`, internal-only `composer_prefill` или `code chat` command-contract для VS Code clean-surface continuation;
- добавлены:
  - tools/vscode-amai-bridge/package.json
  - tools/vscode-amai-bridge/extension.js
  - tools/vscode-amai-bridge/README.md
  - scripts/install_vscode_amai_bridge.sh
  - scripts/proof_vscode_compact_chat_public_bridge.sh
- bridge materialize-ит public `onUri` + command `amaiVscodeBridge.openCleanChat`, читает `prompt_file`, пишет `result_file` truth и открывает clean surface только через public VS Code/Codex commands:
  - `chatgpt.openSidebar`
  - `chatgpt.newChat`
  - `chatgpt.newCodexPanel`
  - `type`
- src/continuity/continuity_compact_chat_helpers.rs теперь предпочитает `vscode_uri_amai_bridge`, если bridge установлен и доступен `xdg-open`; старый `code chat --reuse-window` остаётся truthful fallback, а не притворяется единственным automatic path;
- [scripts/onboard_local.sh](../scripts/onboard_local.sh) теперь после `--client vscode` автоматически ставит этот bridge, так что one-command onboarding materialize-ит не только stack/MCP/startup, но и сам clean-surface public bridge;
- [scripts/proof_onboarding.sh](../scripts/proof_onboarding.sh) в этом состоянии снова зелёный, так что install contour не сломан новым bridge install step.

### 2026-05-07 — VS Code public bridge is now live-verified and fail-closed on unverified hosts

- закрыт ещё один truth-sensitive defect: сам факт install/public URI bridge больше не считается достаточным основанием для auto-launch promotion;
- добавлен scripts/verify_vscode_compact_chat_public_bridge_live.sh, который на живом VS Code host:
  - запускает `xdg-open vscode://amai.amai-vscode-bridge/open-clean-chat?...`;
  - ждёт `result_file` от extension;
  - требует финальный `status = launch_requested`, а не промежуточный `launch_started`;
  - при успехе умеет записывать workspace-local verification artifact `.amai/onboarding/vscode-public-bridge-live-state.json`;
- добавлен scripts/proof_vscode_compact_chat_public_bridge_live.sh, который materialize-ит этот live verification artifact как канонический bounded proof lane;
- src/continuity/continuity_compact_chat_helpers.rs теперь fail-closed предпочитает `vscode_uri_amai_bridge` только если:
  - bridge установлен;
  - доступен live-verified VS Code URI launcher;
  - существует live verification artifact со статусом `live_launch_verified`;
- без этого marker-а VS Code path больше не притворяется public-bridge-ready и откатывается к truthful `vscode_code_chat_cli` command-contract; install/reinstall bridge теперь ещё и сбрасывает stale live marker через scripts/install_vscode_amai_bridge.sh.

### 2026-05-07 — VS Code public bridge launcher now bypasses desktop-file mediation

- закрыт ещё один UX defect: canonical `vscode_uri_amai_bridge` launch больше не идёт через общий `xdg-open` mediator, а предпочитает прямой `code --open-url` path;
- live audit на этой машине показал неприятный companion symptom у старого `xdg-open` path: extension действительно активировался по `onUri`, но рядом появлялся побочный `untitled:/.../vscode:/art-local...` dirty surface в renderer logs;
- src/continuity/continuity_compact_chat_helpers.rs теперь строит public bridge launch command через `code --open-url`, если `code` binary доступен, и уходит в `xdg-open` только как fallback;
- scripts/verify_vscode_compact_chat_public_bridge_live.sh синхронно переведён на тот же direct launcher, чтобы proof lane проверял именно канонический runtime path, а не старую desktop-mediated ветку.

### 2026-05-07 — VS Code public bridge now proves no new dirty URI editor growth on the bounded lane

- закрыт ещё один UX defect: bounded live proof для `vscode_uri_amai_bridge` теперь проверяет не только `launch_requested`, но и то, что launch не наращивает известный dirty renderer след `untitled:/.../vscode:/amai.amai-vscode-bridge/open-clean-chat...`;
- tools/vscode-amai-bridge/extension.js теперь после `handleUri` пытается закрывать transient bridge editor/tabs, если такие surface всё же успевают появиться;
- scripts/verify_vscode_compact_chat_public_bridge_live.sh теперь считает dirty-surface events до и после live launch и fail-closed режет proof, если счётчик вырос;
- текущий workspace-local artifact `.amai/onboarding/vscode-public-bridge-live-state.json` на этой машине фиксирует bounded truth `before_count = 2`, `after_count = 2`, то есть канонический direct-launch path не добавил новых dirty events поверх уже исторически существующих следов.

### 2026-05-07 — VS Code public bridge install contour is now version-aware and code-visible

- закрыт ещё один truth-sensitive defect: install contour больше не может молча подменять текущий bridge bundle stale same-version copy и при этом притворяться “installed” только по наличию директории;
- tools/vscode-amai-bridge/package.json теперь version-bumped до `0.0.2`, так что runtime bundle change больше не живёт под старым extension version id;
- scripts/install_vscode_amai_bridge.sh теперь удаляет все старые `amai.amai-vscode-bridge-*` directories перед copy/install, а не оставляет version drift в profile;
- scripts/verify_vscode_compact_chat_public_bridge_live.sh больше не hardcode-ит `0.0.1`, а читает expected version из source `package.json`;
- scripts/proof_vscode_compact_chat_public_bridge.sh теперь доказывает не только file presence, но и install/registration truth: после isolated install сам `code --extensions-dir ... --list-extensions --show-versions` обязан видеть точный `amai.amai-vscode-bridge@0.0.2`;
- это не закрывает live UX beta-gap целиком: на уже открытом локальном VS Code окне всё ещё подтверждён отдельный stale running-profile blocker, где старый loaded bridge runtime может не отдать новый `ui_cleanup` result contract без reload/restart.

### 2026-05-08 — VS Code bridge install now rewrites stale registration and exposes a first-class sidebar UI

- закрыт ещё один реальный UI/install defect: bridge больше не зависит от stale `art-local.amai-vscode-bridge-*` registration в `~/.vscode/extensions/extensions.json`, из-за которой уже установленный новый bundle мог не показывать fresh activity-bar/sidebar contributions в живом VS Code окне;
- tools/vscode-amai-bridge/package.json теперь version-bumped до `0.0.3`, а сам bridge materialize-ит полноценный UI-contour: activity-bar container `Amai`, sidebar view `amai.sidebar` и workspace launch commands для sidebar/panel;
- scripts/install_vscode_amai_bridge.sh теперь не только sync-ит current bundle в `~/.vscode/extensions/amai.amai-vscode-bridge-<version>`, но и rewrite-ит matching entry в `extensions.json` на exact current path/version и удаляет stale `art-local.amai-vscode-bridge-*` aliases вместо silent compatibility-shim dependence;
- новый bounded proof scripts/proof_vscode_amai_bridge_registry_sync.sh fail-close доказывает этот exact contour: после install `extensions.json` обязан ссылаться на current `amai.amai-vscode-bridge-0.0.3`, а stale `art-local` alias обязан исчезнуть;
- companion UI proof scripts/proof_vscode_amai_bridge_ui_surface.sh доказывает, что source/install bundle реально содержит activity-bar container, sidebar view, icon asset и workspace chat commands, а не только старый `onUri` bridge.
- поверх этого закрыт ещё один user-facing UI defect: activity-bar icon теперь больше не временный bridge glyph, а родной Amai mark, а extension details теперь используют тот же brand mark вместо generic package icon;
- в том же contour закрыт sibling view-contract defect: `amai.sidebar` теперь явно materialize-ится как `type = webview`, так что opened sidebar больше не должен падать в VS Code placeholder `Отсутствует зарегистрированный поставщик данных...`, который относится к tree/data-provider view без registered provider.
- закрыт ещё один direct UX defect в том же sidebar contour: launch buttons больше не зависят от fragile `acquireVsCodeApi()/postMessage/onDidReceiveMessage` chain, а используют direct `command:` URIs under `enableCommandUris`, поэтому клик либо реально запускает `amaiVscodeBridge.openWorkspaceSidebarChat` / `amaiVscodeBridge.openWorkspacePanelChat`, либо fail-close показывает `Amai launch failed: ...` вместо silent no-op.
- после live click probe закрыт и следующий companion runtime defect: sidebar launch path реально падал на прямом `ReferenceError` из-за typo в `collectVisibleSurfaceState`, где result payload ожидал `non_bridge_tab_labels`, а код собирал `nonBridgeTabLabels`; tools/vscode-amai-bridge/extension.js теперь materialize-ит exact field `non_bridge_tab_labels: nonBridgeTabLabels`, а scripts/proof_vscode_amai_bridge_ui_surface.sh держит structural guard на этот contour, чтобы silent regression не вернулся.

### 2026-05-07 — Stale running-profile bridge runtime now fails closed by explicit version mismatch

- закрыт ещё один truth-sensitive defect: stale уже загруженный VS Code bridge runtime больше не маскируется под generic `ui_cleanup` failure и не требует догадок по косвенному поведению;
- tools/vscode-amai-bridge/extension.js теперь пишет `public_bridge.version` прямо в `launch_started` / `launch_requested` / `launch_failed` result payload;
- scripts/verify_vscode_compact_chat_public_bridge_live.sh теперь читает expected version из source `tools/vscode-amai-bridge/package.json` и fail-closed режет live lane отдельным verdict-ом `bridge runtime version mismatch`, если already-loaded VS Code host отвечает старым runtime contract;
- src/continuity/continuity_compact_chat_helpers.rs теперь повышает `vscode_uri_amai_bridge` до verified surface только если live marker несёт не просто authority и cleanup truth, а ещё и точную source-matching `public_bridge.version`;
- companion Rust proof теперь прямо закрепляет negative path на missing/wrong runtime version, так что stale runtime больше не может пройти verify path молча.

### 2026-05-07 — Live public bridge proof no longer false-fails on empty dirty-surface scan or exact `false` cleanup state

- закрыт ещё один реальный proof-harness defect: bounded live proof для `vscode_uri_amai_bridge` раньше мог упасть ещё до launch из-за `pipefail`-цепочки в dirty-surface scan, когда `renderer.log` не содержал ни одного bridge match и `xargs rg` возвращал `123` вместо честного `0`;
- scripts/verify_vscode_compact_chat_public_bridge_live.sh теперь нормализует zero-match dirty-surface path в явный счётчик `0`, а не режет весь proof ложным early-exit;
- в том же verifier закрыт второй truth-sensitive defect: extraction `ui_cleanup.active_editor_matches_bridge_uri_after` больше не использует jq-ветку `// true`, которая превращала корректный `false` в ложный fallback `true` и из-за этого маскировала уже успешный cleanup contract как якобы broken;
- после этих двух фиксов live lane на текущей машине стал реально зелёным: scripts/proof_vscode_compact_chat_public_bridge_live.sh проходит, а workspace-local artifact `.amai/onboarding/vscode-public-bridge-live-state.json` фиксирует `public_bridge.version = 0.0.2`, `dirty_surface.before_count = 0`, `dirty_surface.after_count = 0`, `ui_cleanup.success = true` и `active_editor_matches_bridge_uri_after = false`.

### 2026-05-07 — Live public bridge proof no longer overclaims stale default-profile registration as runtime truth

- закрыт ещё один truth-sensitive defect: bounded live proof раньше считал default `code --list-extensions --show-versions` authoritative precheck и мог ложно падать на `amai.amai-vscode-bridge@0.0.3`, хотя source bundle, disk install contour и сам живой bridge runtime уже были `0.0.2`;
- прямой runtime probe на этой машине подтвердил корневой факт: default profile registration шумит stale version string, но `code --open-url vscode://amai.amai-vscode-bridge/...` пишет result payload с `public_bridge.version = 0.0.2`, `status = launch_requested` и green `ui_cleanup`;
- закрыт ещё один proof-artifact truth gap: live state для публичного VS Code bridge теперь сохраняет полный `bridge_result` и machine-readable capability drift вместо того, чтобы отбрасывать всё выше `public_bridge.version/ui_cleanup`;
- это материализовало более точную beta-boundary: installed bridge bundle и loaded runtime уже materialize-ят `visible_surface` payload truth, поэтому higher clean-surface UX proof теперь опирается на `runtime_capabilities.visible_surface_payload_present = true` и `runtime_capability_drift.visible_surface_missing_from_runtime_result = false`, а не на старую missing-сurface формулировку;
- bounded proof для этой границы теперь отдельный и зелёный: scripts/proof_vscode_compact_chat_visible_surface_runtime_boundary.sh.
- закрыт ещё один blocker-sharpening gap над тем же runtime payload: public refresh candidates сами по себе уже не “неизвестный следующий шаг”, а проверенная тупиковая ветка для этой машины;
- новый bounded proof scripts/proof_vscode_compact_chat_runtime_refresh_boundary.sh подтверждает, что `code --open-url 'command:workbench.action.restartExtensionHost'` и `code --open-url 'command:workbench.action.reloadWindow'` не ломают `visible_surface` runtime payload: после каждого refresh probe lower live bridge lane остаётся зелёным, `runtime_capabilities.visible_surface_payload_present` остаётся `true`, а `runtime_capability_drift.visible_surface_missing_from_runtime_result` остаётся `false`;
- это уже не локализация missing-surface blocker, а подтверждение сохранения payload truth на текущем host.
- scripts/verify_vscode_compact_chat_public_bridge_live.sh теперь использует disk install truth under `~/.vscode/extensions` plus runtime result version as source of truth и больше не валит live lane только из-за stale default-profile registration drift;
- bounded negative path теперь fail-closed сформулирован честно: verifier режет lane при missing bridge bundle, missing `openai.chatgpt` bundle, disk/source version mismatch или runtime/source version mismatch, но не подменяет эти классы риска шумным default-profile extension listing.

### 2026-05-07 — VS Code bridge install no longer makes the live bundle path disappear during reinstall

- закрыт ещё один lower-layer defect под live UX contour: scripts/install_vscode_amai_bridge.sh больше не делает destructive `rm -rf bridge-dir && cp -R ...`, из-за которого running VS Code host уже реально логировал `Unable to read file '~/.vscode/extensions/amai.amai-vscode-bridge-0.0.2/package.json'` и `Extension not found at the location ...` прямо во время reinstall;
- install contour теперь sync-ит source bundle in-place в exact target dir `~/.vscode/extensions/amai.amai-vscode-bridge-<version>`: через `rsync -a --delete` when available и через non-destructive overlay fallback вместо удаления самого target path;
- тот же install contour теперь ещё и сериализован file-lock-ом внутри extensions root, так что concurrent reinstall не может заново смешать cleanup sibling dirs с active sync path;
- old sibling bridge versions всё ещё удаляются после успешного sync, но уже не ценой исчезновения текущего live bundle path из-под running host;
- новый bounded proof scripts/proof_vscode_amai_bridge_install_live_safe.sh фиксирует именно этот contract: после install `package.json` в exact target dir обязан существовать, а в свежем хвосте текущего `sharedprocess.log` не должен появляться новый missing-manifest error для этого bridge path;
- companion proofs scripts/proof_vscode_compact_chat_public_bridge.sh и scripts/proof_vscode_compact_chat_public_bridge_live.sh остались зелёными после этого safe-install fix, так что lower install contour больше не добавляет noise в текущий bounded live lane.

### 2026-05-07 — Fresh isolated-host clean-surface blocker is now sharply localized to URI delivery

- закрыт ещё один blocker-sharpening proof-gap: remaining fresh-host UX uncertainty больше не размазана по всей clean-surface линии;
- новый bounded proof scripts/proof_vscode_compact_chat_isolated_host_uri_delivery_boundary.sh поднимает brand-new isolated VS Code host на временных `user-data-dir` и `extensions-dir`, копирует туда `openai.chatgpt` и текущий `amai.amai-vscode-bridge`, ждёт startup, а затем повторно отправляет `code --open-url vscode://amai.amai-vscode-bridge/...`;
- truth boundary на текущей машине теперь конкретная: isolated host уже успевает активировать `openai.chatgpt` в `exthost.log`, но follow-up URI delivery всё ещё не materialize-ит bridge result file за bounded timeout;
- закрыт ещё один sibling blocker-sharpening gap для того же isolated contour: cold one-shot startup path тоже больше не остаётся недоказанной надеждой;
- новый bounded proof scripts/proof_vscode_compact_chat_isolated_direct_uri_startup_boundary.sh подтверждает, что даже прямой `code --user-data-dir ... --extensions-dir ... --open-url vscode://amai.amai-vscode-bridge/...` на brand-new isolated host не materialize-ит bridge result file за bounded timeout, хотя `openai.chatgpt` activation уже виден в `exthost.log`;
- это ещё уже локализует remaining beta-blocker: проблема уже не в “может быть, isolated host надо стартовать сразу через URI”, а в более глубоком truthful startup/runtime-delivery contour поверх VS Code.
- закрыт ещё один реальный UX-supportability defect в том же proof contour: isolated proof-окна VS Code больше не должны оставаться висеть после завершения проверки и захламлять пользовательскую сессию;
- для этого добавлен targeted teardown helper [scripts/close_vscode_temp_host.sh](../scripts/close_vscode_temp_host.sh), который гасит только temp-host процессы, привязанные к временному `user-data-dir`, а оба isolated proof-скрипта теперь вызывают его через `trap`;
- companion non-regression proof scripts/proof_vscode_compact_chat_isolated_window_cleanup.sh подтверждает, что после прогона isolated warm/follow-up и cold/one-shot proof pair набор temp `--user-data-dir /tmp/tmp...` VS Code host процессов не увеличивается.
- закрыт ещё один blocker-sharpening gap над оставшимся VS Code startup contour: fallback `vscode_code_chat_cli` тоже больше не остаётся недоказанной надеждой на automation-safe isolated front-door;
- новый bounded proof scripts/proof_vscode_code_chat_isolation_boundary.sh фиксирует текущий CLI contract: `code chat` surface-ит `--profile` и `--new-window`, но не surface-ит `--user-data-dir` и `--extensions-dir`, поэтому этот fallback path на текущем VS Code build нельзя честно использовать как isolated startup proof для beta-ready clean-surface claim.
- закрыт ещё один blocker-sharpening gap над последним оставшимся VS Code fallback path: `vscode_code_chat_cli` сейчас нельзя честно поднять как isolated beta-startup lane;
- новый bounded proof scripts/proof_vscode_code_chat_cli_isolation_boundary.sh подтверждает, что subcommand `code chat` сейчас считает `--user-data-dir` и `--extensions-dir` неизвестными опциями и не пишет `exthost.log` в указанный временный `user-data-dir`;
- это значит, что `vscode_code_chat_cli` пока остаётся только command-contract fallback, а не truthful isolated startup proof path для beta.
- это значит, что следующий beta-blocker уже не “вообще clean-surface UX непонятен”, а гораздо уже: нужен truthful contour для isolated-host URI delivery / fresh-host front-door, после которого можно возвращаться к более высокому visible-surface / startup-restore proof.

### Главная честная незакрытая проблема

Самый важный product gap сейчас такой:
- длинные чаты с несколькими линиями работы ещё не переходят в новую чистую рабочую поверхность полностью бесшовно во всех host/client средах.
- machine-readable и prompt-side restore для multi-line obligations уже materialized;
- compact-chat default/operator path теперь уже сам запрашивает clean chat surface, но больше не притворяется, что одного `launch command exited zero` достаточно для снятия manual verification/fallback шага;
- onboarding/startup artifact path снова согласован с этим contract-ом и не теряет machine-readable startup source-of-truth после reinstall/proof path;
- compact-chat host-launch contour now truthfully surfaces `available_not_requested`, `bridge_unavailable`, `disabled_by_policy`, `requested` and `launch_failed` instead of pretending success when auto-launch is unavailable, policy-gated or command-failed;
- `requested` and `launch_failed` are proof-backed only as opt-in host command-contract states, not proof of seamless client UX;
- новый local extension proof теперь отдельно подтверждает, что в установленном VS Code Codex bundle есть internal bridge candidate (`newChat` / `newCodexPanel` / `composer_prefill`), но этот факт сам по себе всё ещё не равен доказанному внешнему seamless path;
- новый negative boundary proof теперь отдельно подтверждает и противоположную сторону: на текущей машине у upstream VS Code CLI всё ещё нет public `--command` front-door, а upstream extension `onUri` path всё ещё route-only, поэтому bridge пришлось materialize-ить в Amai локально, а не ждать скрытого public surface сверху;
- новый public bridge proof теперь отдельно подтверждает, что Amai уже materialize-ит собственный `vscode_uri_amai_bridge` и auto-installs его на `onboard_local.sh --client vscode`, а новый live proof подтверждает ещё и bounded `launch_requested` path через реальный `xdg-open -> vscode://... -> onUri -> openSidebar/newChat/type`;
- новый public bridge proof теперь отдельно подтверждает, что Amai уже materialize-ит собственный `vscode_uri_amai_bridge` и auto-installs его на `onboard_local.sh --client vscode`, а новый live proof подтверждает bounded `launch_requested` path уже на каноническом direct launcher `code --open-url -> onUri -> openSidebar/newChat/type` без роста known dirty-surface counter;
- compact-chat clean-chat launch support now has a per-client command-contract: VS Code surface-ит `vscode_uri_amai_bridge` только после workspace-local live verification marker, иначе truthful fallback остаётся `vscode_code_chat_cli`; Codex/Hermes/OpenClaw/generic-style clients остаются `manual_only`, пока для них не materialized реальный automatic bridge;
- compact-chat теперь ещё и materialize-ит current client surface и client-specific manual fallback steps для non-VSCode fallback, чтобы manual path был не codex-only и не generic, а привязанным к реальному client surface;
- compact-chat client surface теперь включает и concrete reconnect/open-new-chat assist commands, а не только путь до startup surface;
- compact-chat per-client assist теперь surfaced ещё и прямо в dashboard KPI selector, а не остаётся только в API/operator notice;
- dashboard KPI selector теперь показывает не только manual fallback path, но и текущий auto-launch bridge status / unavailable reason / UX boundary для clean-chat path;
- этот `clean-chat` / `compact-chat` contour относится к delivery/launch surface для новой
  рабочей поверхности и не является ядром памяти `Amai` или отдельным source-of-truth слоем;
- remaining gap теперь сузился ещё уже: bounded bridge launch, no-new-dirty-surface guard, exact version-truth и live public-bridge proof на текущем host уже доказаны; до beta всё ещё нужен более высокий UX proof, что новая clean surface не только получает `launch_requested`, а действительно видимо открывается как нужная рабочая поверхность и что startup restore воспринимается там пользователем без ручного rescue path.
- предыдущий apparent blocker про already-open stale VS Code host на этой машине оказался смешанным с verifier drift: explicit version gate был полезен и truthful, но фактический красный live lane держался ещё и на двух harness-defect-ах. После их исправления текущий loaded host проходит bounded live proof; automatic refresh path для будущих stale-host сценариев остаётся желательным hardening, но это уже не главный доказанный beta-blocker этой машины.
- отдельный code-grounded blocker внутри текущего `compact-chat` shell/observe/dashboard/proof contour после последних фиксов не подтверждён: remaining beta-risk теперь уже не в потерянном contract/state surface, а в отсутствии live-client proof, что clean-surface transition реально бесшовен в поддерживаемых host/client средах.
- как bounded precursor к этому live-proof gap теперь materialized отдельный observe-host launch lane:
  scripts/proof_host_current_thread_control_uri_launch.sh
  доказывает, что server-side host control launch не только описан в surface, но и реально выполняет `xdg-open` path с `launch_method=xdg_open` и `verification_state=launch_command_executed_exit_zero`, при этом недоступный external launch surface fail-closed отвергается.

Это не должно забываться.
Это один из главных итоговых outcomes всей реализации.

## Fresh update 2026-05-08

- `scripts/remove_amai.sh` больше не является misleading alias к client-only disconnect на Linux managed install path.
- Теперь `remove_amai.sh` автоматически переключает `bootstrap remove` в full uninstall mode, если команда запущена из стандартного GitHub clone `~/.local/share/amai/repo`.
- Full uninstall contour теперь:
  - снимает client config и startup instructions;
  - удаляет локальный `amai.amai-vscode-bridge` bundle для `VS Code`;
  - отключает `systemd --user` unit `amai-stack.service`;
  - делает `docker compose --profile monitoring down --remove-orphans --volumes`;
  - удаляет runtime tree и managed clone root.
- `bootstrap disconnect` при этом сохранён как узкий client-only path и остаётся каноническим выбором для случаев, где install/runtime нужно оставить живыми.
- Новые proofs:
  - `cargo test --quiet remove_vscode_bridge_install_removes_bundle_and_registry_entries`
  - `./scripts/proof_remove_amai_full.sh`
- Live laptop verification for this contour closed the old truth gap: раньше one-command uninstall был ложным claim, потому что `remove_amai.sh` снимал только client config; теперь full remove materialized, а cleanup verified по unit/service/container/volume/extension/runtime слоям.
- закрыт ещё один install/autostart defect под laptop lifecycle contour: `scripts/install_stack_autostart.sh` больше не пишет `amai-stack.service` прямо в финальный путь, из-за чего прерванный install мог оставить обрезанный user-unit без `ExecStart` и ломать следующий one-command install через `Loaded: bad-setting`;
- unit render теперь идёт через temporary file + atomic `mv`, а `scripts/proof_stack_autostart.sh` дополнительно стартует из уже повреждённого preexisting `amai-stack.service` и проверяет, что rerender восстанавливает полный unit contract вместо silent reuse битого файла.
- закрыт ещё один client-install truth gap под laptop lifecycle contour: `scripts/install_vscode_amai_bridge.sh` больше не assume-ит только `~/.vscode/extensions`, а truthful-detect-ит `code -> codium/VSCodium` и кладёт `amai.amai-vscode-bridge` в `~/.vscode-oss/extensions`, если живой `code` реально смотрит туда;
- companion cleanup contour materialized симметрично: `remove_vscode_bridge_install()` и `./scripts/proof_remove_amai_full.sh` теперь чистят и `~/.vscode/extensions`, и `~/.vscode-oss/extensions`, чтобы one-command uninstall не оставлял bridge bundle/registry хвосты у `codium`;
- новые proofs:
  - `./scripts/proof_vscode_amai_bridge_codium_root.sh`
  - `cargo test --quiet remove_vscode_bridge_install_removes_bundle_and_registry_entries`
  - `./scripts/proof_remove_amai_full.sh`
- fresh live laptop rerun against public GitHub `main` now closed the exact one-command lifecycle claim on AltLinux/VSCodium host:
  - `./scripts/install_amai.sh --client vscode --stack-profile default --yes` reached `Amai готов` on revision `91ad1814`;
  - `./scripts/status.sh` on the laptop was green for `postgres/qdrant/s3/nats/compatibility`;
  - follow-up `./scripts/remove_amai.sh --client vscode` removed clone/state/unit/runtime tree and cleaned bridge traces from both `~/.vscode/extensions` and `~/.vscode-oss/extensions`.
- remaining user-facing gap for the broader laptop story is now narrower and explicit:
  - GitHub one-command install/remove is proof-backed;
  - but `find Amai in VS Code Extensions search and install it as a published marketplace extension` is still not materialized, because marketplace/OpenVSX publishing contour has not been closed yet.
- **Архив удалённого VS Code/OpenVSX bridge contour:** записи ниже до следующего `Fresh update` описывают прежнее состояние на 2026-05-09. Они не являются current implementation status; bridge/package/publish scripts и extension source удалены 2026-07-12.
- packaging/publish contour был materially closer to that target:
  - `tools/vscode-amai-bridge/package.json` now uses a publish-safe PNG marketplace icon, public repository/homepage/bugs metadata and an explicit `files` allowlist;
  - new wrappers `./scripts/package_vscode_amai_bridge.sh` and `./scripts/publish_vscode_amai_bridge.sh` materialize a VSIX build path plus fail-closed target-specific publish path for `marketplace` and `openvsx`;
  - new proofs `./scripts/proof_vscode_amai_bridge_package.sh` and `./scripts/proof_vscode_amai_bridge_publish_fail_closed.sh` prove successful VSIX packaging and explicit token-required failure instead of silent publish drift.
- exact remaining blocker for searchable Extensions install is now narrower than before:
  - code/package contour is materialized;
  - but actual remote publish still needs registry credentials (`VSCE_PAT` / `MARKETPLACE_TOKEN` or `OVSX_PAT` / `OPENVSX_TOKEN`);
  - packaging still warns about missing `LICENSE` file, so legal/distribution hygiene is not fully closed yet even though VSIX build already succeeds.
- fresh OpenVSX publication probe 2026-05-09 narrowed the blocker further:
  - one-time `OVSX_PAT` was sufficient to create namespace `amai`;
  - repeat `openvsx` publish now no longer fails on token or unknown publisher;
  - the exact remaining OpenVSX blocker is now only `This extension cannot be accepted because it has no license.`
- user licensing decision is now explicit and materialized:
  - project/public extension contour selects `PolyForm Noncommercial 1.0.0`, so Amai stays source-available but forbidden for commercial use;
  - root [LICENSE](../LICENSE) now contains the full `PolyForm Noncommercial 1.0.0` text with project notice, and tools/vscode-amai-bridge/package.json now publishes `license = SEE LICENSE IN LICENSE` plus includes `LICENSE` in the VSIX allowlist;
  - next truthful gate is no longer `which license?`, but whether `vsce/ovsx` accept this materialized non-commercial license and whether searchable `OpenVSX` publish now passes.
- truthful state after this probe:
  - GitHub/public package contour is no longer the blocker;
  - OpenVSX namespace provisioning is no longer the blocker;
  - searchable install through extension registries is now blocked only by missing project license selection/materialization, and Marketplace still remains a separate registry contour.

## Fresh update 2026-06-02 — bounded graph-first startup/runtime parity fix

- закрыт узкий startup/runtime artifact parity defect в graph-first task restore surface:
  - `project_task_tree` и `project_task_ledger` уже приходили в `chat_start_restore` как compact
    summary-projections;
  - `build_startup_runtime_state_artifact` повторно прогонял их через startup compact helpers;
  - повторная компактизация считала отсутствующие `nodes / edges / entries` как пустые массивы и
    превращала валидные counts в ложные `nodes_total = 0`, `entries_count = 0`,
    `full_shape_preserved_in_working_state_restore = false`;
  - [src/continuity.rs](../src/continuity.rs) теперь делает `compact_project_task_tree_for_startup`
    и `compact_project_task_ledger_for_startup` idempotent для уже compacted `summary_only`
    inputs: preserved counts/flags не пересчитываются в нули.
- добавлен targeted regression:
  - `compact_project_task_surfaces_preserve_already_compacted_counts`.
- fresh local verification после фикса:
  - `cargo test --quiet compact_project_task_surfaces_preserve_already_compacted_counts`;
  - `cargo test --quiet compact_compact_chat_chat_start_restore_keeps_multi_line_obligations`;
  - `cargo test --quiet startup_runtime_state_artifact`;
  - `cargo test --quiet continuity_startup_summary_fallback_gate`;
  - `./scripts/continuity_startup.sh --repo-root "$(pwd)" --namespace continuity --json`;
  - `./scripts/continuity_startup_state.sh --repo-root "$(pwd)" --json`;
  - `./scripts/proof_startup_runtime_state_fail_closed.sh`;
  - `./scripts/proof_mcp_continuity_startup_stale_success_reconcile.sh`;
  - `./scripts/proof_execctl_pending_return.sh`;
  - `./scripts/proof_execctl_restore_stress.sh`;
  - `./scripts/proof_startup_redirect_freshness.sh`;
  - `./scripts/proof_workspace_restore_pack_hardening.sh`.
- live startup-state after the fix now reports the Amai runtime artifact task projection as:
  - `project_task_tree.nodes_total = 1`;
  - `project_task_tree.edges_total = 1`;
  - `project_task_ledger.entries_count = 256`;
  - `project_task_ledger.historical_handoffs_count = 255`;
  - `full_shape_preserved_in_working_state_restore = true`;
  - `startup_runtime_state.status = ok`.
- this update is deliberately bounded:
  - it proves startup/runtime artifact and fallback CLI no longer corrupt compact task tree/ledger
    counts during projection;
  - it does not prove full graph-first restore from canonical `ami.task_nodes / ami.task_events`;
  - current restore still contains a projection/ExecCtl baseline and must not be described as the
    complete `AMAI_TASK_TREE_PLAN.md` graph-first implementation.
- not counted as evidence for this bounded fix:
  - `./scripts/proof_art_continuity_startup.sh` remains environment-blocked because the old Art source
    checkout and `scripts/tools/amai_art_project_bootstrap.py` helper are absent. The unsafe
    `/home/art/Art -> /home/art/Archives/VPN/chimera-pq` symlink was removed on 2026-10-24; the
    Art project registration/history remains, but its code-index root is intentionally unavailable.
    Do not recreate the symlink or create a Chimera staging copy until work on that project is
    explicitly requested.

## Fresh update 2026-06-03 — graph-first startup/restore projection fail-closed shadow path

- `working_state` startup/restore path now materializes a bounded graph-first read-model over
  canonical `ami.task_nodes / ami.task_events`, but only as a shadow/projection surface:
  - source-of-truth remains ExecCtl lease/ledger plus canonical SQL tables;
  - projection metadata now explicitly carries `projection_kind`,
    `projection_source`, `source_truth_tables`, `validation_state` and `truth_claim=false`;
  - compact startup/MCP surfaces preserve these projection/fallback fields instead of silently
    dropping them.
- live control promotion is now fail-closed instead of optimistic:
  - active node must be graph-native (`root / workline / child / proposal`), not legacy
    `historical`;
  - any detected `hot_historical_sql_nodes_count > 0` blocks promotion;
  - truncated preview (`sql_nodes_total > records_preview_count`) blocks promotion;
  - projected control surface must be invariant-equal to current ExecCtl control on
    `active_source_event_id / required_return_task / pending_return_count /
    execctl_resume_state / startup_next_action_kind`, otherwise startup falls back to ExecCtl.
- cached restore snapshots no longer skip this logic:
  - `load_recent_restore_bundle_without_live_guard` now reapplies active lease, graph projection,
    restore execution card and workspace restore pack even when reusing a fresh snapshot;
  - this closes the restart/reconnect defect where a recent cached snapshot could silently bypass
    the new projection/fallback overlay.
- fresh local/live proof on current `amai/continuity` data at that 2026-06-03 point showed the
  expected hostile result:
  - runtime artifact surfaces
    `continuity_startup_summary.task_graph_projection_validation.status = fallback_to_execctl_ledger`;
  - `projection_source = execctl_ledger_fallback`;
  - `truth_claim = false`;
  - current live fallback reason = `active_task_node_is_legacy_mirror_not_graph_native`;
  - live SQL counts inside the artifact currently show heavy legacy contamination
    (`hot_historical_sql_nodes_count = 2316`, `sql_nodes_total = 2328`, `sql_events_total = 2324`),
    so graph projection is correctly prevented from becoming startup control truth.
- new bounded proof contour materialized:
  - `./scripts/proof_graph_first_startup_restore_projection.sh`
  - it accepts either:
    - fail-closed fallback with explicit reason and preserved ExecCtl storage lane; or
    - clean validated projection with `control_invariant.status = passed`;
  - in both paths it requires `truth_claim = false`.
- targeted verification run for this slice:
  - `cargo fmt --check`
  - `cargo test --quiet task_graph_projection_`
  - `cargo test --quiet compact_project_task_surfaces_preserve_already_compacted_counts`
  - `cargo test --quiet continuity_startup_summary_surfaces_execctl_and_prompt_state`
  - `./scripts/proof_graph_first_startup_restore_projection.sh`
  - `./scripts/continuity_startup.sh --repo-root "$(pwd)" --namespace continuity --json`
  - `jq '.continuity_startup_summary.task_graph_projection_validation' .amai/continuity/project-chat-startup-state.json`
- truthful boundary after this update:
  - this is not full graph-first startup/restore truth promotion;
  - it is a bounded fail-closed projection lane with live hostile-data detection and explicit
    fallback evidence;
  - any future claim that startup already runs from graph truth must first remove legacy mirror
    contamination and keep the new control invariants green.

## Fresh refresh 2026-06-05 — current amai/continuity line now validates graph-first startup projection

- the 2026-06-03 hostile fallback snapshot above is no longer the current live truth for
  `amai/continuity`:
  - `continuity_startup_summary.task_graph_projection_validation.status = valid`;
  - `projection_source = graph_first_sql_validated`;
  - `truth_claim = false`;
  - `control_invariant.status = passed`.
- current live SQL state now shows reconciled legacy debt excluded from the bounded startup
  projection instead of still surfacing as hot historical contamination:
  - `sql_nodes_total = 16`, `sql_events_total = 14`;
  - `all_sql_nodes_total = 2412`, `all_sql_events_total = 4804`;
  - `projection_excluded_sql_nodes_count = 2396`,
    `deprecated_sql_nodes_count = 2396`,
    `hot_historical_sql_nodes_count = 0`.
- the startup artifact now surfaces those exclusion counters directly inside
  `continuity_startup_summary.task_graph_projection_validation`, so operator truth no longer
  requires a separate ad hoc SQL query just to see how much deprecated debt was filtered out.
- startup-facing compact summaries now carry the same truth in a short operator form:
  - `project_task_tree_summary` and `project_task_ledger_summary` append
    `excluded_legacy(...)` on the validated graph-first path when deprecated/quarantined debt was
    filtered out of projection truth.
- compact preview pressure remains visible but does not block the validated path by itself:
  - current runtime artifact still carries
    `warnings.projection_preview_limited = true` and `open_preview_limited = true`;
  - this is now a truthful compact-preview warning, not proof of truncated SQL projection, because
    the full validated SQL set is already materialized and the control invariant still passes.
- fresh verification for this state:
  - `cargo test --quiet task_graph_projection_promotes_current_legacy_mirror_to_workline`;
  - `cargo test --quiet task_graph_projection_ignores_excluded_legacy_historical_debt_after_reconcile`;
  - `cargo test --quiet task_graph_projection_keeps_validated_state_when_only_compact_preview_is_limited`;
  - `cargo test --quiet project_task_projection_summaries_surface_excluded_legacy_debt`;
  - `./scripts/proof_graph_first_startup_restore_projection.sh`;
  - `./scripts/continuity_startup.sh --repo-root "$(pwd)" --namespace continuity --json`;
  - live SQL counts read directly from `ami.task_nodes` / `ami.task_events` for `amai/continuity`.
- truthful boundary after this refresh:
  - this is still not full graph-truth promotion, because startup keeps `truth_claim = false` and
    remains a bounded validated projection over canonical SQL plus ExecCtl control invariants;
  - however, the current repo-local continuity line is no longer blocked by legacy hot historical
    debt and no longer truthfully belongs in the old fallback-only snapshot.

## Fresh update 2026-06-03 — continuity ownership fail-closed hardening

- tightened continuity ownership law beyond the initial live-lease write guard:
  - `capture_handoff_payload` now acquires the same ExecCtl scope advisory lock before touching
    `state/continuity-imports/*/live-handoff.md` or writing working-state side effects, so a stale
    writer cannot win by landing the file write before the ownership check;
  - direct `continuity handoff` now also fail-closes when the live lease is already gone but the
    latest restore for the same handoff path still proves foreign or missing thread ownership;
  - `refresh_same_thread_execctl_active_lease_for_startup` no longer rebinds threadless/ambiguous
    leases, it now refuses source-event drift instead of silently swapping the active line, and it
    now overlays the current live lease back into the returned restore bundle instead of leaving a
    stale startup surface after a fail-closed decision;
  - `maintain_same_thread_execctl_active_lease_for_guard` now follows the same source-event /
    ownership rules, runs under the same advisory-lock contour, and no longer turns threadless
    leases into foreign live ownership through the background guard path;
  - `collect_live_current_session_budget_guard` no longer treats restore-carried `thread_id` as
    live proof or safe shortcut for current-session reuse unless the restore already passes fresh
    lease-bound validation.
- hostile proof contour is now materialized as a real closure lane instead of a local ad hoc check:
  - [scripts/proof_continuity_threadless_handoff_fail_closed.sh](../scripts/proof_continuity_threadless_handoff_fail_closed.sh)
    now rebuilds the current release binary, uses `mktemp`-scoped evidence files, proves blocked
    foreign overwrite of a threadless shared line, and proves that foreign `continuity startup`
    still leaves the lease threadless instead of rebinding it;
  - [scripts/proof_before_report.sh](../scripts/proof_before_report.sh) now includes targeted Rust
    ownership/startup guards, [scripts/proof_startup_redirect_freshness.sh](../scripts/proof_startup_redirect_freshness.sh),
    [scripts/proof_graph_first_startup_restore_projection.sh](../scripts/proof_graph_first_startup_restore_projection.sh),
    and this shell hostile proof as a required non-regression part of the final report gate.
- targeted verification for this corrective pass:
  - `cargo test --quiet foreign_thread`
  - `cargo test --quiet startup_refresh_`
  - `cargo test --quiet guard_maintenance_`
  - `cargo test --quiet startup_refresh_reloads_live_source_event_after_scope_lock_wait`
  - `cargo test --quiet guard_maintenance_reloads_live_owner_after_scope_lock_wait`
  - `cargo test --quiet restore_context_thread_id_hint_accepts_fresh_lease_bound_restore`
  - `cargo test --quiet restore_context_thread_id_hint_rejects_unbound_restore_thread_id`
  - `./scripts/proof_continuity_threadless_handoff_fail_closed.sh`
- truthful boundary after this update:
  - this slice closes foreign-thread / threadless ambiguity across write, startup and guard paths;
  - same-thread same-scope competing handoff now fails closed unless the caller sets `promote_active_workline`;
  - it still does not materialize a separate non-promoting same-scope side/private lane;
  - side-agent/private work on the same thread still requires a distinct `AMAI_AGENT_SCOPE`.

## Что агент должен делать прямо сейчас

Если агент подключился сегодня, ему не надо перечитывать всё подряд, чтобы понять общий статус.

Он должен:
1. Прочитать этот файл.
2. Увидеть:
   - что baseline уже есть;
   - что Stage 1-9 закрыты;
   - что Stage 10 снова fresh-green после clean rerun `proof_mcp_task_matrix.sh` и `proof_observability.sh`;
   - что работать дальше надо по лестнице, а не по самой заметной user-facing поверхности.
3. Сначала определить, к какому уровню относится текущая workline:
   - foundation truth / memory / continuity / task / restore;
   - delivery / startup / reconnect / clean work surface;
   - proof/scientific overlay;
   - surface/dashboard wording.
4. Если работа не упирается в уже изменённый нижний слой или в явную truth-путаницу, нельзя
   начинать с surface/dashboard линии.
5. После этого открывать:
   - `docs/AMAI_GLOBAL_MEMORY_ROADMAP.md` как canonical Stage-лестницу;
   - `docs/IMPLEMENTATION_GATES.md` как proof/gate contract;
   - `docs/AMAI_TASK_TREE_PLAN.md`, если работа про task/commitment/restore foundation;
   - `docs/AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md` только если workline действительно дошла до
     overlay-слоя.

Простое правило:
- queue-first discipline остаётся обязательной внутри scientific contour;
- но scientific contour не имеет права вытеснять foundation-first порядок всего проекта;
- dashboard/surface работа не должна снова становиться отдельной бесконечной линией, пока не
  изменился нижний слой или не найдено явное искажение истины.

## Обязательный закон обновления этого файла

После каждого значимого шага этот файл обязан обновляться.

Минимум что надо обновить:
- `Что уже точно сделано`;
- `Что сейчас в работе`;
- `Что ещё не materialized`;
- `Ближайший следующий этап`;
- `Фундаментальные blocker-ы`, если они появились или исчезли.

И ещё 2 обязательных действия рядом:
- записать новый `continuity handoff`;
- обновить профильный документ, если изменился не только статус, но и сам контракт.

Если меняется сама каноническая лестница реализации или разрешённый порядок workline-ов, рядом
обязательно обновить и pointer-only ссылки на неё в:
- `README.md`;
- `docs/AGENT_START_HERE.md`;
- `docs/AMAI_SYSTEM_OVERVIEW.md`.

Это нужно затем, чтобы верхние входные документы не превращались в тихо устаревшие вторичные
описания порядка работ.

Простое правило:
- если этот файл не обновлён, агент снова будет вынужден “вычислять статус проекта” по косвенным признакам;
- это считается ошибкой внедрения, а не нормой.

## Core memory access and write-atomicity remediation (2026-10-22; active)

- Implemented a shared principal-aware admission predicate for lexical memory-card search, Qdrant candidate revalidation, and temporal context-pack memory search. Admission fails closed for missing/inactive principals, inconsistent scope metadata, unknown sensitivity, missing clearance, wrong owner/team, invalid cross-project relation/import packet, or absent role/team-aware read grant.
- Added MCP client principal registration from `config/client_targets.toml`, write admission for MCP `remember`, and owner/`can_delete` checks for `forget`.
- Made memory-item raw-event, item, provenance, and outbox writes atomic in one transaction. Auto-extract now preserves the source policy envelope and merges computed policy metadata without discarding pre-existing Stage 2 fields.
- Isolated verification has covered auto-extract across 51 pending scopes, rollback on an invalid memory-item insert, memory-card read admission, and MCP config rendering. Final regression/proof exit statuses and the maintainability gate remain part of the active workline; do not treat this section as a completion declaration.
- Follow-up hardening: auto-extract eligibility also excludes superseded/retracted, untrusted/disputed, and archived/deleted raw events. Before writing, the source-policy envelope is checked against the actual owner ID, identity key, truth/trust/verification/lifecycle states, artifact refs, and message refs.
- Memory-card recall also compares any preserved `auto_extract_source_policy`: effective sensitivity cannot be lower than source sensitivity, and source visibility cannot be widened without a verified, source/target-matched import packet.
- MCP `amai_memory_forget` and the local compatibility bridge `memory forget <memory-card-id>` now share `forget_memory_card_with_admission`: registered principal, exact project/namespace binding, read admission, ownership or most-specific `can_delete`, and audited `retracted/inactive` transition. The final SQL statement rechecks policy and active state under a row lock and writes the card transition plus audit row atomically; repeated/denied attempts do not mutate the card. The bridge delegates to `amai memory forget-card`; the CLI principal code and display name are sourced from `config/client_targets.toml` and are never caller-supplied.
- Principal hardening now validates the canonical registry before any database lookup, rejects pre-existing but unregistered agents, rejects registered codes bound to another workspace, and constrains principal codes to lowercase ASCII letters, digits, `-`, and `_`.
- Auto-extract discovery and execution both exclude superseded/conflicted/retracted/archived/quarantined truth, disputed/quarantined trust, rejected/disputed/deprecated/quarantined verification, archived/deprecated/quarantined lifecycle, and quarantine visibility. Isolated coverage adds six terminal/untrusted fixtures and proves none become active memory items.
- A failure-injection regression now raises during outbox insertion after raw event, item, and provenance writes have begun; the test proves the single transaction leaves zero raw events, memory items, provenance rows, or outbox rows.
- Remote onboarding proof exposed an OpenClaw CLI `mcp unset` rejection when a valid targeted removal shrank the config file. Amai now uses the targeted file-level removal fallback only for the explicit `Config write rejected ... size-drop` error; `./scripts/proof_remote_onboarding.sh` passes with the fallback, while unrelated CLI errors remain fail-closed.
- `scope_identity_surface_guard.sh` now honors an injected `AMI_POSTGRES_DSN` before falling back to `.env`, so isolated proof runs inspect `amai_test` rather than the operator's configured database. Its direct-insert scan ignores Rust `#[cfg(test)]` fixtures and explicitly designated proof fixtures, while still rejecting production direct writes. `./scripts/proof_scope_identity_control_plane.sh` passes.
- `proof_shared_private_memory_manual_acceptance.sh` now allocates unique temporary project roots outside the repository's canonical project paths; this prevents stale `amai_test` project registrations from aliasing a later run. The manual acceptance proof passes.
- Current verification evidence: `cargo fmt --all --check`, `cargo check --locked --all-targets`, and `git diff --check` pass; isolated tests pass for MCP principal validation/registry binding, principal-aware memory read/write/delete admission, auto-extract across 51 eligible scopes plus six excluded terminal/untrusted scopes, raw/item/provenance/outbox rollback, and the OpenClaw size-drop fallback. `proof_remote_ssh_config.sh`, `proof_remote_onboarding.sh`, `proof_shared_private_memory_manual_acceptance.sh`, and `proof_scope_identity_control_plane.sh` pass.
- CLI forget adds `amai-cli-v1` provisioning through the canonical `[memory_principals]` registry and keeps its display label in a separate `[memory_principal_display_names]` table so bootstrap validation cannot mistake labels for principal codes. Isolated integration coverage proves an owned card is retracted/audited exactly once, a repeated forget is denied without a second audit transition, a wrong-project request is denied without mutation, another agent's card remains active without a grant, a more-specific deny beats a broad allow, an explicit most-specific grant authorizes forget, and MCP uses the same atomic audit path.
- Access-policy hardening now checks the active state of role/team bindings for read, write, and delete policy selection; `team_shared` admission requires an active caller team. Targeted integration tests prove disabled role/team-bound cross-project read/write grants and disabled role/team-bound delete grants fail closed.
- MCP task-matrix regression guard now treats `observed` exact same-meter and `preliminary` measured token pairs as valid even when the quality-gated counted-event lane is empty, while checking headline/projection count alignment and requiring a real pair for non-missing statuses. This fixes a stale proof assumption exposed during the integration run; it does not relax the runtime token-report contract.
- Verification 2026-10-22: `scripts/proof_memory_bridge_forget.sh` passed with a hostile `AMAI_AGENT_CODE` override; the latest full isolated suite before the task-matrix retry addition passed 1,735 main tests + 244 bootstrap tests + 14 compatibility bridge tests; targeted active-role/team read/write and forget integration tests passed. `cargo fmt --all --check` and `git diff --check` passed. A subsequent all-target build is currently blocked by a concurrent mainline edit in `src/postgres.rs:95`, which calls the still-private `postgres_bootstrap_runtime::memory_item_freshness_schema_is_current` at `src/postgres/postgres_bootstrap_runtime.rs:272`; I have not edited those mainline-owned files. The latest `proof_mcp_task_matrix.sh` rerun observed one `postgres.deadlocks_delta` critical and failed closed; the immediate follow-up snapshot was green. A bounded retry was added only for that sole critical metric, and the three DB-mutating proof scripts now share the `test_isolated.sh` lock, but these newest harness changes still need re-verification after the concurrent compile blocker is resolved. `proof_observability.sh` passed before the latest lock-wrapper change and must be rerun. The formal report gate remains blocked by the active mainline return task and absent six-role decisions/signoff tuple; do not impersonate a thread or fabricate signatures.
- Cross-project recall now fails closed when a card lacks source-project binding, unless a verified import packet supplies the source/target binding. The source project can be recovered from the preserved auto-extract policy envelope.
- Source-scope comparison now permits legitimate narrowing (for example, project-shared source memory reduced to owner-private) while denying audience expansion; imported-scope changes still require a verified packet.

## Client continuity hardening follow-up (2026-10-22; implementation advanced, certification pending)

- Codex target resolution now treats `CODEX_HOME` as a directory, rejects relative/non-directory overrides, and has a manifest-configured Snap fallback that requires both a `current` symlink and an executable launcher. This improves path resolution only; it is not evidence of automatic Codex session startup.
- OpenCode's workspace plugin is now guarded by explicit ownership markers and a SHA-256 integrity check. An unowned, malformed, duplicated, or edited plugin fails closed and is preserved. Install/remove paths use the target workspace separately from the Amai helper checkout.
- Kimi Code now installs a project-neutral SessionStart dispatcher. It selects the nearest `.kimi-code` or Git boundary, checks for the Amai MCP server before starting continuity, preserves the exact session ID, and atomically merges its managed hook block into `config.toml`. Ambiguous marker states are rejected without rewriting the config.
- MCP config file writes now use same-directory temporary files, sync and atomic rename, preserving existing permissions and symbolic links. `bootstrap onboarding --client-only` is available for isolated client-artifact proofs so they do not install host stack autostart or the memory bridge.
- Proof harnesses for OpenCode and Kimi now use a temporary workspace and temporary install-state/config paths. They passed on 2026-10-22: `proof_client_auto_startup_opencode.sh` and `proof_client_auto_startup_kimi_code.sh`. These are synthetic integration/hook proofs, not real-client sessions; OpenCode and Kimi remain Tier-2 until live sessions independently trigger startup.
- Full isolated suite: `scripts/test_isolated.sh --bin amai` passed 1,740 tests, 0 failed. `mcp::tests::atomic_config_write_preserves_symlink_and_existing_permissions` passed. A non-isolated parallel `cargo test --bin amai` had 101 failures due missing environment setup and concurrent/shared DB state; do not use that run as the acceptance result.
- Continue and Cline remain covered by config/lifecycle regression tests, but neither has been promoted based on instruction files. Codex, Continue, and Cline real-session startup is still unverified; Tier-1 must not be claimed until the actual clients demonstrate startup without a synthetic hook invocation.
- Remaining blockers: six-role review/signoff has not been obtained; real-client session evidence for all five clients is incomplete; final status/report guards must be rerun after the last meaningful worktree change. Keep all unverified behavior Tier-2 and do not claim project completion.
- Final verification follow-up 2026-10-22: `cargo check --locked --all-targets` passed; `git diff --check` and shell syntax checks passed; `maintainability_stage_close_guard.sh --json` and `implementation_status_sync_guard.sh --json` passed after refreshing the gate trace. `proof_before_report.sh` and `proof_workflow_before_report.sh` remain blocked because `.amai/continuity/specialist-team-signoff-input.json` is absent. No signoff artifact was fabricated; final reporting/stage closure remains blocked until the required real six-role decisions/signoff are supplied.


## Graph-first Restore Authority & Evidence Dependency Graph (2026-10-23; active workline)

Owner-directed objective recorded in the Amai workbench task graph:
Graph-first Restore Authority & Evidence Dependency Graph. This is an implementation extension
over the already closed Stage 3 baseline, not a reopening of the Stage 3 checkbox and not a claim
that graph projection is now authoritative.

### Materialized in this slice

- Added canonical ami.task_node_edges for typed, directed task dependencies. Both endpoints
  are constrained to the exact same workspace/project/namespace by composite foreign keys.
- Added append-only ami.task_node_edge_events with scoped foreign key, lifecycle state/trust
  before/after fields, evidence/provenance envelope, uniqueness for event identity, and database
  triggers rejecting UPDATE/DELETE.
- Added fail-closed bootstrap-currentness checks for the edge/event tables, indexes, scope
  constraints, append-only triggers and dependency-cycle trigger. Existing databases must
  re-run bootstrap when this schema contract is absent or incomplete.
- Added create/get/list and compare-and-set transition paths for task-node edges. Lifecycle
  transitions require expected prior edge/trust state and append their audit event atomically.
- Added a database-level cycle guard for depends_on, blocks, and continues. It serializes
  topology writes per project/namespace with an advisory transaction lock and rejects directed
  cycles even when callers bypass the Rust API.
- Added immutable, versioned ami.evidence_nodes for memory items, memory provenance records,
  code documents, and code symbols. Revisions derive from canonical source fields and code hashes;
  live views classify references as current, stale, missing, expired, or quarantined.
- Added ami.task_evidence_edges with exact-scope composite foreign keys, captured source revision,
  relation/trust/lifecycle fields, and append-only ami.task_evidence_edge_events. Source rows are
  locked during capture/link and the database rejects a link if the canonical revision changed
  while the write waited. Direct edge state/trust updates are audited by a database trigger.
- Evidence materialization is automatic on canonical memory/provenance/code writes and task-node
  binding changes. Existing sources are backfilled once during schema bootstrap; code-index refresh
  captures new document/symbol revisions, auto-links them by exact artifact/event references, and
  audits old stale links. No user-facing evidence CRUD command is required.
- Extended the bounded startup/restore shadow projection to include a synthetic projection root,
  actual visible parent/pending-return edges, persisted typed edges, dangling-edge avoidance,
  explicit preview limits, and separate synthetic-node accounting. The projection still declares
  truth_claim = false; ExecCtl remains the control authority until a later measured promotion gate.

### Fresh local verification (2026-10-23)

- Latest scripts/test_isolated.sh after unattended-runtime audit: incomplete or failed; 0 failed test(s), 0 result summary/summaries. Inspect /tmp/amai-final-full-suite-verified.log before release.
  target 0, compatibility CLI 14 passed; no failures.
- scripts/test_isolated.sh --bin amai task_node_edge -- --nocapture: all 3 targeted task-edge tests
  pass, including scope FK rejection, idempotent create/audit, lifecycle transition audit, and cycle rejection.
- scripts/test_isolated.sh --bin amai evidence_graph -- --nocapture: evidence graph integration passes
  for memory item, provenance, code document and symbol references. Ordinary canonical inserts/updates
  create revisioned evidence automatically; task binding updates and shared artifact refs automatically
  create proposed links; memory updates refresh dependent provenance; code-index refreshes create new
  document/symbol revisions. Source mutation marks prior links stale, stale events are appended
  automatically, current-only reads exclude stale links, and cross-namespace capture/link attempts fail closed.
- The deterministic concurrency fixture holds an uncommitted source update, observes the competing
  link blocked on a database row lock, commits the new revision, and proves the old-revision link is
  rejected. Database-triggered lifecycle updates also produce audit rows. Scope cleanup remains possible
  through FK cascades while direct evidence/audit mutation stays append-only.
- Restore now automatically reads a bounded evidence-edge preview for visible task nodes, attaches only
  current refs as usable context, exposes stale refs as diagnostic-only, and falls back to ExecCtl if
  evidence read fails. The restore attachment unit test passes.
- scripts/proof_isolated.sh ./scripts/proof_graph_first_startup_restore_projection.sh: pass.
- cargo check --all-targets, cargo build --bin amai, cargo fmt --all --check, and git diff --check:
  pass. Two pre-existing dead-code warnings remain.
- scripts/proof_before_report.sh remains blocked because
  .amai/continuity/specialist-team-signoff-input.json is absent. No signoff was fabricated and no
  roadmap checkbox was closed.
- scripts/proof_before_report.sh remains blocked because
  .amai/continuity/specialist-team-signoff-input.json is absent. No signoff was fabricated and
  no roadmap checkbox was closed.

### Remaining work before any authority promotion

- A bounded, cycle-safe dependency traversal/read API is materialized in Rust and CLI:
  memory traverse-task-node-dependencies accepts explicit start nodes, depth/node/edge budgets,
  returns only edges whose endpoints are present, and reports truncation plus an omitted-edge lower
  bound. The API rejects start nodes outside the exact project/namespace.
- Task-to-evidence links now target immutable revisioned nodes for memory items, memory provenance,
  code documents, and code symbols. Reads surface live freshness state; source-row locks and a
  trigger fail closed if the referenced revision changes concurrently. Stale detections are audited
  idempotently and lifecycle updates append audit events.
- Remaining evidence work: add broader stress/concurrency coverage for concurrent code-index refresh,
  evidence deletion/quarantine and temporal expiry; integrate memory/code evidence refs into restore
  execution cards and retrieval explainability; prove ACL/principal admission for evidence graph CLI
  and MCP paths; and rerun the full isolated/non-regression proof bundle. Code-index source-revision,
  chunk-bound, scope-hydration, cache-consistency and publication checks are specified in
  [Code indexing and revision-safe publication](IMPLEMENTATION_GATES.md#code-indexing-and-revision-safe-publication);
  this refines the existing workline and does not create a parallel indexing task or roadmap.
- Prove concurrent edge-transition races, stale expected-state rejection, append-only audit
  behavior, cycle guard behavior under concurrent writers, project/namespace isolation, and
  fallback behavior when edge schema/read/projection is unavailable.
- Compare graph restore and ExecCtl control invariants on hostile and representative fixtures;
  only consider a separately gated promotion if full node/edge coverage and non-regression proofs
  pass. Keep truth_claim = false until that gate exists and is green.


- **Qdrant point-ID stage-1 migration note (2026-11-07):** the global unique index upgrade now retains the legacy alias-scoped unique index while the global index is built concurrently and structurally validated, then retires the old index. A failed/racing build leaves the legacy guard intact. Isolated PostgreSQL 16 regression asserts that sequence; latest complete proof artifact is `target/qdrant-point-id-proof/20261107T080835011744990/` (9/9 integration tests PASS; synthetic 60s/10k soak 166.64 ops/s, 0 rejects, p50/p95/p99/max 3,712/6,758/11,368/19,776 µs). Stage 1 remains IN_PROGRESS: read-only live inventory shows active maintenance code-index daemon and observe daemon still run the 00:30 legacy binary without InsertOnly/global reservation/vector-owner safety markers. No release, symlink switch, production DB/Qdrant query, or service restart was performed. The deployment verifier and release gate are prepared but syntax-checked only.


### Qdrant point-ID Stage 1 — latest source-bound verification (2026-11-07)

The latest complete isolated PG16/Qdrant 1.17 proof is `target/qdrant-point-id-proof/20261107T084644827163505/` (12/12 integration filters PASS). Follow-up hardening pins the configured physical collection across code writes, all prune/compensation branches, durable cleanup replay and semantic retrieval; unexpected cleanup-marker aliases are retained without Qdrant mutation, and semantic retrieval falls back lexically on alias mismatch. Memory vector write/search/delete paths also pin the configured memory collection and use InsertOnly exact payload/vector fingerprint verification. The proof manifest now binds the artifact to aggregate source SHA-256 and git head; the deployment verifier checks those against release `VERSION` and checks binary safety markers.

Synthetic isolated workload: burst and distinct open-loop through 4096 virtual clients, 16-key Zipf hot-key profile through 4096, and 60-second/10,000-operation paced soak with 0 rejects at 166.52 ops/s; soak p50/p95/p99/max 13,327/24,184/28,967/46,045 µs, max active reservations 8 under cap 32. Docker stats/diagnostics, image digests, host/toolchain/source fingerprints and raw per-profile latency samples are retained; both disposable containers had `OOMKilled=false` and `RestartCount=0`. These are synthetic local measurements, not production capacity or approved code-index SLO. Offline locked all-target check, local indexer allowlist, rustfmt, shell syntax and diff checks pass. A separate release candidate passed seven binary marker checks and MCP initialize/tools/list (17 expected tools), but it was not installed or activated.

**Stage 1 remains IN_PROGRESS / deployment acceptance BLOCKED.** Read-only process verification still finds observe PID 1128081 and maintenance PID 1132362 on legacy binary SHA-256 `b51ee3f63cd2402b2a33a38ca849127fed5d640282b96858e2ffb074812f6be4`, which lacks InsertOnly, vector fingerprint, majority-WCF and PG reservation markers/provenance. Production alias→physical mapping and replication/WCF were not queried; full external writer/DB authority inventory and multi-node partition proof remain outstanding. No production DB/Qdrant access, release, symlink switch or service restart occurred. See `notes/QDRANT_POINT_IDENTITY_AUDIT_2026-11-07.md` and `notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md`.


### Stage 1 Qdrant identity — final alias-remap proof rerun (2026-11-07)

After adding a direct race test that remaps a code alias between resolution and write, the writer was verified to stay pinned to the original physical collection while new operations fail closed on the changed binding. The cancellation test fake endpoint was corrected to accept multiple TCP connections, as the hardened InsertOnly/version/collection-consistency path may create more than one. Final isolated proof artifact: `target/qdrant-point-id-proof/20261107T085423706746866/`, 12/12 PG16/Qdrant 1.17 test filters PASS; manifest source-tree SHA-256 `a4533c10b8599ba297bb3079b14d36c93e14f6382e4e92937ba59a80183e0158` matches the current source tree and `git_head=50ef0d7cb`. 60-second/10,000-operation soak: 166.57 ops/s, 0 rejects, p50/p95/p99/max 14,371/24,358/29,798/56,173 µs, peak 11 active reservations under cap 32. 4096-client burst/open-loop and 16-key Zipf profiles pass; ephemeral containers had no OOM/restarts and were removed.

**Stage 1 remains IN_PROGRESS / deployment acceptance BLOCKED** because active observe/maintenance daemons still run the legacy binary; live alias/WCF topology and multi-node partition behavior are not proven. No production DB/Qdrant query, release, symlink switch or service restart was performed.


The final optimized release candidate was rebuilt after the alias-remap/cancellation proof changes: `target/release/amai`, SHA-256 `bdfb22e3f7a7c741989cfe7423f96ea4b65f2fe1c559bea920a1faa29f772c60`; all 14 identity/deployment marker checks and the exact 17-tool MCP initialize/list probe passed. It remains a local candidate, not deployed or activated.


### Qdrant point-ID Stage 1 — final pre-deployment evidence (2026-11-07)

- **2026-11-08 live network recheck supersedes older statements below that private isolation was not deployed:** `scripts/verify_qdrant_unauthenticated_runtime.sh` PASS. Production Qdrant v1.17.0 is attached only to `agent-memory-index_qdrant_private`, network inspection lists only `ami-qdrant`, REST/gRPC host bindings are loopback-only at 127.0.0.1:56333/56334, container restart count is zero. Prometheus is currently stopped. Qdrant API authentication remains intentionally disabled (`AMI_REQUIRE_QDRANT_API_KEY=0`); no live auth/network/service mutation occurred. The live private-network isolation gate is therefore PASS; coordinated auth activation and deployed binary/writer proof remain pending.
- Full source-bound proof `target/qdrant-point-id-proof/20261107T091847523788073/`: 12 isolated PostgreSQL 16/Qdrant 1.17 integration filters PASS and four three-peer RF3/WCF2 cluster phases PASS. Includes global uniqueness and online migration race, InsertOnly TOCTOU/vector fingerprint, PG advisory reservations, rollback/cancellation, real post-ack durable-marker replay, alias remap/pinning, memory/code separation, 2/3 quorum success, 1/3 fail-closed and replica recovery.
- InsertOnly writes use medium ordering plus majority WCF and exact quorum-read payload/vector fingerprint verification. Strong ordering was too restrictive for failover when the permanent shard leader is unavailable; the cluster proof confirms the medium/quorum contract under one-node loss.
- Synthetic local load: burst/open-loop/16-key Zipf through 4096 virtual clients; 60s/10,000-operation soak 10,000 successes, 0 rejects, 166.60 ops/s, p50/p95/p99/max 9,613/23,129/28,635/38,971 µs; DB/reservation cap 8, observed peak 7, Qdrant channel pool 3. These are not production capacity or an approved code-index SLO (`NOT_YET_BASELINED`).
- Production read-only audit: Qdrant v1.17.0 cluster disabled; `code_chunks_active -> code_chunks_v1`, `memory_cards_active -> memory_cards_v1`; both RF1/WCF1 and green. `ami.code_chunks`: 832,283 rows, 787,726 non-null point IDs, 44,557 null, 787,726 distinct non-null IDs; no duplicate non-null IDs. Qdrant code collection contains 787,744 points, an 18-point count delta left unreconciled. The only host-side Qdrant client sockets belong to maintenance PID 1132362; Chat2Agent bridge performs read-only alias/collection isolation checks, not Qdrant writes.
- Eight-role review: architect/data/adversarial/security/SRE PASS; performance REVIEW; maintainability PASS pending final gates; independent acceptance BLOCKED only on the owner-authorized limited rollout, production bootstrap confirmation of the global unique index, and post-restart verification of observe/maintenance binary SHA/source/proof provenance.
- Stage 1 remains `IN_PROGRESS` until the deployment verifier passes for both active daemons. Canonical full-system proof entrypoints remain disabled; rollout scope is explicitly local indexer unit tests plus isolated point-ID integration/cluster proof only.

- 2026-11-07 runtime re-audit (read-only; no production mutation): the latest isolated source-bound Qdrant point-ID proof is `target/qdrant-point-id-proof/20261107T120951865332693/` (source SHA256 `d2332a63fc8be5ee2d567c85102197c87b8b19f3819e46f4b300db354c8f3451`), with 14 isolated PG16/Qdrant 1.17 filters, four three-peer RF3/WCF2 phases, app-role drift proof, burst/open-loop/Zipf synthetic contours through 4096 virtual clients, and 60s/10k soak. Production catalog: `ami_admin` remains SUPERUSER/BYPASSRLS/CREATEDB/CREATEROLE/REPLICATION/INHERIT; `ami_indexer` is absent and the running maintenance process lacks dedicated writer DSN/password/user and strict-mode environment. `ami_app` currently has no elevated attributes including BYPASSRLS (the earlier BYPASSRLS observation is stale), but is still read-only and does not solve the writer authority issue. Runtime Qdrant remains only on `agent-memory-index_default`; REST/gRPC are loopback-published only, API authentication is unset. Static private-network Compose check passes; runtime check correctly blocks because private network has not been deployed. The running Amai release matches an older proof, not the latest source-bound revision; the strengthened read-only deployment verifier now detects this. No release, restart, DB mutation, Qdrant mutation, or container network change was performed. Stage 1 remains IN_PROGRESS.
- Dedicated `ami_indexer` role provisioning now repairs both directions of PostgreSQL role-membership drift: roles granted to the writer and grants of the writer to other roles. The isolated adversarial test injects both directions, reruns provisioning, asserts no `pg_auth_members` row references the writer, then proves the writer reservation/pointer operation succeeds. This is included in full proof `target/qdrant-point-id-proof/20261107T133517114962033/` (source SHA256 `b5b03ae95b61384f0d6db103b3049be1755afef2d52062bec6b0299eeca26e5d`).
- 2026-11-07 current source-bound Stage 1 proof: `target/qdrant-point-id-proof/20261107T133517114962033/` PASS (14 PG16/Qdrant 1.17 integration filters, four three-peer RF3/WCF2 fault/recovery phases, app-role drift subproof). Synthetic 60s/10k soak: 10,000/10,000 success, zero rejects, 166.63 ops/s, p50/p95/p99/max 4.271/6.139/7.631/11.788 ms; isolated synthetic only, not an indexer SLO.
- Qdrant API authentication is now opt-in and fully wired for gRPC, Amai REST compatibility/observe requests, and Prometheus metrics (Bearer token from a generated mode-0600 secret file). API proof `target/qdrant-api-key-proof/20261107T134331600445271/` PASS; authenticated Compose/network graph checks PASS with a disposable random key. Production remains unchanged: `AMI_REQUIRE_QDRANT_API_KEY=0`, no key was added to `.env`, no Qdrant network cutover or daemon restart.
- Runtime integration test env loader now excludes production writer DSN/user/password/strict-mode and Qdrant API key settings from `.env`; isolated tests use only their disposable credentials. This corrected a real test isolation leak that had caused one test to inherit the production `ami_indexer` DSN while targeting `amai_test`.
- `cargo check --all-targets --offline --locked`, `scripts/test_local_indexer_unit.sh`, rustfmt, shell syntax, `git diff --check` pass. Stage 1 remains `IN_PROGRESS` pending production rollout/deployed-daemon verification, final external writer/DB authority inventory and independent acceptance.
- 2026-11-07 22:35 MSK Stage 1 performance follow-up: the per-batch Qdrant live-version and collection-WCF probes now run concurrently while retaining fail-closed validation on every batch. A disposable Qdrant 1.17 component benchmark (50 warmups + 1,000 samples × 3 repeats; Qdrant constrained to 2 CPUs/1 GiB) reduced median preflight p50/p95/p99 from 547/618/676 µs sequential to 392/425/479 µs concurrent (−28.3%/−31.2%/−29.1%); max remains noisy and is not claimed improved. Four Qdrant 1.17 collision/concurrency/idempotency/cleanup integration filters pass; Qdrant unit subset 14 PASS. This measures only the two preflight RPCs, not end-to-end reservation/indexing latency. The canonical full proof now includes the component comparison. Fresh full PG/Qdrant proof and local indexer suite are temporarily blocked before tests by concurrent uncommitted compile errors in unrelated `observe` modules; `cargo check --bin amai-bootstrap`, its Qdrant tests, and isolated Qdrant integration tests pass. Stage 1 remains `IN_PROGRESS`; do not treat component microbenchmark as the indexer SLO or accept until exact-current-source full proof and production/independent gates pass.
- 2026-11-07 22:45 MSK Stage 1 write-path optimization: removed the redundant Qdrant pre-read of candidate IDs from production `upsert_document_points_staged`; atomic InsertOnly is the collision guard, and the existing quorum read-back still verifies full owner payload/vector fingerprint before PostgreSQL commit. The read-before-write helper remains test-only for adversarial two-writer race simulation. The existing-point refusal integration test now exercises InsertOnly directly. Five disposable Qdrant 1.17 integration filters PASS. Three resource-pinned full-path component repeats (25 warmups + 500 samples) show median p50/p95/p99/max 1,360/1,556/1,745/2,268 µs for legacy read-before-write+InsertOnly versus 1,086/1,218/1,397/1,856 µs for current InsertOnly+quorum-read (median p50/p95/p99 reductions 20.1%/21.7%/19.9%; max remains variable, including a 3.999 ms current-path outlier). Current Qdrant source SHA256 `b05443c36e6baa002445e3b317bacf15dd4f51af405feea40327f3b33587b1a8`; bootstrap binary check, Qdrant unit subset 14/14, Clippy exit 0 (32 repository warnings), rustfmt, proof shell syntax and diff checks pass. This is an isolated Qdrant-only microbenchmark, not the full PG+Qdrant soak or indexing SLO. Full combined proof remains blocked by unresolved compile errors in concurrently modified `observe` modules; no unrelated files or production services were modified.

### World-class indexer execution — Stage 2 filesystem and reconciliation hardening (2026-11-07)

- The external executor continues the indexer workline directly under the user's instruction; internal Amai team membership/identity is not a prerequisite. Tokenization remains outside this workline.
- Closed the identified parent-symlink escape in source reads and stale-path metadata probes with Linux `openat2` root-confined, no-symlink resolution. Added deterministic post-inventory parent-swap coverage and a concurrent 2,000-attempt parent-directory/symlink race test; successful reads can only return the in-root sentinel.
- Persisted queue snapshots now pass one strict validator both at indexer batch entry and at maintenance queue admission: canonical root, canonical relative paths, bounded inventory metadata, strict SHA-256, exact changed-path membership and deterministic size/path ordering. Explicit path-list inputs and DB-stored stale paths use the same canonical relative-path rule.
- Final reconciliation now re-traverses with the exact same `WalkBuilder` filters as snapshot creation, hashes every currently indexable source, rejects newly-created paths with typed `SourceInventoryChanged` (invalidating the stale manifest/cursor), and rejects changed revisions before stale deletion. Stale deletion rechecks liveness after durable cleanup intent and immediately before PostgreSQL deletion. A still-existing regular file remains conservatively preserved by the stale-delete guard; ignore-policy deletion semantics are not yet accepted.
- Maintenance queue-state and Qdrant orphan-cleanup marker reads now share a bounded regular-file reader opened relative to a pinned, no-symlink directory descriptor. Queue directory creation walks components with `openat2`/`mkdirat`, marker publication uses descriptor-relative `openat2` + `renameat` and fsync, replay enumerates through the pinned directory descriptor, and removal uses descriptor-relative `unlinkat`. Leaf/parent symlinks and FIFOs fail closed; regression coverage includes outside-sentinel parent swaps, queue-ancestor symlinks, marker symlinks, FIFO nonblocking behavior, and required 0700/0600 permissions.
- Cleanup marker admission now validates version, non-nil scope IDs, canonical relative path and v2 physical collection pin. Replay compares project/namespace codes and current document ownership/path with PostgreSQL before and inside the advisory lock; mismatched extant documents retain their marker and cannot trigger Qdrant pruning. Maintenance TOML config reads are now bounded and no-follow. Maintenance JSON state writes now create/open parent directories without symlink traversal, stream serialization to a descriptor-relative temporary file, fsync and atomically rename relative to the pinned parent descriptor; existing parent directory permissions are preserved, and new directory/file modes retain the prior 0777/0666 pre-umask behavior. Stale manifest/cursor invalidation now uses descriptor-relative no-follow unlink. The filesystem observer's per-file metadata fingerprinting uses one pinned root descriptor rather than path-based `fs::metadata`. Regression tests cover config symlink/size attacks, state-write redirection/sentinel preservation, invalid descriptor-relative leaf names, an adversarial parent-directory swap during atomic publication, and preservation of the previous umask-derived file/directory modes. The ignored disposable DB/Qdrant replay test now includes a moved-document identity fault phase; it compiles but has not run on this host because no isolated local DB/Qdrant endpoints or test-only env are present.
- Stage 5 memory progress (partial): fallback chunking now uses a bounded sliding segment window instead of retaining one metadata record per source line; whitespace-only chunks are omitted, and production fallback line limits adapt to the byte budget for very short lines. A 64 MiB / 33.5M-short-line adversarial file completes in 3.93 s at 178,340 KiB maximum RSS in an isolated test process. Chunk payload strings are still materialized for the current embedding/DB interfaces; end-to-end disk-backed streaming and full multi-file/concurrent memory qualification remain outstanding.
- The streaming chunker is covered by a deterministic span-property matrix (10 line shapes × 4 line limits × 3 overlap settings × 4 byte limits), 64 MiB stress, whitespace-only/short-line adaptation, and legacy LF/CRLF, UTF-8 oversized-line and overlap exact-output tests; all pass. New yield-cadence lint findings were corrected.
- Local evidence: `cargo check --all-targets --offline --locked`, full fixed `scripts/test_local_indexer_unit.sh` allowlist (including the bounded-reader, cleanup-queue descriptor, cleanup marker identity, config and atomic state-write regressions), `cargo clippy --all-targets --offline --locked` exit 0 (206 repository warnings; no new warning in the descriptor helpers), targeted rustfmt, shell syntax, `git diff --check` and maintainability gate pass. Global `cargo fmt --all -- --check` still reports unrelated pre-existing formatting drift; no repository-wide rewrite was applied. Stage 2 remains `PARTIAL`: the isolated PostgreSQL↔Qdrant lifecycle oracle and canonical service-backed proof execution have not run; `config/proof_runner_manifest.toml` intentionally has zero enabled entrypoints and its signed approval/trust setup is absent. Production DB/Qdrant, release symlink and active maintenance/observe daemons were not modified. Stage 1 deployment/operational acceptance remains `IN_PROGRESS` separately.

## Latest H0 design-only correction status — 2026-12-03 23:25 MSK

H0 processed two new message-only specialist notes (no SOS in the mailbox): H1 `f7e776e4-80b8-44ca-b4f7-ffefa7356d48` and H2 `8c34d338-da24-4114-bcee-a7df5bab4f3c`. Both are informational technical inputs, not TaskCtl review results or formal sign-offs. The ACK endpoint is unavailable (`Tool agent_ack_message not found`); no alternate ACK route was used.

The separate offline-oracle research candidate now includes:
- VMGenID must be configured per VM; the guest driver and notification path must be active before restore (built-in CONFIG_VMGENID preferred); distinguish notification before/after CRNG_READY and independently invalidate broker/HSM stream state.
- WASI RNG denial is enforced against the final linked module import manifest: Preview 1/2/3 secure and insecure random interfaces, unknown aliases/types and transitive getrandom/getentropy/arc4random imports are denied unless explicitly broker-backed and fence-validated.
- q_max can use global counts only through a proved worst-case operation mapping; canonical coordinates vs bag/COO multiplicity are explicit; preflight bound generation is itself bounded/admitted; scalar-entry magnitude and tensor dense-K domain are explicit.

Canonical candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md`, SHA-256 `878995d5fb869b2a7384b15bc964e29ef1c7de530aa9bf2b4bda943ed67cad2f`, 927 lines / 237,949 bytes / mode0600. Immutable snapshot `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_878995d5fb86.md` is byte-identical (separate inode, nlink=1). This remains DERIVED / OFFLINE_TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED; no Wasmtime dependency/runtime is selected.

Live team is H0/H1/H2/H3. H1 #967, H2 #334 and H3 #332 remain BLOCKED. #334's seven exact leases are expired but preserved; authoritative global writer/process/open-FD drain remains UNKNOWN. No lease removal/reacquisition, ZERO_LOCK, TaskCtl finish or helper resume. H3 #332 remains limited to its 17-parent/43-detail video-methods task; offline-oracle requests remain withdrawn.

No product source/code/tests/build/Lean/solver/DB/runtime/VM/deployment action was performed. Graph Core + Memory/WMA remain P0. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED. Stage B closure still requires implementation, executed tests, reproducible build verification and final acceptance—not documentation alone.

## Decision-ID collision correction — 2026-12-03 23:26 MSK

The raw decision label `AR-0094` was reused for two distinct records. The canonical disambiguation is now recorded in `architecture-renewal/05_DECISION_LOG.md`:
- **AR-0094-GRAPH (2026-11-23, owner directive):** permits at most three pinned external graph/sparse/parallel comparator arms only as separate processes/binaries in a separately authorized benchmark stage and verified isolated environment. This supersedes only AR-0040's former ban on external comparator builds/runs. It never permits product integration or authorizes a concrete run by itself.
- **AR-0094-TENANT (2026-11-24, H0 technical adjudication; legacy raw label AR-0094):** cross-tenant bridge owner-authority/consent severity reconciliation. It has no graph-comparator scope.

New documents must use the qualified alias/date. Historical bare references resolve by context as documented in the decision log. No benchmark was run or dependency installed; Gate 3/Stage B/Stage C status is unchanged.

The offline candidate's support-mode name is `SYMBOLIC_STRUCTURAL_CANDIDATE` (exact structural support description, not proof of numeric nonzero coefficients); prior status entries using `SYMBOLIC_EXACT_CANDIDATE` are superseded terminology.

## H0 continuation — 2026-12-04 01:54 MSK

### Implementation language and quality bar

Per direct owner instruction on 2026-12-04, **idiomatic Rust is the default standard for Amai product implementation**. This supersedes older wording in this status file that treated Rust as merely one optional language candidate. Graph Core semantic contracts remain language-neutral under AR-0040/AR-0042; a non-Rust implementation module requires an explicit H0 decision backed by interoperability, verification or operational evidence. Rust implementation slices must use domain newtypes/typed enums, validated constructors, ownership/borrowing, typed `Result` errors, explicit concurrency/cancellation/recovery semantics, safe APIs, measured data layout and the approved lint/test toolchain. Avoid unnecessary cloning/shared mutable state, unexplained `unsafe`, FFI and unapproved dependencies. SoA/segmented CSR remains a valid data-oriented layout and must expose safe invariant-preserving Rust APIs. No Rust code was changed or audited in this continuation; current style compliance of legacy code remains unverified.

### New H1 architecture input — DP RNG rollback domain

H1 message-only notes `624321f3-fcaf-4c74-8b15-e1be2d1048ff` and `89fab542-924a-44ab-9ca6-22e555857413` propose an external authoritative DP RNG broker outside the worker-VM rollback domain and correct the Linux VMGenID evidence channel. H0 integrated a new non-normative section 8.1.5 in the offline candidate:
- broker owns the only DP stream, monotone counter, revocation state and durable response journal outside guest snapshot/restore/clone/backup domain;
- unique drawRequestId + canonical request digest; atomically reserve one counter position; persist encrypted immutable response before bytes are released; same request replays exact bytes; changed request conflicts; crash-before-seal burns position/returns UNKNOWN; no resampling or local fallback;
- broker fencing and hypervisor/control-plane generation transition occur before restored guest scheduling; source/result/accountant/disclosure authorities remain separate;
- separate BROKER_ONLY_DP_RANDOMNESS from GUEST_CRNG_DEPENDENT. Linux `register_random_vmfork_notifier()` is kernel-internal, not a stable userspace subscribe/read ABI; `crng reseeded...` logs are diagnostic only, not attestation. If guest CRNG is in the assurance path, an audited kernel bridge/load-order/event receipt is required.

Canonical research candidate `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203.md` SHA-256 `139fe9295bdd1d9a9dca686aef34a2a0e15c1cda380bc506b09e3c60e83ba1a0`, 960 lines / 248,389 bytes / mode 0600. Immutable snapshot `notes/research/H0_OFFLINE_ORACLE_CERTIFICATE_CHAIN_CANDIDATE_20261203_139fe9295bdd.md` is byte-identical with a separate inode and nlink=1. This remains DERIVED / OFFLINE_TEST_ONLY / NOT ADOPTED / NOT IMPLEMENTED. It is not a #967 review result: #967's actual assigned scope is counting/tensor security, and remains BLOCKED.

### Team/custody and gates

Live project membership remains four active permanent roles H0/H1/H2/H3. Parent `AMAI-20261111-8091f46a` is IN_PROGRESS under the current H0 role session. H1 `AMAI-20261203-967911cf`, H2 `AMAI-20261203-df8b2376` and H3 `AMAI-20261203-12e3e5d4` remain BLOCKED. H2 #334's seven expired lease records are preserved; global old-writer fencing/drain remains UNKNOWN. No lease was removed/reacquired, no ZERO_LOCK was claimed and no helper was resumed/reassigned. The AWC H0 checkpoint remains revision 0 with no execution pointer; this guarded projection gap was not force-repaired. H1's two notes were processed conceptually, but `agent_ack_message` continues to return `MCP error -32602: Tool agent_ack_message not found`; no alternate ACK route was used.

Next cross-role research, queued until the custody barrier and TaskCtl ownership are safely resolved: H2 SRE analysis of broker linearizability, durable response journal, partition/failover and generation fencing; H3 formal state-machine analysis of draw reservation, response sealing/replay, counter burn, revocation races and crash schedules; H1 security confirmation of capability isolation, key custody and evidence/attestation boundary. No helper assignment is made against their blocked current cards.

No product source/code, DB/schema, tests, build, solver/Lean, benchmark, VM/runtime, service, host or deployment action was performed. Graph Core + Memory/WMA remain P0; SoA + immutable segmented CSR + ordered delta/tombstones and direct vector-frontier WMA remain the product design baseline. Gate 3 NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED. Stage B closure still requires real implementation, executed tests, reproducible build verification and final acceptance—not documentation alone.

## Implementation language and paradigm clarification — owner instruction 2026-12-04 (01:54 MSK)

The 2026-12-04 owner instruction is a deliberate low-level language portfolio, not an exclusive Rust rule. Rust remains the default implementation language for Amai product code and must be idiomatic Rust. C, C++ and Zig may be used for bounded subsystem slices where OS/platform ABI, specialized compute, explicit allocator control or measured workload performance justify them; each non-Rust slice requires an H0 decision, narrow ownership boundary, reproducible toolchain, ABI/allocator/error/concurrency contract, comparative evidence, tests and rollback. SIMD/intrinsics/assembly are last-mile optimizations after profiling; GPU remains separately gated and late-stage, not a current dependency.

Paradigms are selected per workload: DOD/SoA/segmented CSR and batch processing for graph hot paths; OOP encapsulation/composition and polymorphic interfaces at lifecycle/module boundaries; functional style for pure deterministic transformations/reducers; actor/event-driven services only with bounded queues, backpressure and recovery; structured concurrency for parallel/async work. Avoid object-per-edge allocation, deep inheritance, hidden shared state and dynamic dispatch in hot loops unless measured evidence supports them. See canonical policy in `notes/TEAM_ENGINEERING_OPERATING_MODEL_20261202.md` §§10–11. This clarifies, rather than replaces, language-neutral Graph Core contracts.

No existing Rust/C/C++/Zig component was audited or changed in this clarification; legacy-code style compliance remains unverified. No language was newly introduced, no comparator/build/runtime/benchmark was run, and no product implementation was performed. Gate 3 remains NO-GO; Stage B implementation NOT STARTED; POC-1 PRE-EXECUTION HOLD; Stage C EXCLUDED.

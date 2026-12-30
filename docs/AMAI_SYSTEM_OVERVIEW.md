## Зачем нужен этот документ

Этот документ нужен затем, чтобы полная картина `Amai` не распадалась на куски между:
- `README.md`;
- `AGENT_START_HERE.md`;
- `IMPLEMENTATION_STATUS.md`;
- `AMAI_GLOBAL_MEMORY_ROADMAP.md`;
- частными планами и proof-документами.

Здесь лежит не checklist и не stage-status.

Здесь лежит ответ на вопрос:
`что такое Amai целиком и какие большие идеи в него заложены`.

## Чего этот документ не заменяет

Этот файл не является заменой для project-law и implementation-law документов.

Он не отменяет и не подменяет:
- `AGENTS.md`;
- `docs/AGENT_START_HERE.md`;
- `docs/IMPLEMENTATION_STATUS.md`;
- `docs/IMPLEMENTATION_GATES.md`;
- `docs/MAINTAINABILITY_ENFORCEMENT.md`;
- `docs/AMAI_GLOBAL_MEMORY_ROADMAP.md`.

Простое правило:
- этот документ даёт целостную картину сверху;
- law-документы задают обязательные правила, gates, status и source-of-truth границы снизу.

Если между этим обзором и project-law документами есть расхождение, authoritative остаются
именно project-law и machine-readable gate/status артефакты.

Каноническая лестница реализации тоже не живёт в этом обзорном файле.

Её `SSOT` находится в `docs/IMPLEMENTATION_STATUS.md`, потому что именно status/trunk документ
задаёт, с какого уровня работы вообще разрешено начинать следующий implementation slice.

## Каноническая формулировка ядра

`Amai` нужно понимать не как память чата и не как функцию одной IDE.

Каноническая модель такая:
- `Amai` — это независимое ядро памяти, continuity и рабочей логики агента;
- чат, IDE-окно, `.txt` файл, API, новая сессия или другая оболочка — это только внешние
  `client` / `delivery` surfaces;
- transcript/history чата для `Amai` — это input/projection surface, а не source of truth;
- истина о памяти, continuity и рабочем состоянии живёт в `Amai`.

## Graph-first restore and evidence dependency extension (active)

The task graph is being extended with immutable, revisioned evidence references to memory items,
memory provenance, indexed code documents and code symbols. Currentness is evaluated against the
canonical source at read time; stale links are visible for diagnosis but excluded from current-only
reads, and concurrent writes are serialized against source-row changes. The database records
lifecycle/staleness audit events.

This is not yet a replacement for ExecCtl. Graph-first restore remains shadow-only until the
explicit control-invariant parity and non-regression gate passes. The implementation status and
acceptance requirements live in docs/IMPLEMENTATION_STATUS.md and docs/IMPLEMENTATION_GATES.md.

The cross-graph publication, disclosure-fence and erasure contract is maintained as an immutable
design/research sequence in the Amai workbench. The current paired-reviewed design package is the
four-document lineage R9+R10+R11+R12; R6–R8 remain immutable historical predecessors. Exact package fingerprints
and the paired review disposition follow.

R9–R12 received independent exact PRE=POST reviews as one four-document package:
- R9 `notes/GRAPH_FABRIC_R9_ZONAL_STREAMING_ACTIVATION_ARCHITECTURE_20261110.md`,
  SHA-256 `b4dfd850f6be1a16239d5850115f62d8a0e626cc170087d9dd94a2446aece5cb` (481 lines,
  47,260 bytes, mode 0600).
- R10 `notes/GRAPH_FABRIC_R10_DISTRIBUTED_FENCE_ROUTE_ENROLLMENT_AMENDMENT_20261110.md`,
  SHA-256 `5d1873a9d2f2ea981b1235d43d1e924d3a81216e082b54db722eec9919ae92cd` (268 lines,
  23,850 bytes, mode 0600).
- R11 `notes/GRAPH_FABRIC_R11_HTTP2_MULTIPLEXED_EGRESS_FENCE_AMENDMENT_20261110.md`,
  SHA-256 `2c6c58c24442c0acbde3ddd398482ebb0768977d02c8b030c2255503e797a329` (213 lines,
  18,529 bytes, mode 0600).
- R12 `notes/GRAPH_FABRIC_R12_HPACK_STREAM_FENCE_AMENDMENT_20261110.md`,
  SHA-256 `a94f33c3fc3f2b9fbcdb46726bdb002773076bd95fcf1d001510a582b1668d05` (555 lines,
  49,982 bytes, mode 0600).

H1 security/privacy/tenant/red-team result `a12cffd5-f609-44be-8fd9-7ccbc9cf7d4a` returned
ACCEPT WITH CORRECTIONS (P0=0/P1=0/P2=3). H2 consistency/concurrency/recovery/SRE result
`f1b029a9-99ab-409a-84ba-ca054a73963b` returned ACCEPT WITH CORRECTIONS (P0=0/P1=0/P2=2).
The combined architect disposition is ACCEPT WITH CORRECTIONS with no remaining P0/P1 design
findings on these exact four fingerprints. The inherited HPACK encoder-state/frame-group and
stream-vs-connection receipt P1s are closed at design-contract level only.

Residual P2/owner-evidence items remain: actual per-hop CompressionSecurityDomain and never-index
preservation plus proxy/gateway/re-encoder inventory; direction-specific HTTP/2 SETTINGS/ACK state;
and owner-approved, workload-specific queue/fairness/HOL/connection-pool/resource budgets. These
remain unresolved/NOT_MEASURED; no numeric thresholds are invented.

R12 and its transport additions remain DESIGN/RESEARCH ONLY, NOT OWNER-APPROVED, NOT ADOPTED and
grant NO IMPLEMENTATION AUTHORITY. R11/R12 do not establish that Amai currently uses HTTP/2, HPACK,
nghttp2, hyperium/h2, Go net/http2, OpenSSL, Rustls, Tokio or any named adapter. The exact reviews
performed no Amai source, database, runtime, tests, build, proof, benchmark, provider, network or
deployment operations. Do not describe proposed fence, permit, HPACK, stream receipt, erasure or
recovery behavior as materialized or runtime-proven. R6’s older pending-correction wording is
historical and does not describe the current Graph Fabric review state.

## Graph Core, scientific methods and online associative working memory

### Current integrated architecture — 2026-11-13

The current whole-system compute and resource contract is [Graph Core, Compute and Adaptive Resource Model](GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md). Graph Core is the shared graph foundation for Memory Core and WMA; Memory Core remains the truth authority. Incoming words and sentences enter WMA through current principal/scope admission, then activate a bounded, provenance- and time-aware graph neighborhood. Context composition revalidates evidence and access before hydration and disclosure.

The target execution model is CPU-complete and accelerator-optional. AGOP chooses Boolean, max-product/max-plus, min-plus, plus-times or per-lineage execution schedules by semantic legality, host/device resource feasibility and measured end-to-end cost. GPU use is runtime-discovered and optional; no device is required for correct memory recall. The target Resource Governor shares one envelope across all Amai processes and data-service containers and reduces Amai's own concurrency and work budgets as external host pressure rises, including interactive frontier/witness budgets under critical pressure.

Markov/hazard, regression, Poisson/Negative-Binomial, KAN and SAT-family methods remain separate typed consumers of versioned admitted cuts. The detailed readiness and data-quality status of each scientific queue remains in AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md. The 2026-11-12 audit lineage below is retained for traceability; the linked 2026-11-13 architecture document is the current integrated compute/resource view.

> **Historical audit detail — snapshot 2026-11-12:**

> **Historical audit detail — snapshot 2026-11-12:** the cross-domain Graph Core register remains frozen at SHA `1184865d...2570a4`. Its R1 correction parent remains immutable. R2 V2 at `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R2.md`, SHA `d02234ae791fa27b380ea97ed35e325c52f146c982da073b1f29db1518200c4a` (308 lines/34,249 bytes/mode0600), is immutable and exact-hash reviewed by H1/H2/H3. Final results: H1 V3 `cf497800` P0/P1=0/P2=3/P3-01 OWNER_UNKNOWN; H2 `0a6e2eba` P0/P1=0/P2=6/P3=1; H3 `c0d333a3` P0/P1=0/P2=3/P3=1. H2 actor/claim-holder review `ef1db418` remains an independent additional P2. R3 is now a distinct immutable successor candidate at `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R3.md`, SHA `bc5bb1afedeb75cf6af0843db68ea2b700398b9a660ed6a9a6f064a9485dac7a` (129 lines/16,190 bytes/mode0600), DESIGN ONLY. H1 matrix V2 `c59e9bcf` P1 is resolved by selecting A2 prefix_blocking; H2 matrix `28e79ff9` conditional P2 is resolved by same choice after DOD R3 §5.2.1 inspection. H2 exact-hash post-audit `087905be` is accepted with one P2 for Mode A effect-caller/delegation binding; R3 stays frozen and this correction is carried to distinct R4 after H1/H3. H1 `506a1a49` queued; H3 `0c2c6e47` delivered/ACKed. Formal R7 remains frozen at SHA `1a035af...259ade2`; R6 unchanged; no R8. All formal properties remain DESIGN ONLY/NOT_RUN; no implementation, runtime proof or owner approval. Formal R7 is frozen at SHA `1a035af...259ade2`; R6 is unchanged; no formal R8 exists. Any older paragraph below describing R6 as the “current candidate” is historical and superseded by this status. All formal properties remain DESIGN ONLY/NOT_RUN; there is no implementation, runtime proof or owner approval.
>
> The architecture keeps five separate graph authorities (memory-item truth, adjunct retrieval neighborhood, task commitments, evidence/provenance, structural code). A typed planner may connect them; it may not merge authority, truth, ACL or lifecycle. PostgreSQL remains canonical, Qdrant/SQLite derived, S3 artifacts, NATS feed, ExecCtl task/lease/control authority. Low-level language-neutral SoA/segmented-CSR+delta and controlled local compaction are target design only. Per direct owner instruction (2026-12-04), Rust is the default implementation language for Amai product code and must be idiomatic Rust. C, C++ and Zig may be used for bounded subsystem slices when platform/ABI, specialized compute or measured performance merits them; SIMD/assembly are last-mile optimizations and GPU remains a separately gated late-stage path. Choose DOD for high-volume hot data paths, OOP encapsulation/composition for lifecycle and module boundaries, functional style for pure deterministic transforms, and actor/event-driven or structured concurrency only with explicit bounds, cancellation and recovery. Each non-Rust module needs an evidence-backed H0 decision and a fully specified ABI/ownership/error/concurrency/testing contract. Data-oriented layouts must preserve safe ownership, typed domain boundaries and explicit resource semantics. Online memory activation must pass current authorization, provenance, valid-time and evidence sufficiency; implicit recall never creates truth or durable touch.
>
> Review state: H3 parent-register audit `00217ec3`, R1 post-audit `67b1d526`, seven-group matrix `ac16c8b1` and five-delta interlock supplement `f7e08ad5` are accepted; H1 R1 security `b3e973af`; H2 parent register `b7fdf6e2`, final interlock `5333e22b`, R1 consistency/SRE `76863bef` are accepted. All R2 V1 attempts reported PRE!=POST (b5c7...→d022...) and issued no content verdict; V1 is superseded. Current R2 V2 SHA is `d02234ae791fa27b380ea97ed35e325c52f146c982da073b1f29db1518200c4a`. All three exact-hash role audits are accepted: H1 final canonical V3 `cf497800`, H2 `0a6e2eba`, H3 final `c0d333a3`; H1 V3 supersedes prior H1 R2 results. H2 actor/claim-holder pre-review `ef1db418` is an additional proposed P2 from H2, not H1. H3 formal erratum `e757b488` defines the C_stage/T/PublishedBaseCut/F and ActorClaimKey semantics. R3 candidate SHA `bc5bb1af...48dac7a` remains immutable. Exact-hash audits are complete: H2 `087905be` and H3 supplement `98c9ea65` confirm one shared P2 for Mode A effect-caller/delegation binding; H1 `bff58e6e` adds a separate P2 for H3 five-delta evidence traceability. Original `f7e08ad5` full UUID/ACK are unrecoverable; replacement re-attestation `8e92f8f1-58a1-43b0-8e18-4c85f4da90bf` is architect-ACKed separately by `c53ed6df-5e32-4f04-927c-5b42e30b9fea`. R4 now exists as immutable candidate SHA `b28cae8e48290fe1f77c7e7e7dfd277176912414e2bdb6fc60d3d790c49e8c88` (111 lines/11,712 bytes/mode0600); it adds both corrections. H1 cross-review `8a75ba0f` confirms the effect-caller P2 is H2-originated and distinct. H1 traceability cross-review `cfd149f2` is received/ACKed: the H3 replacement result `8e92f8f1` plus separate architect ACK `c53ed6df` closes the R3 traceability P2 for R4 documentation only; original `f7e08ad5` full UUID/original ACK remain unrecoverable. R4 candidate SHA `b28cae8e...c49e8c88` is immutable; H3 exact-hash result `a8b1dc9f` is accepted (P0/P1/P2=0/P3=1 OWNER_UNKNOWN); R4 final architect adjudication: H1 result `0c1f18b2` and H3 result `a8b1dc9f` accepted with P0/P1/P2=0; P3-01 lower completion class × BEYOND_USE remains OWNER_UNKNOWN. H2 result `7a815900` initially carried a source-verification P3; supplemental result `ad590ed6` after direct H3 source note `8eeb9bbd` closes it, updated H2 P0/P1/P2/P3=0. All three role audits reconciled; R4 accepted as immutable DESIGN-ONLY successor. H2 actor/claim-holder P2 `ef1db418` remains separate from R4 effect-caller P2 `087905be`. H1 independent security result `81fc799e` finds R3 §8 only partially closes `ef1db418`: its `claim_holder_id and/or capability digest` wording leaves a same-key holder-substitution ambiguity (H1/C1 original → H2/C1 retry under digest-only comparison). This is a specification gap, not an observed runtime exploit. H1 report `notes/H1_GRAPH_CORE_ACTOR_CLAIM_HOLDER_P2_CLOSURE_SECURITY_REVIEW_20261112.md`, SHA `b614a77b2de416f9cb9c5aa0cc68bc4f7d8bdea374285d0813dfa8eefe7d8e76`. A narrow R5 pre-review proposal (NOT FROZEN) is recorded in workbench `notes/GRAPH_CORE_HOLDER_BINDING_R5_PRE_REVIEW_20261112.md`, SHA `7633b9d46ecc4874d7620a2af0fd51f203bbe35df7e2ea32e48c3f935d170b3a`. H2 consistency/SRE and H3 formal reviews are queued on same permanent tasks; no R5 immutable freeze until PRE=POST results and architect adjudication. R3/R4 remain frozen. Original H3 `f7e08ad5` full UUID/original ACK remain unrecoverable. Final R4 adjudication: `notes/GRAPH_CORE_R4_POSTAUDIT_FINAL_ADJUDICATION_20261112.md`, SHA-256 `cd2c54b7a2e927e3cd3c96fe0fc963b1aeca70394b3a4994a6876f42e3490e42`. R4 itself remains accepted. No implementation/runtime authority. Architect selected A2 prefix_blocking: DOD R3 §5.2.1 does not define C as a separate staging cursor, so FULLY_STAGED_INVISIBLE cannot advance C/T/F; no new cursor is introduced. Gates remain Phase 0 NOT PASSED, ODD-01..08 OPEN, G1 BLOCKED, G2–G5 NOT PASSED, G6 NOT AUTHORIZED, Stage4A NOT MATERIALIZED, P1-A/P1-B OPEN, PROP-01..60 NOT_RUN.
>
Graph Fabric is only one part of the graph architecture. The coordinated Graph Core / memory
design set is maintained separately and must be read as one cross-document contract:
- DOD runtime architecture R3: `/home/art/amai-workbench/notes/GRAPH_CORE_DATA_ORIENTED_RUNTIME_ARCHITECTURE_20261112_R3.md`,
  SHA-256 `f44dc6324633f95fe29140346dbbd28a38767887ca2b162ed1ef3ee64d1cd0e3` (regular file,
  mode 0600, 1,280 lines / 270,612 bytes). The earlier `76fd3308...` / 270,542-byte snapshot
  was superseded after a PRE metadata drift; this is the current frozen R3 fingerprint, but
  R3 remains DESIGN ONLY and requires its own fresh paired H1/H2 exact-hash audit.
  It is an immutable successor of frozen DOD R2
  `notes/GRAPH_CORE_DATA_ORIENTED_RUNTIME_ARCHITECTURE_20261111_R2.md`, SHA-256
  `b6c7bc70ab94784917c36ed216e08245d7f30aa89fab66fad770875f6be40cc3`.
  R2 received exact-hash H1/H2 design review with PRE=POST. H1's sole final result
  `82469ed4-2c7d-4920-984b-c56bbed602da` plus erratum `05f83fe7-350a-4fab-9229-9ce171c3af25`
  is ACCEPT WITH TWO P2 DOCUMENTARY CLARIFICATIONS (P0=0/P1=0): one-use DisclosurePermit
  at Ldispatch; and separate deletion watermark Lprivacy_sink from outbound Ldelivery_receipt.
  H1 explicitly withdrew its earlier duplicate result and phase-order P2. H2 result
  `fbbb72ac-5e75-47f5-84d7-4d4b77ab89e4` is P0=0/P1=1/P2=1: explicit seed-only 0C admission
  before private 0B, and precise typed publication-consistency fences instead of undefined
  R7 shorthand. Combined architect disposition on R2 is P0=0/P1=1/P2=3 (two H1 P2 plus
  one independent H2 P2). R3 integrates these four documentary corrections: Phase 0C-Seed,
  development-order/per-request-order separation, one-use DisclosurePermit, Lprivacy_sink /
  Ldelivery_receipt split, explicit PublicationConsistencyVector, plus Arc-owned generation
  pin/reclamation and Amai-owned sparse-algebra kernel candidates; no GraphBLAS C-API, third-party library or external executable is used. R3 is
  DRAFT / NOT OWNER-APPROVED / NOT IMPLEMENTATION AUTHORITY. Its fresh paired PRE status:
  H2 has an exact metadata PRE=MATCH on this fingerprint; H1 has received the identical
  metadata-only request but has not yet confirmed it. No R3 body reads are authorized or
  reported complete. The earlier v1 metadata drift referred to a superseded intermediate
  fingerprint and is closed; v2 is the controlling frozen fingerprint. R2 remains frozen.
  No implementation, runtime proof, dependency adoption or performance gain is claimed.
- Typed Graph Core / X1-X2 contract R8:
  `notes/GRAPH_CORE_X1_X2_TYPED_CONTRACT_ARCHITECT_DRAFT_20261111_R8.md`. This is a working
  design revision, DESIGN ONLY / NOT OWNER-APPROVED / NOT ADOPTED / NOT IMPLEMENTATION OR TEST
  AUTHORITY. Its typed admission, immutable-generation, visibility and privacy-deletion
  contracts complement DOD R3 and its frozen R2 parent; neither document makes a runtime claim.
- Scientific integration Crosswalk R2:
  `notes/GRAPH_CORE_SCIENTIFIC_INTEGRATION_CROSSWALK_20261111_R2.md`. It keeps Markov/hazard,
  regression, Poisson/Negative-Binomial, KAN and SAT/#SAT/MaxSAT/CP-SAT in distinct typed roles.
  It is DESIGN ONLY / NOT OWNER-APPROVED / NOT IMPLEMENTATION AUTHORITY; predictive scores
  and optimizers cannot create truth, permission, evidence or relax admission.
- Whole-system architecture Report R3:
  `notes/GRAPH_CORE_FINAL_ARCHITECTURE_REPORT_DRAFT_20261111_R3.md`. It is a coordinated
  architecture synthesis draft, not final owner sign-off, implementation authorization or
  proof of deployed PostgreSQL/RLS/grants, Qdrant state or production performance.
- Associative working-memory integration R13:
  `notes/GRAPH_CORE_WMA_ONLINE_ASSOCIATIVE_INTEGRATION_20261111_R13.md`. R13 received paired
  H1/H2 ACCEPT on that exact design document. This is documentary acceptance only; WMA runtime
  permit issuance/enforcement, semantic-use/fill/dispatch fences, sink receipts, cancellation,
  drain and recovery remain OPEN / UNVERIFIED.
- Graph Core current formal oracle candidate R6:
  `notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R6_20261112.md`,
  SHA-256 `4cc48807415a40e4e737c7e407f3d8a30dc8d2215e8afe50124b10d7322098af`
  (mode 0600, 3,910 lines / 264,686 bytes). It preserves the exact 218,015-byte R5 review target as its prefix
  and carries 55 invariants / 55 properties. R6 closes the formal group mutation coverage for StageGroup/CompleteGroup/ApplyGroup,
  canonical Auth capability-map revision, exact cancellation request receipt, delivery attempt/outcome transitions,
  and sealed nested TenantVisibleResult schemas.
  Architect disposition accepts R6 only as a candidate for independent H1/H2/H3 exact-hash post-audit.
  All scenarios remain NOT_RUN; no implementation, DB transaction, runtime, security control, SLO or
  benchmark is proven. H2 P1-A/P1-B and all existing release gates remain open.
  H2's R6 independent consistency/SRE post-audit is received: P0=0/P1=0/P2=1/P3=1. A-01..A-05 are accepted closed at documentary level; the remaining P2 is ambiguity between persisted UNKNOWN and evidence-unavailable view in delivery outcome state, while SRE budgets remain UNKNOWN/NOT_MEASURED. H1 ACKed its R6 request but its chat is currently idle with zero connections; its checkpoint still references R5 and one status-nudge is queued for the next attach of the same permanent identity. H3's R6 correctness post-audit is complete with exact PRE=POST and P0=0/P1=0/P2=1/P3=1; its one P2 narrows INV-052 checker scope to new operations at Lcontrol, and its P3 removes duplicate enum constructors. H2 has a delivered same-task design continuation to formalize the UNKNOWN/PENDING delivery correction for R7. Do not infer implementation proof from either documentary review.
- Audited R5 parent snapshot:
  `notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R5_20261112.md`,
  reviewed target SHA-256 `43a9cba2115cc6a79e5849cf900d64b24a3112c0f210ede7e86d160bc22b09c7`
  (3,008 lines /218,015 bytes). A later 1,060-byte suffix is present on the same path but was outside all three R5 audit PRE/POST fingerprints; R6 §50 preserves this lineage caveat.
- Frozen R4 parent:
  `notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R4_20261112.md`,
  SHA-256 `3166dd93225e330ec7b9d8bd36b0c2b567c9d763a28069f4c2fed206ff89bc64`.
  R4 and its three audit reports/adjudication remain immutable historical predecessors.
- Frozen historical Graph Core formal R3:
  `notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R3_20261112.md`,
  SHA-256 `658d7691ea66a23fb02e996f12c75ff425f240af4d92ea9a6ec522af18345587`.
  R3 remains immutable as an earlier ancestor; its original reports and architect adjudication are retained.
- Graph Core prior-art research:
  `/home/art/amai-workbench/notes/GRAPH_CORE_DOD_PRIOR_ART_20261112.md`,
  SHA-256 `d750b768e2afd31f61c1f1aeb5b41c056ab336d0c99756932f7f68490b4bfa48`
  (316 lines / 34,809 bytes). It compares LLAMA, Aspen, GraphOne and SIGMOD 2025 dynamic-graph
  storage, PostgreSQL logical-decoding replay, Kafka transaction-boundary semantics, MVCC
  snapshots/application commit groups, and GraphBLAS nonblocking materialization. It is
  research evidence only: no numeric benchmark ratio is an Amai budget, no dependency was
  selected, and no implementation or runtime proof is claimed.

Across these documents the five graph contours remain distinct. PostgreSQL remains canonical;
derived SoA/CSR, caches and Amai-owned sparse-algebra kernels do not become truth or authorization; GraphBLAS remains a research source only, not a runtime or benchmark candidate. ExecCtl
remains the task/control/lease authority. Graph-first restore remains shadow-only until its
control-invariant parity and non-regression gates pass. The historical Evidence Graph private-
metadata P0 remains OPEN, and protected snapshot/restore consumer reads remain BLOCKED. The four
product pillars remain independently unverified where no measurement/evidence exists; a design
review ACCEPT is not a product, runtime or stage-close PASS.

## Когда этот документ обязательно обновлять

Этот обзор нельзя оставлять stale после больших смысловых сдвигов проекта.

Его обязательно обновлять, если меняется хотя бы одно из следующих оснований:
- общая картина memory fabric;
- модель задач, continuity или restore;
- platform/client/host/OS story;
- scientific advisory contour;
- главный закон про truth, explainability и non-regression.

## Что такое Amai простыми словами

`Amai` задуман не как “одна память” и не как “поиск по старым чатам”.

Правильнее думать о нём так:
- это рабочая память для агента;
- это слой продолжения незавершённой работы;
- это инфраструктура для нескольких клиентов и сред;
- это система, которая должна объяснять свои решения и не подменять правду красивыми вычислениями.

Если совсем коротко:

`Amai` — это не архив заметок, а рабочая инфраструктура для агентов:
- помнить;
- продолжать;
- искать;
- не смешивать проекты;
- работать через разные клиенты и среды;
- объяснять своё поведение;
- замечать ухудшения;
- и сохранять правду важнее красивых расчётов.

## Первая большая идея: память и продолжение работы

Это центральный слой `Amai`.

### 1. Не смешивать проекты

`Amai` должен жёстко понимать, где один проект, а где другой.

Нельзя подмешивать чужой контекст просто потому, что он похож по смыслу.

### 2. Помнить рабочую линию, а не только слова

Важно не только хранить текст из прошлой истории работы.

Важно помнить:
- какая цель активна;
- на чём остановились;
- какой следующий шаг обязателен;
- к чему надо вернуться позже.

### 3. Держать структуру задач

Работа не должна распадаться на плоский список заметок.

Нужны:
- большие задачи;
- подзадачи;
- отложенные ветки;
- возвраты;
- закрытые линии;
- архив.

### 4. Отличать правду от догадки

В `Amai` не должно быть такого, что:
- краткая сводка = точный факт;
- похожий фрагмент = истина;
- старая догадка = verified truth.

Правда, пересказ, гипотеза и semantic hint должны быть разделены.

### 5. Помнить время

Нужно знать не только “что верно”, но и:
- когда это было верно;
- когда это проверяли;
- что было раньше;
- что изменилось потом.

### 6. Искать по прошлой работе

`Amai` должен уметь поднимать:
- код;
- документы;
- прошлые решения;
- continuity;
- старые задачи;
- артефакты;
- прошлые context-pack результаты.

### 7. Помнить полезные способы работы

Нужно помнить не только “что делали”, но и “как это лучше делать”.

То есть:
- хорошие рабочие приёмы;
- повторяемые repair-path;
- полезные playbook-ы;
- рабочие сценарии, которые прошли проверку.

### 8. Старить и забывать память аккуратно

`Amai` не должен превращаться в бесконечную свалку.

Но и нельзя чистить память так, чтобы исчезали:
- truth;
- provenance;
- доказательства;
- важные рабочие связи.

Идея не в безусловном удалении, а в аккуратном:
- сжатии;
- архивировании;
- ослаблении stale-слоя;
- перепроверке.

### 9. Доказывать пользу памяти

Память должна не просто “казаться полезной”.

`Amai` должен показывать:
- где память реально помогла;
- где дала шум;
- где сэкономила ввод;
- где ухудшила выбор контекста.

## Вторая большая идея: интеграции, платформы, клиенты, сервисы и ОС

`Amai` задуман не как придаток к одной IDE.

Он задуман как отдельный слой, к которому могут подключаться разные клиенты и среды.

### 1. Не быть системой только для одного клиента

`Amai` не должен жить как “память VS Code”.

Он должен быть общим слоем для:
- `VS Code`;
- `Cursor`;
- `Codex`;
- `Claude Code`;
- `Hermes`;
- `OpenClaw`;
- других клиентов и платформенных адаптеров.

### 2. Иметь общий контракт подключения

Разные клиенты должны говорить с `Amai` по одному базовому правилу.

Это нужно затем, чтобы новый клиент не приходилось встраивать как исключение из правил.

### 3. Держать живую картину агентов внутри Amai

Истина о живых агентах не должна жить в логах одной платформы.

`Amai` сам должен знать:
- какой агент активен;
- к какой внешней рабочей поверхности или thread/history-линии он относится;
- какая у него сессия;
- какая модель;
- какой проект;
- какая платформа.

### 4. Быть нейтральным к платформам

Новая платформа не должна быть второсортной.

Если подключается новый клиент или новый runtime, он должен входить в ту же общую систему, а не жить как отдельный “нестандартный случай”.

### 5. Работать локально и удалённо

`Amai` должен поддерживать не только локальную установку, но и сценарии, где:
- клиент работает на одной машине;
- сам `Amai` живёт на Linux/VPS;
- подключение идёт по `ssh`.

### 6. Учитывать особенности хоста и ОС

Нельзя делать вид, что все среды одинаковы.

Нужно учитывать:
- Linux;
- macOS;
- client launcher paths;
- user services;
- fallback-пути, если стандартный launcher недоступен.

### 7. Иметь нормальный onboarding и reconnect

Клиент не должен каждый раз вручную угадывать:
- как подключиться;
- где startup contract;
- как переподняться после сбоя;
- как открыть новую чистую рабочую поверхность.

### 8. Поддерживать перенос длинной работы между поверхностями

Один из больших product-замыслов `Amai`:
- не терять длинную многолинейную работу;
- переносить её в новый client/runtime surface;
- не заставлять пользователя собирать всё заново руками.

### 9. Измерять пользу Amai на любых платформах

Сравнение `с Amai` и `без Amai` не должно быть привязано только к одному клиенту.

Замысел в том, чтобы видеть эффект памяти через общий platform-neutral слой.

### 10. Быть центральным слоем, а не локальной фичей

Итоговая идея здесь такая:

`Amai` — это не feature одной программы.

Это центральный слой памяти, continuity и наблюдения, который связывает:
- клиентов;
- платформы;
- хосты;
- среды выполнения;
- agent workflows.

## Третья большая идея: научные и математические слои

Эти идеи в `Amai` заложены не ради “умного вида”.

Их роль:
- объяснять;
- дисциплинировать;
- предупреждать;
- прогнозировать.

Но не подменять verified truth.

### 1. Калибровка и честная уверенность

Система должна лучше понимать:
- где она права;
- где неуверенна;
- где склонна переоценивать себя;
- где нужен fail-closed, а не красивые слова.

### 2. Проверка статистической честности

Если `Amai` говорит “стало лучше”, нужно отличать:
- реальное улучшение;
- measurement noise;
- слабую выборку;
- stale вывод.

### 3. Drift-контроль

Система должна замечать, если её поведение уехало:
- по качеству;
- по latency;
- по выбору контекста;
- по benchmark-вердиктам.

### 4. Markov / hazard слой для старения памяти

Простыми словами:

Память должна стареть не хаотично, а по объяснимым переходам.

То есть нужно понимать:
- что свежее;
- что устаревает;
- что пора перепроверять;
- что можно архивировать;
- что ещё полезно держать горячим.

### 5. Regression explain

Нужно уметь объяснить:
- почему контекст оказался полезным;
- почему память в одном случае помогла;
- почему в другом дала шум;
- какие признаки связаны с хорошим и плохим результатом.

### 6. Poisson / arrival forecast

Нужно не только видеть текущее состояние, но и заранее понимать:
- какой поток событий идёт;
- где может случиться перегруз;
- хватает ли текущей ёмкости;
- где будет pressure по очередям и event-plane.

### 7. KAN-style context-pack utility explain

Идея здесь не в “магической теореме”.

Полезная часть в том, чтобы понятнее объяснять:
- какой кусок контекста реально помог;
- какой был лишним;
- какой занял токены и внёс шум;
- какие сигналы сделали chunk полезным.

### 8. Закон: математика не выше истины

Это один из главных принципов `Amai`.

Никакая модель не имеет права сама по себе сказать:
`мы так посчитали, значит это истина`.

Математический слой может:
- объяснить;
- подсветить;
- спрогнозировать;
- предупредить;

но не имеет права самовольно переписывать verified truth.

## Четвёртая большая идея: самоконтроль и защита от самообмана

`Amai` должен не только помнить больше.

Он должен ошибаться честнее.

Из этого следуют такие требования:
- если данных мало, это должно быть видно;
- если доказательств нет, нельзя рисовать зелёный verdict;
- если новый слой ухудшает speed/accuracy/quality/truth, его нельзя quietly promote;
- если объяснение неустойчиво, это нужно surface-ить, а не прятать.

То есть `Amai` — это не только память, но и дисциплина памяти.

## Пятая большая идея: Amai как рабочая инфраструктура для агентов

Если собрать всё вместе, итоговая картина такая:

`Amai` должен дать агенту:
- память о проектах и их границах;
- память о незавершённой работе;
- структуру задач и возвратов;
- поиск по прошлым знаниям и артефактам;
- перенос работы между разными client/runtime surfaces;
- нейтральную работу через разные платформы и среды;
- explainability;
- forecast;
- careful forgetting;
- и жёсткий приоритет truth над красивыми вычислениями.

Итог:

`Amai` — это не просто память, а полная рабочая инфраструктура для агентов:
- помнить;
- продолжать;
- координировать работу между проектами и клиентами;
- объяснять своё поведение;
- прогнозировать риски;
- и не ухудшать правду ради удобства или математической красоты.


## Graph Core formal oracle R5 — current candidate (2026-11-12)

- Workbench target: `/home/art/amai-workbench/notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R5_20261112.md`.
- SHA-256: `1b58baec4222c8212ccec61dc811e552ad46dbfdeafb6f76c8f4b4d33c50545c`; 3019 lines / 219075 bytes; regular mode0600.
- Immutable R4 prefix: exact first 153,517 bytes; 50 invariants and 50 properties.
- Architect disposition: `H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_R5_ARCHITECT_DISPOSITION_20261112.md`, SHA-256 `d14b6cc3a478366c98aed2c1c7f85f40ce7f7e223efd769549cf7a40b870eae2`.
- Scope: operation-level control authority; per-sink privacy convergence and separate delivery receipts; closed TenantVisibleResult; complete S_R5 state; LIVE-only RenewPin and pre-base-read pin guard; exact cancellation receipt; Stage4A non-waiver; 0B/0C boundary; transient WMA vs durable retrieval-touch separation.
- R5 is accepted only as a candidate for H1/H2/H3 exact-hash post-audits. All properties remain NOT_RUN. No source/DB/runtime/implementation/release authority.
- R4/R3 and all reports remain immutable historical predecessors.

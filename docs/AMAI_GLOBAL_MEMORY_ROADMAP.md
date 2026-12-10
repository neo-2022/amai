# Глобальный roadmap памяти Amai

## Live Graph Core status supersession — 2026-12-10 — current chain #403–#421

This top block is the current Graph Core/R3 status and supersedes older embedded Graph Core review snapshots in this roadmap. It does not erase their historical record. The current immutable R3 correction chain is indexed by architecture-renewal/README.md and architecture-renewal/CHECKPOINT.md; detailed implementation state remains in docs/IMPLEMENTATION_STATUS.md.

- #407 H1 MODIFY P0=0/P1=0/P2=1/P3=2; H0 #408 accepts three; TaskCtl ba8c654c DONE; checkpoint rev690.
- #409 H1 MODIFY P0=0/P1=0/P2=1/P3=1; H0 #411 accepts two; TaskCtl 5cfb03bc DONE; checkpoint rev693.
- #410 H1 MODIFY P0=0/P1=0/P2=1/P3=0; H0 #412 accepts sink-egress revocation/linearization; TaskCtl c5b23730 DONE; checkpoint rev696.
- #413 H1 MODIFY P0=0/P1=0/P2=1/P3=1; H0 #414 accepts parent consume/revoke and aged-lane principal-quantum findings; TaskCtl 67b7664b DONE; checkpoint rev699.
- #415 H1 MODIFY P0=0/P1=0/P2=1/P3=2; H0 #416 accepts three findings on permit issuer, vector-credit fairness and operation/attempt identity; TaskCtl faca6c18 DONE; checkpoint rev701 completed/consistent. #415 remains MODIFY / NOT ADOPTED.
- #416 H0 technical adjudication SHA 8e51720a8e1f13da5022bc505b8b8a9a6dcd46f3d15d523172796a45b40b3efe (177 LF/26,597B/0600).
- #417 immutable successor SHA a78ddd57abadb99af86b24520b4627a6c4c71e94564377c3c18e2d4fe33daef9 (321 LF/33,192B/0600), DESIGN ONLY / NOT ADOPTED. H0 full exact read PRE=POST/ZERO_LOCK.
- H0 #418 SHA 59f89807292e37b0b25cfbafc0903ebd8ff3baf51d989a5e74001f68033e5d2b (163 LF/22,232B/0600) accepts three H1 findings on #417; #417 remains MODIFY/NOT ADOPTED.
- H1 #419 review_result a1608e4f MODIFY P0=0/P1=0/P2=1/P3=2; H0 #420 SHA d1939258a3409c963ec2de75abec4d91588ece13cae0172d362daf1655bcc099 (159 LF/23,526B/0600) accepts three findings; #419 remains MODIFY/NOT ADOPTED. TaskCtl 5ce1fbf3 DONE, H1 checkpoint rev705 completed/consistent.
- #421 immutable SHA 005c454fce2448b76d99c7684755b0fe0c20f9838ae110fe3eb02c82fa507c6f (391 LF/33,595B/0600), DESIGN ONLY / NOT ADOPTED; H0 full exact read PRE=POST/ZERO_LOCK. H1 TaskCtl AMAI-20261210-57b0136a READY/unowned; notice delivered, claim not yet confirmed; H1 checkpoint rev705 completed/consistent; exact-path ZERO_LOCK.
- Owner/evidence docket SHA de09c2d42c6d6ebf3f47433589a298113aba9a9f8fa980c672c7b330988c6463 (698 LF/103,873B/0600), 70 OPEN owner decisions. H2 #421 resource advisory 97e55616 received; H0 ACK 3867e5d3 queued. H3 #421 formal/oracle request f314d4e4 delivered; response pending.
- H2 #41 remains BLOCKED/e3/g1/rev600; H3 #332 remains strict NO RESUME/17-of-43/GLOBAL_OLD_WRITER_DRAIN UNKNOWN. Their #421 work is message-only; no protected paths or leases touched.
- No R3 source/schema/tests/proof; no benchmark/VM/DB/runtime. Gate 3 NO-GO; Stage B not accepted/qualified; POC-1 PRE-EXECUTION HOLD; Stage C excluded; Crosswalk R2 D2 201–386 PARTIAL/BLOCKED/NOT READ.

This top block supersedes older embedded Graph Core status snapshots below while preserving their historical content.


## Historical Graph Core status snapshot — 2026-12-09 — #403–#407

This block supersedes older embedded Graph Core review snapshots in this roadmap (including the historical November references to an R3 candidate SHA). It does not erase their historical record. The current review/status source of truth is `docs/IMPLEMENTATION_STATUS.md`; the current immutable R3 correction chain is indexed by `architecture-renewal/README.md` and `architecture-renewal/CHECKPOINT.md`.

- H1 #403 review_result `15cc1c9e-8b55-4c60-a24b-e3328651685b`: MODIFY P0=0/P1=0/P2=1/P3=2; H0 #404 accepts three residual corrections plus H2 message-only SRE advisory; #403 remains immutable MODIFY/NOT ADOPTED.
- H1 #405 review_result `7959be80-5c8e-4851-b88c-19b5ced9115c`: MODIFY P0=0/P1=0/P2=3/P3=3; PRE=POST/ZERO_LOCK. TaskCtl `AMAI-20261209-cabeab73` DONE after report/scope/custody-only PASS; H1 checkpoint rev687 completed. H0 technical adjudication #406 accepts all six findings; #405 remains immutable MODIFY/NOT ADOPTED.
- H0 #406 SHA `eb6183c8ec473c2b192381df51aab8297a12e5901afb8f6ea7dcf5c4f25e3aa5`; new immutable successor #407 SHA `7f3096f0f627d53447da1dbbe076c83d8b2b4bdd32f4bfd0046d966d3fc58451` (386 LF/30,928B/0600), DESIGN ONLY / NOT ADOPTED. It closes the six H1 gaps in privacy/erasure, trust, atomic reservations, fairness/source scope, telemetry privacy and namespace/reference-state contract.
- H1 #407 review_result `5ddfe63b-4283-4c35-ab77-ba2ca4d51939` MODIFY P0=0/P1=0/P2=1/P3=2; H0 #408 accepts all three findings. TaskCtl `AMAI-20261209-ba8c654c` DONE after report/scope/custody-only PASS; H1 checkpoint rev690 completed and cross-system consistency consistent. #407 remains MODIFY / NOT ADOPTED.
- New immutable #409 SHA `7d54aaca1c73e3c6ff753fab57326758edc328b116f4f6a5a0efe2ddc04c29a0` (489 LF/41,283B/0600), DESIGN ONLY / NOT ADOPTED. It integrates H1/H2/H3 conditional corrections to trust anti-rollback, identity-witness lifecycle, telemetry policy binding, atomic BudgetRoot, parent/child conservation, charge-before-work, process-instance/holder epoch, anti-Sybil fairness and composite CandidateRefSet CAS.
- H1 TaskCtl child `AMAI-20261209-5cfb03bc` is READY/unowned. H1 checkpoint rev690 completed; previous TaskCtl verified DONE; H0 notice `400dcbd3-17a3-4399-9fa4-95b5da3b8958` queued, no delivery/claim confirmation yet. H1 must review only #409 with exact PRE/POST under its own READ ONLY lease.
- Additive owner/evidence docket `notes/GRAPH_CORE_R3_OWNER_DECISION_EVIDENCE_DELTA_20261209.md` SHA `780afd3a91a432473957ec1f6b302a3c5858d8a140e1f03653a0a7096df12208` (249 LF/31,975B/0600) lists 21 OPEN owner decisions. H2/H3 message-only advisories on #407 were received; new #409 cross-review requests are queued to H2 (`d0e4d571-4def-4f73-b646-ba1d021710da`) and H3 (`71327ad1-9e4f-47f6-93c8-e728b9aa9996`). H2 #41 remains blocked; H3 #332 remains strict NO RESUME.
- R3 source implementation and proof manifest do not exist; no R3 tests have run. Gate 3 remains NO-GO; Stage B is not accepted/qualified; POC-1 remains PRE-EXECUTION HOLD; Stage C is excluded. Crosswalk R2 D2 lines 201–386 remain PARTIAL/BLOCKED/NOT READ. H2 #41 remains BLOCKED/rev600; H3 #332 remains strict NO RESUME/17-of-43. Historical SOS aggregate remains OPEN/UNKNOWN.

This block supersedes older embedded Graph Core review snapshots in this roadmap (including the historical November references to an R3 candidate SHA). It does not erase their historical record. The current review/status source of truth is `docs/IMPLEMENTATION_STATUS.md`; the current immutable R3 correction chain is indexed by `architecture-renewal/README.md` and `architecture-renewal/CHECKPOINT.md`.

- H1 exact-hash review of #403: result `15cc1c9e-8b55-4c60-a24b-e3328651685b`, MODIFY P0=0/P1=0/P2=1/P3=2, PRE=POST and ZERO_LOCK. TaskCtl `AMAI-20261209-a57eca1a` is DONE after report/scope/custody-only H0 PASS; this is not technical adoption/security sign-off.
- H0 #404 adjudication accepts the three residual corrections: lineage-wide checked CatalogEntryId/CatalogId issuance and candidate/CAS-loser lifecycle; complete cursor/page/auth-bound WorkBudget scope; mandatory fixed-width SourceRef.
- Current immutable successor #405: `architecture-renewal/405_R3_LINEAGE_SEQUENCER_VECTOR_BUDGET_HOLDER_DRAIN_AND_FAIR_COMPACTION_ERRATUM_20261209.md`, SHA-256 `1e967d6b36469257c28ce22bdb533af893cf0568382749da391ad9a484ad6caf`, 516 LF / 49,191B / mode0600. It is DESIGN ONLY / NOT ADOPTED / NOT IMPLEMENTATION AUTHORITY. H1 TaskCtl `AMAI-20261209-cabeab73` is IN_PROGRESS; checkpoint rev683 confirms full 516/516 read, exact PRE=POST, own READ lease released and ZERO_LOCK. H1 is performing static synthesis and checking the five cited official upstream sources; no review_result exists yet.
- The current design adds one lineage-wide checked sequencer and one GraphGeneration+Head CAS visibility boundary; 32-byte namespace-bound SourceRef; full cursor/page one-use WorkBudget; hierarchical WorkVector/AllocationVector pre-reservation; fair bounded per-source compaction; authenticated ProcessIncarnation LaunchBinding and complete holder/drain receipts including GPU/DMA; pinned-catalog allocation accounting and recovery headroom.
- The R3 source implementation and proof manifest do not exist. No R3 tests have run. Gate 3 remains NO-GO; Stage B is not accepted/qualified; POC-1 remains PRE-EXECUTION HOLD; Stage C is excluded. Crosswalk R2 D2 lines 201–386 remain PARTIAL/BLOCKED/NOT READ. H2 #41 remains BLOCKED/rev600; H3 #332 remains strict NO RESUME/17-of-43. Do not let the historical design snapshots below override the live status source.

## Зачем нужен этот документ

Сейчас в проекте уже есть несколько сильных документов:
- `README.md`
  - продуктовая картина и базовое объяснение, что такое `Amai`;
- `docs/AMAI_SYSTEM_OVERVIEW.md`
  - единая human-readable картина того, что `Amai` такое целиком:
    память, continuity, задачи, интеграции, платформы, ОС/host слой и scientific advisory
    contour;
- `docs/ARCHITECTURE.md`
  - слои, source of truth, retrieval laws, `ExecCtl` baseline;
- `docs/OPERATIONS.md`
  - как любой новый слой должен доказываться, проверяться и fail-closed защищаться;
- `docs/TOKEN_LEDGER.md`
  - как честно считать экономию и не смешивать truth с красивыми цифрами;
- `docs/AMAI_COMPARE_EXPERIMENT_PLAN.md`
  - как честно сравнивать `с Amai` и `без Amai`;
- `docs/AMAI_TASK_TREE_PLAN.md`
  - как развить task-memory в нормальное дерево или граф задач.

Проблема не в том, что этих планов мало.

Проблема в том, что без общего roadmap они легко начинают восприниматься как отдельные миры.

И даже при наличии roadmap новый агент всё ещё может сузить картину проекта до одного контура,
если не поднимет сначала `docs/AMAI_SYSTEM_OVERVIEW.md`.

Этот документ нужен затем, чтобы:
- ничего не потерять;
- не смешать уровни системы;
- видеть, что является базой, а что надстройкой;
- понимать, в каком порядке это реально внедрять.

## Главный вывод

`Amai` не должна развиваться как одна большая “память всего подряд”.

### Сквозная архитектура Graph Core — не отдельный этап roadmap

Graph Core проходит через несколько стадий memory fabric одновременно; его нельзя сводить только к Stage 3 task graph. Пять доменов остаются отдельно авторитетными: canonical memory-item truth, adjunct retrieval neighborhood, task commitments/dependencies, source/evidence/provenance и structural code graph. Между ними допустимы только typed, revisioned references и явные admission rules. PostgreSQL остаётся canonical truth, Qdrant/SQLite — производными ускорителями, S3 — artifact plane, NATS — event/feed plane, ExecCtl — единственным владельцем task/lease/control.

Сквозной dependency order: ontology/admission и source lineage → seed-only authorization → private bounded candidate scan → exact edge/endpoint/intermediate authorization → evidence-use admission → bounded one-shot SQL или, только для retained cross-request projections, durable outbox/feed с contiguous per-partition cursors и complete commit-group proof → DOD/SoA → segmented CSR + ordered delta/tombstones → versioned local compaction, atomic target publication, reader pin/reclaim → measured Amai-owned scalar/SIMD/sparse-algebra kernels and optional GPU kernels; no external graph library backend. Этот порядок связывает Stage 1 scope/identity, Stage 2 typed envelope/provenance, Stage 3 commitment graph, Stage 4 restore, Stage 5 semantic/temporal memory, Stage 6 multi-agent isolation и Stage 9 forgetting/consolidation; он не отменяет nor renumbers эти стадии.

Online associative activation — часть memory path, но она не является доказательством истины: incoming token/sentence may activate a bounded candidate neighborhood only under current scope/policy/deletion, provenance, factual-time and relation/evidence sufficiency. Unknown/expired evidence abstains; implicit recall, similarity or co-occurrence cannot create a durable fact or touch.

The compute contract is tied to the whole Amai resource envelope. See [Graph Core, Compute and Adaptive Resource Model](GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md): Memory Core remains canonical truth; Graph Core provides typed graph representation/operators; WMA is the online transient activation path; scientific methods consume versioned admitted cuts. The target CPU-only path is complete, GPU is an optional runtime-discovered accelerator, and AGOP chooses plans only after semantic and resource-feasibility checks. The target Resource Governor shares one adaptive parent budget across application processes and data-service containers and reduces Amai's own work/concurrency as external pressure rises. Critical pressure may shrink interactive search budgets and produce PARTIAL/DEFERRED outcomes without changing truth or evidence semantics.

Current design register and exact review state are summarized in docs/IMPLEMENTATION_STATUS.md; detailed fingerprints reside in the frozen integration register, immutable R1, R2 V2 and R3 correction candidate. R2 V2 H1/H2/H3 exact-hash audits are accepted. R3 candidate SHA bc5bb1af...48dac7a remains frozen. H2 result 087905be and H3 supplement 98c9ea65 confirm one shared P2 for Mode A effect-caller/delegation binding. H1 exact-hash result bff58e6e adds a separate P2 for H3 five-delta evidence traceability. Original f7e08ad5 full UUID/ACK are unrecoverable; replacement re-attestation 8e92f8f1-58a1-43b0-8e18-4c85f4da90bf has separate architect ACK c53ed6df-5e32-4f04-927c-5b42e30b9fea. R4 cites replacement and original-ID limitation. H3 base 974c55bf has P3=1 (lower class × BEYOND_USE OWNER_UNKNOWN). R3 remains immutable. R4 candidate SHA b28cae8e48290fe1f77c7e7e7dfd277176912414e2bdb6fc60d3d790c49e8c88 (111 lines/11,712 bytes/mode0600) adds the two R3 P2 corrections. H3 exact-hash post-audit a8b1dc9f is accepted (P0/P1/P2=0/P3=1 OWNER_UNKNOWN). R4 final adjudication: H1 0c1f18b2 and H3 a8b1dc9f accept with P0/P1/P2=0; P3-01 lower completion class × BEYOND_USE OWNER_UNKNOWN carried. H2 7a815900's source-verification P3 is closed by supplemental result ad590ed6 after H3 direct source note 8eeb9bbd; H2 updated P0/P1/P2/P3=0. All three role audits reconciled; R4 accepted as immutable DESIGN-ONLY successor. A separate H2 actor/claim-holder P2 ef1db418 is not the effect-caller P2 087905be corrected by R4. H1 security result 81fc799e found R3 §8 partial: the and/or holder/capability wording permits a same-key holder substitution ambiguity (H1/C1 → H2/C1 under a digest-only comparison). No runtime exploit is claimed. H1 report SHA b614a77b2de416f9cb9c5aa0cc68bc4f7d8bdea374285d0813dfa8eefe7d8e76. A narrow R5 pre-review proposal is created (not frozen), workbench file notes/GRAPH_CORE_HOLDER_BINDING_R5_PRE_REVIEW_20261112.md, SHA 7633b9d46ecc4874d7620a2af0fd51f203bbe35df7e2ea32e48c3f935d170b3a. H2 consistency/SRE request 14ff4631 and H3 formal request 3a60810a are queued on existing permanent tasks. Exact PRE=POST and bounded windows 1–80/81–155. No R5 immutable candidate before results/adjudication. R3/R4 stay frozen. Final workbench adjudication: GRAPH_CORE_R4_POSTAUDIT_FINAL_ADJUDICATION_20261112.md, SHA cd2c54b7a2e927e3cd3c96fe0fc963b1aeca70394b3a4994a6876f42e3490e42. A2 prefix_blocking selected after DOD §5.2.1 inspection; no new cursor. R2/R3/R4 remain DESIGN ONLY with no implementation/proof authority. Graph Core remains DESIGN ONLY: Phase 0 not passed, all ODD/G gates remain open/blocked as recorded in status.


Правильная цель:
- не один `task tree` вместо всей системы;
- и не один `retrieval store` вместо памяти;
- а модульная память, где каждый слой отвечает за своё.

Простыми словами:
- задачи;
- факты;
- временная история;
- правила;
- восстановление рабочего состояния;
- измерение пользы;
- debug и trust

должны быть связаны, но не смешаны в одну кучу.

## Главный продуктовый закон

Для `Amai` уже зафиксирована формула, которую нельзя нарушать:

- скорость;
- точность;
- качество;
- правдивость.

Это не четыре независимые “хотелки”.
Это единый non-regression contract проекта.

Простое правило:
- нельзя усиливать одну из этих осей ценой тихой деградации другой;
- нельзя покупать экономию памяти ценой правды;
- нельзя покупать скорость ценой точности;
- нельзя покупать удобство ценой качества;
- нельзя покупать богатую память ценой ложного восстановления контекста.

То есть:
- baseline проекта не должен деградировать;
- новые слои памяти, retrieval, procedural memory, benchmark/UI и optimisation-path имеют право только:
  - сохранять текущий уровень;
  - или улучшать его;
- если слой не может это доказать, он не считается готовым к promotion.

## Дополнительный закон: Tokenomics не конкурирует с памятью

Память и retrieval — главный продуктовый контур Amai. Tokenomics, token-budget отчётность, pricing, provider reconciliation, forecasts и финансовые расчёты относятся к отдельной аналитической системе вне Memory Core.

Обычная работа памяти не должна выполнять tokenomics расчёты, вызывать provider API, читать/писать token-budget caches/ledger, отправлять callbacks/queue/IPC или ждать аналитический сервис. Sidecar имеет отдельный runtime, хранение, workers, resource limits и credentials. Его остановка, перегрузка или отсутствие не меняет результат, latency или доступность memory operations. Экономические метрики не участвуют в retrieval ranking, memory truth, trust, graph/ExecCtl или составе возвращаемого context pack.

Целевая архитектура и этапы разработки: [TOKENOMICS_SIDECAR_ARCHITECTURE.md](TOKENOMICS_SIDECAR_ARCHITECTURE.md). Исторический [TOKEN_LEDGER.md](TOKEN_LEDGER.md) остаётся reference для старых полей и миграции, но не является target specification. Его старые headline KPI и расчётные слои не считаются обязательным продуктовым контрактом без нового обоснования.

## План materialization non-regression contract

Этот закон нельзя оставлять как красивую формулировку.
Для `Amai` он должен исполняться как пошаговый upgrade-plan.

Любой новый слой или upgrade-path обязан идти в таком порядке:

1. Сначала зафиксировать baseline затронутого контура.
   - Что является текущей truth-моделью?
   - Какие speed/accuracy/quality/truth метрики уже materialized?
   - Какие proof, benchmark, dashboard-card или raw-result lane уже authoritative?
2. Затем явно назвать ось риска.
   - Что именно можно испортить этим изменением:
     - скорость;
     - точность;
     - качество;
     - правдивость;
     - isolation / continuity / dashboard truth, если они тоже задеты.
3. Затем выбрать полный proof bundle, а не один удобный тест.
   - Stage-local harness.
   - Companion non-regression harness для соседних осей.
   - Dashboard-check или raw-result check, если contour публикуется наружу.
4. Только после этого менять код, schema, contract, UI или runtime.
5. После изменения обязательно сверять две вещи:
   - не улучшили ли одну ось ценой тихой деградации другой;
   - не превратился ли projection или benchmark surface в источник ложной истины.
6. Promotion разрешён только в одном из двух случаев:
   - baseline сохранён;
   - baseline улучшен и это доказано measured contour-ом.
7. Если доказательства нет, слой остаётся:
   - в draft;
   - в experimental;
   - в pending_approval;
   - или в internal-only contour;
   но не promoted.

Простая operational формула:
- `фиксируем baseline -> называем риск -> выбираем полный proof bundle -> вносим change -> проверяем non-regression -> только потом promotion`

## Легенда качества требований

Чтобы большие списки были однозначными:
- `REQUIRED` — обязательный элемент, без него этап не считается готовым;
- `SHOULD` — обязателен по умолчанию, но может быть отложен только с явной фиксацией причины в `IMPLEMENTATION_STATUS.md`;
- `OPTIONAL` — допустим как расширение, не блокирует прохождение этапа.
Если список не помечен, считать его `REQUIRED` по умолчанию.

## Что именно нужно доказывать перед promotion

Чтобы новый слой считался честно готовым, агент обязан показать:

### 1. Speed non-regression

- latency / throughput / load contour не просел без явного и принятого контракта;
- expensive fallback не стал новым default path;
- rebuild / optimize / cold-start phase не выдаётся за steady-state результат.

### 2. Accuracy non-regression

- retrieval не теряет correctness ради скорости;
- benchmark summary не скрывает слабые профили и не выдаёт best-case за систему целиком;
- stale или partial result не показывается как success.

### 3. Quality non-regression

- UX/UI не деградирует до noisy, misleading или нечитаемого surface;
- supportability, rollback и manual debug path не стали хуже;
- новый слой не делает проект труднее для следующего инженера.

### 4. Truth non-regression

- source of truth не подменён derived projection-слоем;
- memory-layer не создаёт ложного восстановления контекста;
- экономия памяти, агрессивный forgetting или удобный shortcut не скрывают и не уничтожают истину.

Если хотя бы один из этих четырёх пунктов не доказан,
слой не готов к promotion даже если локально “всё работает”.

## Что уже зафиксировано и не должно переизобретаться заново

Это locked-решения для следующего инженерного этапа.

Когда начнётся код, нельзя снова открывать спор по этим пунктам, как будто они ещё не решены.
Любое утверждение формата «уже» в этом документе считается валидным только после сверки с `IMPLEMENTATION_STATUS.md` и `IMPLEMENTATION_GATES.md`.

### Locked-решение 1. Основа task-memory теперь graph-first

- `task tree` больше не считается source of truth;
- основа task-memory = `commitment_graph`;
- дерево, если понадобится, может быть только производным видом из графа.

### Locked-решение 2. Общая память остаётся модульной

Мы уже решили, что нельзя сводить всё к одному task-store.

Зафиксированные слои:
- `Identity / Scope Plane`
- `Immutable Interaction Log`
- `Continuity / Working-State Plane`
- `Commitment / Task Graph`
- `Semantic Memory`
- `Temporal Memory`
- `Procedural Memory`
- `Policy / Trust Plane`
- `Restore Composer Plane`
- `Evaluation / Governance Plane`

### Locked-решение 3. Scope model обязателен до graph-ядра

Перед расширением task-memory должны существовать:
- scope-уровни;
- динамические права;
- `project_link`;
- `import_packet`;
- `borrowed/unverified` flow;
- `default_deny`.

### Locked-решение 4. Время и порядок событий обязательны

Нельзя надеяться только на один `timestamp`.

Для truth-layer и graph-memory уже зафиксировано:
- `observed_at`
- `recorded_at`
- `valid_from / valid_to`
- `last_verified_at`
- `ingest_seq`
- `object_version`
- `causation_id`
- `correlation_id`

### Locked-решение 5. Слабые связи не переписывают truth

Связи вроде:
- `semantically_related_to`
- `shares_context_with`
- `maybe_duplicate_of`
- `maybe_resumes`

являются только подсказками и не имеют права сами переписывать:
- `resumes`
- `duplicates`
- `depends_on`
- другие сильные truth-связи.

### Locked-решение 6. Procedural memory для Amai не может быть text-only

Для `Amai` уже зафиксировано:
- procedural memory не хранится как обычная заметка;
- durable skill должен быть исполнимым объектом;
- у него должны быть:
  - trigger conditions;
  - preconditions;
  - execution steps;
  - stop conditions;
  - forbidden conditions;
  - expected outcome.
- skill не может стать shared/verified только по одному локальному успеху;
- skill promotion всегда проходит через evaluator/trust contour;
- append-only procedural memory запрещена.

## Что делать перед первым кодовым этапом

Перед началом реализации нужно не “вспоминать с нуля”, а пройти короткий preflight:

1. Прочитать этот roadmap.
2. Прочитать [AMAI_TASK_TREE_PLAN.md](AMAI_TASK_TREE_PLAN.md) как частный план по graph/task memory.
3. Не открывать заново спор по locked-решениям выше.
4. Брать следующий этап по порядку, а не перепрыгивать через scope/provenance/temporal base.
5. После каждого большого подшага сразу делать proof и тесты.

Простыми словами:
- нет, при кодинге не нужно заново всё придумывать;
- нужно брать уже зафиксированные решения как контракт;
- и кодить по ним поэтапно.

## Что уже нельзя потерять

Ниже то, что уже является сильной стороной проекта и не должно быть сломано новой архитектурой.

### 1. `PostgreSQL` как source of truth

Это уже правильно.

Нельзя откатываться к модели, где:
- truth живёт в UI;
- truth живёт только в векторной базе;
- truth живёт в transcript и постфактум угадывается из чата.

### 2. `Qdrant` как ускоритель, а не истина

Это тоже уже правильно.

Поиск по смыслу нужен, но он не должен решать:
- что реально существует;
- к какой ветке относится задача;
- какой проект authoritative.

### 3. `continuity + working-state + ExecCtl`

Это уже очень сильный контур.

Нельзя его выкидывать только потому, что сверху хочется сделать более широкую memory fabric.

Нужно сделать наоборот:
- новая архитектура должна расти поверх него.

### 4. `startup/restore` как обязательный front door

Это одна из лучших частей проекта.

Нельзя возвращаться к модели:
- “пользователь сам должен каждый раз поднимать память”.

### 5. `proof-driven` рост

Это основной закон проекта:
- сначала machine-readable;
- потом proof/evidence;
- потом user-facing.

Новый global roadmap обязан подчиняться этому же закону.

### 6. `tokenonomics truth`

`TOKEN_LEDGER` и live/proof separation нельзя ломать.

Любой новый memory-layer не имеет права:
- портить live lane;
- мешать честному измерению `с Amai` / `без Amai`;
- подмешивать engineering traffic в product cards.

## Как теперь правильно называть общую цель

Общая цель не “идеальное дерево задач”.

Общая цель:
- `Amai Memory Fabric`

Простыми словами:
- большая связанная система памяти;
- внутри которой есть несколько модулей;
- и task-memory только один из них.

## Главные модули будущей памяти

Ниже не “дальняя фантазия”, а целевая структура, в которую уже укладываются текущие документы проекта.

### 1. Identity / Scope Plane

Этот модуль отвечает на вопрос:
- кто работает;
- в каком проекте;
- в каком контуре;
- что можно читать;
- что можно писать;
- что нельзя смешивать.

Сюда относятся:
- будущий `tenant`, если у памяти появится настоящий multi-org contour;
- `workspace`;
- `project_code`;
- `project_link`;
- `agent_scope`;
- будущие `agent_role`, `team`, `access_policy`, `retention_policy`, `sensitivity_policy`;
- `namespace_code`;
- `session_id`;
- `visibility_scope`.

Это первый слой, потому что без него любая memory system начнёт течь между проектами и агентами.

### 2. Immutable Interaction Log

Это сырой append-only след.

Сюда входят:
- сообщения;
- tool calls;
- tool outputs;
- handoff;
- raw runtime observations;
- artifact refs.

Его задача:
- хранить сырое основание для всего остального.

Нельзя строить серьёзную память без сырого следа.

### 3. Continuity / Working-State Plane

Это то, что в проекте уже очень хорошо сделано.

Он отвечает за:
- продолжение работы;
- startup;
- restore;
- current goal;
- next step;
- active files;
- recent actions.

Этот слой должен остаться ядром оперативной continuity.

### 4. Commitment / Task Graph

Это и есть развитие текущего `ExecCtl / task-memory`.

Сюда относятся:
- обязательства;
- планы;
- подзадачи;
- блокировки;
- зависимости;
- ownership;
- leases;
- resume-obligations.

Текущий `task tree` должен вырасти именно сюда.

Важно:
- внутренне это должен быть граф обязательств;
- в UI он может показываться как дерево, если так удобнее.

### 5. Semantic Memory

Это слой фактов и сущностей.

Он отвечает за:
- устойчивые project facts;
- профили;
- связи;
- кодовые и документные знания;
- knowledge updates.

Это не task-memory.
Это память “что известно”.

### 6. Temporal Memory

Это слой истории по времени.

Он отвечает за:
- прошлые чаты;
- exact time lookup;
- прошлые шаги;
- что было истинно когда.

Это уже есть в зачатке через temporal lookup и enriched thread index.

### 7. Procedural Memory

Это память “как лучше делать”.

Сюда должны попасть:
- playbooks;
- skill cards;
- удачные workflow;
- repair sequences;
- failure patterns.

Сейчас этот слой ещё не materialized как first-class память.

Важно:
- это не архив прошлого;
- это память о переиспользуемом способе действия;
- она не должна жить вперемешку с task-memory.

Простыми словами:
- task-memory отвечает на вопрос `что делаем`;
- procedural memory отвечает на вопрос `как это лучше делать`.

Почему этот слой у нас уже зафиксирован:
- `ProcMEM` показывает полезную для `Amai` идею переводить опыт не в длинный эпизодический рассказ, а в исполнимый skill с условиями:
  - когда активировать;
  - как выполнять;
  - когда завершать.
- `ReMe` полезен для нас не как “ещё одно хранилище”, а как напоминание, что procedural memory нельзя делать append-only архивом:
  - нужен distillation;
  - нужен context-adaptive reuse;
  - нужен utility-based refinement.
- `TAME` важен для `Amai` тем, что skill-memory нельзя развивать только по полезности:
  - нужен evaluator contour;
  - нужен trust-state;
  - нужен отдельный контур, который может тормозить плохую эволюцию памяти.

Итог для `Amai`:
 - ссылки на ProcMEM/ReMe/TAME фиксируются в [docs/REFERENCES.md](docs/REFERENCES.md) и считаются `concept-only`, пока не добавлены официальные источники.
- мы не храним procedural memory как обычную заметку;
- мы делаем её как управляемый объект с lifecycle, evidence и trust;
- и не позволяем shared procedural memory расти без проверки.

### 8. Policy / Trust Plane

Это слой правил, ограничений и trust state.

Он отвечает за:
- доступ;
- безопасность;
- compliance;
- quarantine;
- verification state;
- sensitivity;
- cross-project transfer rules.

Без него multi-agent memory будет опасной.

Что здесь должно быть зафиксировано сразу:
- `trust_state`
  - `raw`
  - `proposed`
  - `verified`
  - `disputed`
  - `deprecated`
  - `quarantined`
- `source_trust_score`
  - насколько надёжен сам источник, из которого вырос memory object;
  - это отдельный сигнал, который не равен итоговой `verification_state`.
- `sensitivity_class`
  - `public`
  - `internal`
  - `restricted`
  - `secret_like`
- `secret_redaction_policy`
  - память не должна сохранять токены, ключи, пароли и похожие секреты в открытом виде;
  - такие данные либо редактируются, либо не проходят в durable write вообще.
- `quarantine_store`
  - подозрительные memory items и подозрительные import-пакеты не исчезают тихо;
  - они уходят в отдельный quarantine contour с audit trail.
- `delete/forget path`
  - у системы должен быть отдельный управляемый путь забывания и удаления;
  - forgetting не должен быть просто побочным эффектом compaction.
- `write_allowlist` для shared procedural memory
  - не любой агент и не любой вывод может писать в общий procedural pool.
- `cross_project_writeback_requires_approval`
  - cross-project import не может тихо превращаться в локальную verified truth без явной проверки и разрешения.

Простое правило:
- долговременная память должна быть не только полезной, но и безопасной;
- если объект памяти нельзя безопасно показать, безопасно переиспользовать или безопасно перенести между scope, он не должен автоматически становиться shared truth.

### 9. Restore Composer Plane

Это слой быстрых срезов.

Он должен собирать:
- `chat_start_restore`;
- `working_state_restore`;
- будущий `workspace_restore_pack`;
- быстрые resume candidates;
- blocked/waiting items;
- recent episodic traces;
- relevant skills/procedures;
- policy overlay;
- permission summary;
- relevant facts;
- relevant tasks;
- relevant artifacts.

Это не truth-source.
Это быстрый готовый рабочий пакет.

### 10. Evaluation / Governance Plane

Этот слой отвечает за:
- proof;
- benchmark;
- memory quality;
- wrong-link rate;
- cross-project leak rate;
- duplicate rate;
- stale-memory failures;
- observability;
- safety alerts.

Сюда же естественно встраивается compare-plan.

## Как текущие документы вкладываются в эту картину

### `README.md`

Это продуктовый верхний слой.

Он должен продолжать объяснять человеку:
- что такое `Amai`;
- зачем она нужна;
- как она продолжает работу;
- как она не теряет проектную линию.

### `docs/ARCHITECTURE.md`

Это документ по фундаменту.

Он уже покрывает:
- слои хранения;
- retrieval laws;
- project identity;
- `ExecCtl` baseline;
- benchmark control plane.

Его нужно расширять в сторону полной memory fabric.

### `docs/OPERATIONS.md`

Это документ по operational truth.

Он должен оставаться законом:
- любой новый слой обязан иметь proof;
- gate;
- reconcile;
- degrade matrix;
- incident path.

### `docs/TOKEN_LEDGER.md`

Это отдельный truth-module.

Он отвечает не за память задач, а за честную оценку цены и пользы.

Любой новый memory-layer должен быть совместим с ним.

### `docs/AMAI_TASK_TREE_PLAN.md`

Это не общий memory master plan.

Это план по модулю:
- `Commitment / Task Graph`.

Его не нужно отменять.
Его нужно поставить на правильное место в общей системе.

### `docs/AMAI_COMPARE_EXPERIMENT_PLAN.md`

Это тоже не общий memory plan.

Это план по модулю:
- `Evaluation / Governance Plane`
- с user-facing dashboard compare surface.

## Какой должен быть глобальный порядок внедрения

Ниже не “всё, что когда-нибудь хотелось бы сделать”, а зависимая цепочка.

Каждый следующий этап опирается на предыдущий.

### Канонический порядок для Amai

Для `Amai` теперь зафиксирован именно такой порядок:

1. новая общая модель memory fabric;
2. scope / identity control plane;
3. typed memory envelope + provenance;
4. commitment / task graph;
5. ранний procedural seed contour;
6. workspace restore pack;
7. semantic + temporal memory strengthening;
8. multi-agent shared/private memory;
9. compare + benchmark plane;
10. full procedural memory;
11. forgetting / consolidation / pruning;
12. governance / safety / evaluator loop.

### Карта соответствия этапов

Чтобы избежать путаницы между списком 1–12 и именованными этапами:
- Этап 0 = пункт 1 (новая общая модель memory fabric).
- Этап 1 = пункт 2 (scope / identity control plane).
- Этап 2 = пункт 3 (typed memory envelope + provenance).
- Этап 3 = пункт 4 (commitment / task graph).
- Этап 3A = пункт 5 (ранний procedural seed contour).
- Этап 4 = пункт 6 (workspace restore pack).
- Этап 5 = пункт 7 (semantic + temporal memory strengthening).
- Этап 6 = пункт 8 (multi-agent shared/private memory).
- Этап 7 = пункт 9 (compare + benchmark plane).
- Этап 8 = пункт 10 (full procedural memory).
- Этап 9 = пункт 11 (forgetting / consolidation / pruning).
- Этап 10 = пункт 12 (governance / safety / evaluator loop).

Это важно не просто как красивый список.

Это значит:
- нельзя перепрыгивать через `scope` и `provenance`, а потом пытаться строить честный graph;
- нельзя откладывать procedural memory до самого конца как “когда-нибудь потом”;
- нельзя запускать full self-evolving procedural layer раньше, чем появились truth, provenance и graph base.

### Два обязательных практических правила внедрения

#### 1. У каждого этапа должен быть stage gate

Нельзя считать этап “примерно готовым”.

Перед переходом дальше у этапа обязаны быть:
- machine-readable контракт;
- maintainability/change-safety gate для значимого изменения;
- passing machine-readable sync guard для значимого обновления `IMPLEMENTATION_STATUS.md`;
- passing machine-readable closure guard для checkbox значимого этапа;
- proof или набор proof-тестов;
- если для этапа уже есть готовый benchmark/proof harness, он обязателен к использованию раньше любых ad-hoc локальных проверок;
- stage-close запрещён, пока не прогнан весь уже materialized и подходящий benchmark/proof bundle этого этапа;
- одного blocking-proof недостаточно;
- если изменение задело соседний shared contour (`speed / accuracy / isolation / truth / dashboard / continuity`), companion non-regression harness для него тоже обязателен;
- benchmark/regression-проверка по четырём осям проекта:
  - скорость;
  - точность;
  - качество;
  - правдивость;
- ручная проверка пользовательского эффекта;
- debug/fix после найденных недостатков;
- повторная проверка после исправлений;
- список известных ограничений;
- явное решение: `готово к следующему этапу` или `нет`.
- обновлённый [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md), чтобы любой агент видел актуальный статус без перелопачивания всего корпуса.

И ещё один жёсткий закон stage gate:
- если benchmark или proof показывает деградацию хотя бы по одной из четырёх осей, этап не закрывается;
- сначала обязателен root-cause разбор:
  - что именно просело;
  - это реальная регрессия или measurement noise;
  - какой слой её вызвал;
- затем обязательны:
  - восстановление baseline или явное исправление регрессии;
  - повторный proof/benchmark;
  - только после этого можно обсуждать закрытие этапа.

#### 2. У каждого этапа должен быть migration и kill-switch план

Нельзя включать новый memory-layer как безусловную замену старого поведения.

Для каждого значимого этапа нужно сразу описывать:
- как он включается рядом со старым контуром;
- как обновляются собственные и внешние зависимости, model/runtime artifacts, persisted schemas, API/protocol contracts и materialized projections; source SHA/версия приложения сами по себе не доказывают совместимость уже сохранённых данных;
- какие semantic-impact изменения требуют нового generation/fingerprint и bounded backfill, а какие являются runtime-only с доказанной обратной совместимостью;
- как старое поколение остаётся пригодным для rollback при продолжающихся изменениях источника (dual-write, durable replay/watermark или catch-up), а не просто хранится как устаревшая копия;
- как сравнить старое и новое поведение;
- как откатиться без потери truth;
- какой feature flag или kill-switch выключает новый слой;
- какие данные materialized параллельно, а какие уже authoritative.

Простыми словами:
- сначала добавляем новый слой безопасно;
- потом доказываем, что он не ломает baseline;
- только после этого переводим его в normal path.
- и после этого обязательно обновляем живой status snapshot для следующего незнакомого агента.

## Этап 0. Зафиксировать новую общую модель

Что делаем:
- официально признаём, что `Amai` идёт в сторону memory fabric;
- `AMAI_TASK_TREE_PLAN.md` остаётся планом по task-memory, а не по всей памяти;
- compare-plan остаётся eval/dashboard модулем;
- `ARCHITECTURE.md` получает новую общую карту модулей.

Что нельзя потерять:
- существующий `continuity` baseline;
- existing startup contract;
- current `ExecCtl` lane;
- truth-source laws.

Проверка после этапа:
- документы больше не спорят между собой;
- у каждого документа есть своё место;
- понятно, что task-tree не равен всей памяти.

## Этап 1. Scope и identity control plane

Это первый настоящий строительный этап.

Что делаем:
- расширяем current identity model до полного scope plane;
- добавляем:
  - workspace;
  - agent visibility;
  - project links;
  - cross-project transfer rules;
  - quarantine/import states.

Ниже фиксируется минимальный целевой набор scope-уровней:

- `agent_private`
  - память видна только одному агенту или его личному рабочему контуру.

- `team_shared`
  - память видна ограниченной группе агентов одной команды.

- `project_shared`
  - память доступна агентам внутри одного проекта.

- `cross_project_linked`
  - память может использоваться между явно связанными проектами.

- `org_global`
  - память доступна на уровне всей организации, но только для очень узких типов данных:
    - общих правил;
    - утверждённых процедур;
    - безопасных глобальных справочников.

- `quarantine`
  - память изолирована до проверки.

- `imported`
  - память пришла извне или из другого проекта и ещё не стала полноценной локальной truth-записью.

Важно:
- unrelated projects по умолчанию вообще не видят память друг друга;
- `cross_project_linked` допускается только через явный `project_link`;
- `org_global` не должен становиться свалкой всех фактов подряд.

### Какие права нужны кроме самой видимости

Одной видимости мало.

Нужно сразу закладывать динамические права:

- `can_read`
  - можно ли читать объект памяти;

- `can_write`
  - можно ли создавать или менять запись;

- `can_link`
  - можно ли создавать связи с другими объектами;

- `can_import`
  - можно ли импортировать объект из другого проекта;

- `can_promote`
  - можно ли перевести объект из `borrowed/unverified` в нормальную проверенную запись;

- `can_share_further`
  - можно ли передавать объект ещё дальше;

- `can_archive`
  - можно ли убирать в архив;

- `can_delete`
  - можно ли физически удалять;

- `can_quarantine`
  - можно ли отправить объект в карантин;

- `can_approve_transfer`
  - можно ли одобрить межпроектный перенос.

Простое правило:
- scope говорит, где объект вообще живёт;
- права говорят, что именно с ним можно делать.

### Что ещё обязательно нужно добавить в этот блок

Чтобы scope-model был не декоративным, а рабочим, в плане ещё должны быть такие вещи:

- `default_deny`
  - если правило явно не разрешает доступ или перенос, значит он запрещён;
  - нельзя делать permissive fallback.

- `object_class`
  - разные типы памяти должны иметь разные базовые правила:
    - задача;
    - факт;
    - артефакт;
    - policy;
    - процедура;
    - raw log;
    - benchmark evidence.

- `project_link_type`
  - у связи проектов должен быть не просто факт наличия, а тип:
    - `same_client`
    - `shared_codebase`
    - `depends_on`
    - `knowledge_may_transfer`
    - `forbidden_transfer`
    - `legal_boundary`

- `borrowed_status lifecycle`
  - imported-память должна явно проходить стадии:
    - `borrowed`
    - `unverified`
    - `verified_local_copy`
    - `rejected`
    - `expired`

- `revoke / rescope path`
  - если доступ был ошибочно дан, память или связь должны уметь:
    - потерять старый scope;
    - уйти в quarantine;
    - получить новый scope;
    - оставить audit trail.

- `human override trail`
  - любое ручное одобрение или запрет должно оставлять след:
    - кто;
    - когда;
    - почему;
    - что именно изменили.

- `policy precedence`
  - нужно зафиксировать, кто сильнее:
    - global policy;
    - org policy;
    - project policy;
    - object-specific restriction.

- `scope-aware tests`
  - этот блок нельзя считать готовым без тестов на:
    - leak между unrelated projects;
    - illegal import;
    - illegal promotion;
    - read allowed / write denied;
    - quarantine path;
    - revoke path.

Простыми словами:
- мало назвать scope;
- мало назвать права;
- ещё нужно описать, как они включаются, запрещаются, проверяются и отменяются.

### Как должен выглядеть контролируемый межпроектный перенос

Кросс-проектный перенос не должен идти через “поиск по похожему тексту”.

Правильная модель:
- сначала находится кандидат;
- затем проверяется `project_link`;
- затем формируется `import_packet`;
- и только после этого знание может попасть в другой проект как borrowed/unverified.

Минимальный `import_packet` должен хранить (REQUIRED):
- `import_packet_id`
- `source_project_code`
- `target_project_code`
- `allowed_by_project_link`
- `transfer_policy_id`
- `memory_object_ids`
- `artifact_refs`
- `reason`
- `imported_by_agent_scope`
- `imported_at`
- `trust_state`
- `verification_state`
- `borrowed_status`
- `can_promote_after_verification`

Простыми словами:
- нельзя просто “читать всё везде”;
- сначала связь проектов;
- потом controlled import;
- потом отдельная проверка;
- и только потом локальная правда.

Почему это раньше task-tree:
- без этого multi-agent и multi-project memory будет путать границы.

### Что ещё должно быть first-class в project graph

Кроме `workspace / project / project_link` нужно сразу держать в голове ещё два объекта:

- `shared_asset`
  - общий артефакт, компонент, документ или dependency, который реально используется несколькими проектами;

- `transfer_policy`
  - формальная политика, которая говорит:
    - что можно переносить;
    - в какой scope;
    - с какими ограничениями;
    - кто это может approve.

Простыми словами:
- `project_link` говорит, что связь между проектами вообще существует;
- `transfer_policy` говорит, что именно по ней можно делать;
- `shared_asset` фиксирует общую реальность, а не просто похожесть текста.

Какие частные задачи сюда входят (REQUIRED):
- закрепить `project_link` model;
- ввести visibility scopes;
- зафиксировать exact scope levels и их смысл;
- зафиксировать динамические права поверх видимости;
- описать import packet и borrowed/unverified flow;
- описать правила для связанных и несвязанных проектов;
- запретить free semantic mixing.

Проверка после этапа:
- unrelated projects fail-closed изолированы;
- linked projects читаются только по явной policy;
- cross-project knowledge идёт только через import packet;
- borrowed/unverified память не притворяется локальной truth;
- будущие memory items знают свой scope.

## Этап 2. Typed memory envelope + provenance

Что делаем:
- вводим общий envelope для durable memory objects;
- добавляем provenance, verification, temporal validity.
- сразу закладываем temporal ordering model:
  - `observed_at`;
  - `recorded_at`;
  - `valid_from / valid_to`;
  - `last_verified_at`;
  - `ingest_seq / object_version / causation_id / correlation_id`.

Это нужно для:
- semantic memory;
- task memory;
- future procedural memory;
- cross-project imports.
- параллельной работы многих агентов без временных накладок.

Какие частные задачи сюда входят (REQUIRED):
- `memory_id`;
- `memory_type`;
- `scope_type`;
- `workspace_id`;
- `project_id`;
- `owner_agent_id`;
- `visibility`;
- `sensitivity_class`;
- `truth_state`;
- `trust_state`;
- `verification_state`;
- `created_at`;
- `source_event_ids`;
- `artifact_refs`;
- `message_refs`;
- `evidence_span`;
- `derivation_kind`;
- `valid_from / valid_to`;
- `supersedes / conflicts_with`.
- `utility_score`;
- `freshness_score`;
- `retention_class`;
- `ttl`;
- `imported_from`;
- `schema_version`.

### Что ещё должно быть в provenance-модели

Чтобы provenance был не декоративным, а реальным, нужно ещё сразу зафиксировать:

- `evidence_span`
  - на какой именно кусок сырого источника опирается память;
  - не просто “взято из файла”, а из какого диапазона, сообщения, блока, страницы или лог-участка.

- `derivation_kind`
  - каким способом получен объект памяти:
    - raw capture;
    - extract;
    - summary;
    - merge;
    - import;
    - verified write-back.

- `verification_state`
  - уже есть в контракте, но важно считать его не косметикой, а обязательным фильтром доверия.

Простое правило:
- любая durable память должна уметь показать, из чего именно она выросла.

### Что должен решать typed envelope

Общий envelope нужен не “для красоты”, а чтобы сразу решить:
- какой это тип памяти;
- в каком scope она живёт;
- кто ей владеет;
- откуда она взялась;
- когда она была истинной;
- сколько её хранить;
- можно ли ей доверять;
- какой у неё lifecycle.

Если этого envelope нет, память начинает расползаться по разным сущностям и перестаёт быть управляемой.

Важно:
- общий envelope не означает, что вся память обязана лежать в одной гигантской generic-таблице;
- для `Amai` правильнее общий контракт полей и поведения;
- а физически truth-layer может оставаться набором typed stores, если так честнее, быстрее и проще доказывать proof-ами.

### Как должна работать evidence ladder

Retrieval не должен сразу прыгать в сырые логи и не должен жить только на summary.

Правильная лестница такая:

1. `summary / profile / compact card`
   - самый дешёвый и быстрый слой;
   - используется по умолчанию.

2. `structured node / graph neighborhood`
   - если summary недостаточно;
   - система поднимает структурные узлы, связи и соседние доказательства.

3. `raw event / artifact / log`
   - если уверенности всё ещё мало;
   - система эскалирует к сырому источнику.

После этого, если raw-source подтвердил смысл:
- разрешён `verified write-back` в компактный слой.

Это надо понимать как `runtime sufficiency router`:
- система сначала пытается ответить на самом дешёвом достаточном evidence;
- если summary-layer достаточен, дальше не идём;
- если summary-layer недостаточен, routing обязан поднять structured layer;
- если и этого мало, routing обязан эскалировать в immutable raw evidence;
- после подтверждения разрешён `verified write-back`, а не молчаливое переписывание summary.

То есть:
- быстрые summary нужны;
- но они не являются последней инстанцией истины;
- при сомнении система обязана уметь спуститься к сырому основанию.
- answer path должен быть не “всегда raw” и не “всегда summary”, а `cheapest sufficient evidence`.

### Как должен выглядеть общий write pipeline

Нельзя писать durable memory прямой короткой дорогой “увидели -> сразу сохранили как truth”.

Правильная общая схема для `Amai` такая:

1. `raw event append`
   - сначала событие попадает в immutable log.
2. `memory candidate extraction`
   - из события выделяются candidate objects:
     - факт;
     - решение;
     - commitment;
     - skill hint;
     - artifact ref.
3. `policy and scope filter`
   - можно ли это вообще сохранять;
   - в каком scope;
   - с какой чувствительностью.
4. `verification / conflict check`
   - есть ли evidence;
   - не конфликтует ли это с текущей truth;
   - не poisoned ли это;
   - не private ли это для текущего contour.
5. `truth write`
   - только после этого идёт запись в `PostgreSQL` truth-layer.
6. `async indexing`
   - lexical indexes;
   - graph indexes;
   - embeddings;
   - restore summaries.
7. `cache invalidation / fan-out`
   - через `JetStream / NATS` или совместимый event plane.

Простое правило:
- commitments и явные operator decisions можно писать в hot-path;
- semantic/procedural consolidation лучше дистиллировать в background.

### Как должен выглядеть общий read pipeline

Запрос памяти не должен стартовать сразу с vector search.

Правильная общая схема такая:

1. `intent classifier`
   - это continuity;
   - factual recall;
   - procedural recall;
   - policy check;
   - artifact lookup.
2. `scope resolver`
   - какие scope вообще доступны текущему агенту и проекту.
3. `candidate generation`
   - `exact / lexical / graph / vector / temporal`.
4. `rerank + legality + relevance`
   - не только “похоже”, но и:
     - разрешено;
     - валидно по времени;
     - подходит по trust.
5. `evidence sufficiency check`
   - хватает ли дешёвого слоя evidence.
6. `escalate if needed`
   - structured neighborhood;
   - raw logs;
   - artifacts;
   - temporal slices.
7. `abstain if insufficient`
   - если доказательств всё ещё мало, система не придумывает.

Проверка после этапа:
- новая память хранит не только содержание, но и источник;
- можно понять, откуда она взялась;
- можно понять, когда она была истинной.
- можно отличить:
  - актуальную правду;
  - устаревшую правду;
  - отменённое решение;
  - неподтверждённую гипотезу.
- можно спуститься от summary к structured layer и дальше к raw evidence.
- verified write-back не появляется без evidence escalation.

## Этап 3. Перевести task tree в commitment graph

Вот здесь входит `AMAI_TASK_TREE_PLAN.md`.

Что делаем:
- current task-tree plan реализуем как модуль commitment memory;
- делаем internal graph;
- UI может оставаться деревом.

Какие частные задачи сюда входят (REQUIRED):
- `task_node`;
- `task_event`;
- `memory_link_decision`;
- ветвление по смыслу;
- поднятие старых веток;
- дочерние узлы;
- двухосевые статусы:
  - `execution_state`
  - `lifecycle_state`
- затем более сильные operational states вроде `blocked / waiting_external / in_review`.

Что важно:
- не ломать current `ExecCtl resume contract`;
- не ломать startup/restore;
- не терять pending-return semantics.
- не принимать branch-link решение по одному итоговому score.

Что ещё должно быть зафиксировано сразу:
- score остаётся только одним из признаков;
- legality/scope filtering идёт раньше любого similarity;
- нельзя сначала искать “по похожести”, а потом думать о границах;
- decision pipeline должен быть многошаговым:
  - `scope filtering`
  - `candidate generation`
  - `rerank / classifier`
  - `evidence sufficiency check`
  - `continue / child / new / abstain / escalate`
- при низкой уверенности система не должна делать уверенный ложный выбор;
- вместо этого она должна создавать `pending_link_proposal` с `ttl` и запросом дополнительного evidence.

Проверка после этапа:
- система не теряет линии;
- не плодит лишние дубли;
- поднимает старую ветку, если это реально она;
- видит open/closed/archive честно.

### Какие first-class truth tables должны появиться в PostgreSQL

Чтобы memory fabric не осталась только на уровне слов, в truth-layer должны появиться или быть явно materialized такие first-class сущности:

- `workspace`
- `project`
- `project_link`
- `memory_item`
- `memory_edge`
- `memory_conflict`
- `memory_provenance`
- `skill_card`
- `policy_rule`
- `retrieval_trace`
- `restore_pack`
- `import_packet`
- `quarantine_item`

Простое правило:
- UI, summaries и local caches могут быть производными;
- source of truth по этим слоям должен жить в `PostgreSQL`.

## Этап 3A. Ранний procedural seed contour

Это ранний минимальный контур procedural memory.

Его смысл:
- не откладывать procedural memory слишком далеко;
- но и не запускать full self-evolving layer раньше, чем появились truth, provenance и commitment graph.

Что делаем сразу после graph-ядра:
- заводим первые durable procedural objects;
- учим систему извлекать candidate skills из удачных и повторяющихся эпизодов;
- добавляем отдельный evaluator/trust contour именно для skills;
- запрещаем append-only склад “удачных заметок”.

Что входит в ранний контур:
- `skill_card_candidate`
- `skill_evidence_bundle`
- `skill_trial_run`
- `skill_eval`
- `skill_trigger_match`
- `skill_reuse_log`

Какие поля должны появиться уже здесь:
- `skill_id`
- `skill_version`
- `skill_title`
- `skill_goal`
- `skill_trigger_conditions`
- `skill_preconditions`
- `skill_execution_steps`
- `skill_stop_conditions`
- `skill_forbidden_when`
- `skill_expected_outcome`
- `skill_scope_type`
- `skill_owner_scope`
- `skill_trust_state`
- `skill_verification_state`
- `skill_runtime_constraints`
- `skill_model_constraints`
- `skill_tool_constraints`
- `skill_context_constraints`
- `skill_source_event_ids`
- `skill_artifact_refs`
- `skill_success_count`
- `skill_failure_count`
- `skill_reuse_count`
- `skill_last_used_at`
- `skill_last_verified_at`
- `skill_utility_score`

Как это должно работать:
1. Из эпизода не создаётся verified skill напрямую.
2. Сначала extractor делает `candidate`.
3. Candidate обязан иметь evidence bundle.
4. Потом candidate проходит `trial` на похожих задачах.
5. Отдельный evaluator contour решает:
   - это реально помогает;
   - это безопасно;
   - это не переобучилось на один частный случай;
   - это не конфликтует с policy и trust rules.
6. Только потом candidate может перейти в `verified`.

### Что `Amai` добавляет поверх базовой идеи procedural memory

Это уже не optional-идеи, а утверждённые усиления для проекта.

1. `shadow_mode`
   - новый skill сначала проверяется в фоне;
   - система смотрит, подошёл бы он в этой задаче или нет;
   - skill ещё не влияет на ход работы как обязательная инструкция.

2. `runtime/model/tool binding`
   - у skill должны быть ограничения:
     - для каких runtime он годится;
     - для каких моделей;
     - для каких инструментов;
     - для какого scope и типа задачи.
   - это нужно, чтобы хороший skill не всплывал не в том контуре.

3. `negative procedural memory`
   - ошибки и anti-patterns тоже first-class объекты;
   - failure playbooks и repair sequences живут рядом с success skills, а не теряются в обычном логе.

4. `skill patching instead of clone explosion`
   - при похожем новом skill сначала проверяем:
     - это patch старого;
     - это merge с существующим;
     - это реальный новый skill;
   - нельзя плодить пачки почти одинаковых навыков.

5. `versioned skill history`
   - у skill должна быть версия;
   - должно быть видно, кто и почему изменил skill;
   - skill evolution должна быть прослеживаемой.

6. `restore as execution card`
   - в restore поднимается не длинная procedural заметка;
   - а компактная исполнимая карточка для текущего шага.

7. `shared promotion by approval`
   - shared procedural memory не растёт автоматически;
   - skill попадает в shared contour только после evaluator/trust approval.

Что здесь строго запрещено:
- делать skill обычной текстовой заметкой;
- продвигать skill в shared contour после одного успеха;
- обновлять procedural memory только по utility без trust-check;
- хранить procedural memory без source evidence.

Почему этот этап ранний:
- пользовательский эффект от него очень большой;
- именно он начинает превращать опыт в переиспользуемый способ действия;
- но он уже опирается на truth/provenance/scopes, поэтому не должен идти раньше Этапов 1-3.

Проверка после этапа:
- система умеет поднять не только старую задачу, но и старый способ её решения;
- candidate skills не плодятся как мусор;
- ни один skill не становится verified без evaluator/trust contour.
- skill не всплывает для неподходящего runtime/model/tool contour.
- новые skills сначала проходят shadow-mode, а не сразу давят на executor.

## Этап 4. Собрать workspace restore pack

Это следующий слой над task graph.

Что делаем:
- расширяем current `chat_start_restore` и `working_state_restore`;
- делаем более широкий `workspace_restore_pack`.

Он должен включать:
- active commitments;
- blocked/waiting items;
- paused branches;
- recently closed;
- relevant semantic facts;
- recent episodic traces;
- active constraints;
- permission summary;
- important artifacts;
- unresolved conflicts;
- relevant procedures/skills, когда они появятся.

Важно:
- restore не должен тащить сырой procedural архив;
- если procedural memory materialized, в restore попадает `compact execution card`.

Почему это после task graph:
- сначала нужен нормальный truth по задачам;
- потом уже можно собирать богатый restore.

Проверка после этапа:
- новая чистая рабочая поверхность поднимает не только headline;
- а реальную рабочую картину.
- в restore есть не только задачи, но и blocked/waiting items.
- в restore есть важные свежие эпизоды.
- в restore есть действующие правила, ограничения и права.
- в restore есть релевантные процедуры и навыки, если они уже materialized.

### Подконтур 4A. Online associative working set — принятый дизайн, реализация не материализована

**Задача.** Не выполнять полный поиск по долговременной памяти на каждом шаге диалога и не превращать restore pack в бесконечный prompt. Входящее слово, фраза или предложение активирует ограниченную окрестность уже разрешённых semantic/episodic узлов; нужные элементы временно помещаются в быструю dialogue-local working set, используются текущим ходом и вытесняются из этого временного набора без удаления или изменения долговременной памяти.

**Статус основания.** Дизайн принят PASS FOR DESIGN ONLY по отчётам H2 `6ffbbe0f-36cd-436b-ba0a-c2260432f5a8` + `f66ad4d2-1e2e-463a-b290-3d6a13169ed1`, cross-contract review `0ee6dd40-e77d-4c45-b3c3-bcc4ebb3119c` и архитекторскому принятию `323a1d6f-df93-4275-b3cf-d71c85abfbbc`. Это проектный контракт, а не свидетельство работающего кода, измеренной пользы, live authorization или прохождения G1.

**Канонический гибридный цикл:**

1. **Trusted ingress и identity до чтения.** Для native ChatGPT сначала проверяются host-authenticated subject, происхождение/request-binding `_meta`, freshness и anti-replay. Затем subject разрешается в canonical Amai principal и проверяется доступ к project/namespace/owner/team/audience. Всё это происходит до первого чтения restore, workline, task ledger, lease, context, graph или protected payload. Native transport с отсутствующими/недействительными обязательными metadata не переходит в legacy Codex/ambient-environment path.
2. **Разделение идентичностей.** Stable account/principal scope задаёт право доступа и не меняется при ротации transport session. Native conversation/thread задаёт dialogue continuity. Transport session — только текущий канал. Lease ID + monotonically increasing generation задают единственного допустимого task/return writer. Ни thread, ни session, ни lease, ни activation score сами по себе не являются разрешением читать память.
3. **Fresh B-only admission каждого хода.** Новый ход получает собственный coherent B-only read snapshot и immutable manifest. Предыдущий working set переносит только ограниченные item IDs, relation hints и ephemeral activation/decay metadata; не переносит hydrated protected payload. Каждый retained ID, relation endpoint и provenance parent повторно разрешается под текущим principal/project/namespace, полным dependency-generation fence, source/parent revisions и одним manifest до ranking/hydration.
4. **Bounded associative expansion.** Текущий текст запроса задаёт query-triggered expansion от лексических/семантических cues. Разрешено использовать только уже допущенные узлы и отношения. H2 limits apply per turn/expansion: до 3 hops, не более 256 candidate nodes и 512 traversed edges на один ход; при двух одновременных expansions верхняя граница обхода — до 512 candidate visits и 1 024 edge traversals суммарно до coalescing/deduplication. Это не увеличивает dialogue working-set ceilings 32 items / 8 192 tokens / 16 MiB. Кандидаты и traversed edges учитываются раздельно; один candidate/revalidation set дедуплицирует общие элементы без потери счётчика реально выполненного обхода. Рёбра `supports`, `conflicts_with`, `supersedes`, `duplicates` сохраняют собственную семантику и не сводятся к безразличному similarity. Нет фонового global activation sweep или необмеженного fan-out.
5. **Ranking и hydration.** Ranking/diversity выполняются только после ACL/admission и повторной проверки evidence/provenance/currentness. Activation score влияет на порядок кандидатов, но не повышает confidence, не меняет truth, ACL, retention или authority. Hydration берёт данные только из нового допущенного manifest. Новый `visibility_snapshot_id` означает cache miss даже при неизменном monotonic fence; нельзя склеивать страницы или payload из разных manifests. Same-manifest reuse допустим лишь при полном выполнении §14.6 reauthorization.
6. **Использование и вытеснение.** Временный набор ограничен и локален одному native thread. Использование в диалоге может менять только ephemeral activation/decay ranking metadata. Idle/turn expiry или вытеснение удаляет только временную копию; долговременный semantic/episodic record не удаляется, не архивируется и не supersede-ится этим механизмом.
7. **Successor session.** При смене transport session можно перенести только reference-only state, и только если trusted host подтверждает predecessor→successor связь для того же subject и native thread, а Amai заново проверяет principal/project/namespace и свежий manifest. Без доказанного successor link — пустой working set. Lease ownership переходит отдельной generation-fenced операцией; старое поколение не может писать после активации нового.
8. **Независимость return.** Required-return receipt подтверждает только точный завершённый return для task/thread/lease generation. Он не выдаёт право читать память, не authorizes restore и не заменяет fresh B-only memory admission. Timeout или неясный readback остаётся `RETURN_PENDING/UNKNOWN`.

**Предложенные ресурсные пределы (PROPOSED, не измерены).** H2 §6 задаёт три совокупных dialogue working-set ceilings: не более 32 retained/staged items, 8 192 serialized memory tokens и 16 MiB hydrated payload на один dialogue. Эти три величины включают committed state и все in-flight staging reservations; два параллельных запроса делят один бюджет, а не получают отдельные лимиты каждый. Expiry: 15 минут idle или 32 turns, что наступит раньше. Отдельно H2 задаёт пределы graph expansion на ход: до 3 hops, 256 candidate nodes и 512 traversed edges; два одновременных хода могут выполнить до 512 candidate visits / 1 024 edge traversals до coalescing, при неизменных dialogue working-set ceilings.

**Процессный бюджет (PROPOSED; один scope остаётся UNKNOWN).** Dialogue cap не ограничивает сумму памяти при Q активных dialogues. Нужен атомарный process-wide weighted admission ДО allocation:
`M_process_peak = M_fixed + M_retained_other + Σ(d=1..Q)[H_dialogue_d + B_serialized_d + M_parse_scratch_d + M_allocator_margin_d] <= M_process_hard`.
Каждый `H_dialogue_d <=16 MiB`, но Q и одновременные expansions должны быть ограничены одним общим process ceiling; committed cache, in-flight staging, serialized buffers, parser scratch и allocator margin тарифицируются отдельно и без двойного учёта. H1 resource review указывает существующий 8 MiB RSS reservation, однако его точный охват пока UNKNOWN: если это тот же process/RSS class, фактический суммарный cap остаётся <=8 MiB, и 16 MiB — только верхняя per-dialogue schema ceiling; если 8 MiB покрывает лишь retained cache/prefetch, нужен отдельный transient process ceiling и admission по Q. Ни в одном варианте нельзя превышать меньший из dialogue и process available budgets. H1 также предложил независимый serialized-wire byte cap 64–128 KiB и charged parser/allocator overhead; это PROPOSED sizing, не H2 constraint и не измеренный byte/token ratio.

**Latency/CPU targets (PROPOSED, не измерены).** H2 §6 предлагает 100 ms CPU для graph selection, excluding model generation; §8 отдельно предлагает graph-selection P95 <=250 ms и cold-start P95 <=500 ms. Это разные измерения/популяции, не подтверждённые SLO и не результаты. Warm/cold sample definitions должны быть заданы явно; при объединении в один P95 cold-start частота >5% не позволит одновременно заявить universal P95 <=250 ms при cold path до 500 ms. Пока нет corpus/hardware calibration, process-memory reconciliation и измерений, все значения остаются tuning proposals, а не production limits или доказанный RSS bound.

**Безопасная деградация.** При исчерпании бюджета отменять speculative prefetch, сокращать hop/fan-out/low-priority candidates и возвращать явно помеченный incomplete/empty working set. Нельзя расширять scope, использовать stale payload, читать более широкий graph, блокировать foreground conversation ожиданием prefetch или заменять отсутствующую память provider/network fallback. Для каждого шага сохраняются provenance, confidence, source revision и причина omission/abstention.

**Зависимости и gate.** Подконтур использует Stage 1 Identity/Scope Plane, Stage 2 Typed Envelope + Provenance, Stage 4 Restore Composer и semantic relation primitives Stage 5; governed multi-agent transfer дополнительно зависит от Stage 6. ODD-02/03/05 остаются OPEN; protected graph reads — default-deny/non-authoritative до owner decisions и соответствующих доказательств. G1 native Continuity остаётся BLOCKED, G6 NOT AUTHORIZED, P0 §13 proof gate активен. Следовательно, этот раздел сохраняет принятый дизайн и критерии будущей реализации, но не разрешает source/DB/runtime implementation, tests или promotion.

**Предложенные отрицательные проверки (NOT RUN):**
- forged/missing native subject или untrusted `_meta` отклоняется до любого restore/workline/ledger/lease/memory read;
- same account + другая project/namespace membership не раскрывает узлы и provenance;
- поворот transport session без host-authenticated same-thread successor link не наследует refs/payload/lease;
- новый manifest при неизменном fence не использует старый hydrated payload и не склеивает cursor pages;
- revocation или source/parent revision change инвалидирует cache/hydration до следующего use;
- activation score не повышает evidence confidence и не меняет truth/ACL/retention;
- two concurrent refreshes делят один per-dialogue budget и process-wide reservation; late/cancelled flight освобождает reservation и не перезаписывает новое поколение;
- timeout/duplicate/out-of-order required-return не создаёт второй receipt и не даёт memory-read authority;
- eviction/TTL удаляет только ephemeral working-set state, а не durable memory.

## Этап 5. Semantic + temporal memory strengthening

Что делаем:
- усиливаем semantic memory и temporal truth;
- делаем память не только про задачи, но и про знания.

Какие частные задачи сюда входят (REQUIRED):
- durable semantic facts;
- relation edges;
- valid_from / valid_to;
- explicit truth-state transitions;
- knowledge updates;
- temporal truth repair;
- exact-time semantic slices;
- better old-fact supersession.

Что уже есть как база:
- lexical/symbol retrieval;
- continuity docs;
- temporal lookup;
- enriched thread index;
- workspace graph.

Проверка после этапа:
- система умеет помнить не только задачу, но и факт;
- умеет не путать старый факт и новый;
- умеет понимать, что было верно в разное время.

## Этап 6. Multi-agent shared/private memory

Что делаем:
- добавляем controlled shared memory;
- private/shared/project/cross-project layers;
- access rules и write policies.

Какие частные задачи сюда входят (REQUIRED):
- `agent_private`;
- `project_shared`;
- `cross_project_linked`;
- `org_global`;
- `quarantine`.

Что важно:
- shared memory без trust and policy запрещена;
- cross-project imports должны идти не по похожести, а по controlled transfer.
- same-thread same-scope competing handoff не должен молча steal-ить active line; для
  реального main-line redirect нужен explicit promotion contract, иначе side/private work
  должен жить в distinct `AMAI_AGENT_SCOPE`.

Проверка после этапа:
- несколько агентов могут работать вместе без silent leakage;
- shared knowledge живёт отдельно от private memory;
- несвязанные проекты по-прежнему изолированы.

## Этап 7. Compare and benchmark plane

Вот здесь входит `AMAI_COMPARE_EXPERIMENT_PLAN.md`.

Что делаем:
- строим честное сравнение `с Amai` / `без Amai`;
- онлайн и benchmark раздельно;
- multi-platform live contract;
- benchmark catalog;
- UI карточки и графики.

Почему это не первый этап:
- сначала memory truth и scopes;
- потом уже user-facing evaluation surface.

Что важно:
- compare-plane не должен стать заменой архитектурных proof;
- он должен быть user-facing измерением пользы поверх truth-layer.
- в benchmark catalog должен входить отдельный procedural-memory benchmark:
  - для `skill reuse`;
  - для `bad-skill suppression`;
  - для `stale-skill suppression`;
  - для `shadow -> verified uplift`;
  - для проверки, что evaluator тормозит memory misevolution.

Проверка после этапа:
- процент на карточке честный;
- графики честные;
- online и benchmark не смешиваются;
- multi-platform runtime не ломает смысл.
- procedural memory bench показывает не generic score, а отдельные skill-метрики.

## Этап 8. Procedural memory

Это следующий большой модуль.

Что делаем:
- из удачных эпизодов и повторяющихся рабочих паттернов выделяем reusable procedures.

Какие частные задачи сюда входят (REQUIRED):
- `skill_card`;
- `skill_execution_card`;
- `skill_shadow_run`;
- `skill_trigger`;
- `skill_steps`;
- `skill_preconditions`;
- `skill_stop_conditions`;
- `skill_forbidden_when`;
- `skill_expected_outcome`;
- `failure_patterns`;
- `repair_playbooks`;
- `evaluator feedback`;
- `skill_constraints`;
- `skill_success_evidence`;
- `skill_failure_evidence`;
- `skill_trust_state`;
- `skill_utility_score`;
- `skill_runtime_constraints`;
- `skill_model_constraints`;
- `skill_tool_constraints`;
- `skill_context_constraints`;
- `skill_shadow_pass_count`;
- `skill_shadow_fail_count`;
- `skill_patch_parent_id`;
- `skill_merge_group_id`;
- `skill_version`;
- `last_used_at`;
- `skill_deprecation_status`.

Что ещё важно зафиксировать сразу:
- skill не должен рождаться из одного случайного эпизода;
- сначала это candidate skill;
- потом проверка на повторяемость;
- потом evaluator feedback;
- только потом verified reusable procedure.
- verified skill должен быть исполнимым объектом:
  - с trigger conditions;
  - с preconditions;
  - с execution steps;
  - с stop conditions;
  - с forbidden conditions;
  - с expected outcome.
- procedural memory должна обновляться не append-only, а через controlled refinement:
  - distill;
  - compare with existing skills;
  - merge/patch;
  - deprecate/quarantine weak variants.
- перед verified reuse skill должен уметь пройти shadow-mode на похожих задачах.
- skill обязан знать свой runtime/model/tool fit.

Простая модель жизни procedural memory:
- `candidate`
- `shadow`
- `trial`
- `verified`
- `deprecated`
- `quarantined`

Что именно берём из свежих работ:
- ссылки на ProcMEM/ReMe/TAME см. [docs/REFERENCES.md](docs/REFERENCES.md); без источника считать только концептуальными ориентирами.
- из `ProcMEM`:
  - skill должен быть исполнимым объектом, а не абзацем текста;
  - у skill должны быть trigger/activation conditions, execution steps и termination conditions;
  - skill pool должен быть компактным, а не бесконечным.
- из `ReMe`:
  - память должна не только накапливаться, но и перерабатываться;
  - reuse должен быть context-aware;
  - слабые или устаревшие процедуры должны деградировать и удаляться из hot contour.
- из `TAME`:
  - нужен отдельный evaluator feedback contour;
  - skill нельзя считать verified только потому, что он однажды помог;
  - нужна защита от memory misevolution, когда память вроде бы “эволюционирует”, но качество или безопасность падают.

Какой у нас должен быть write-path для procedural memory:
1. `episode capture`
   - сохраняем сырой эпизод, trace и evidence.
2. `candidate extraction`
   - выделяем предполагаемый reusable method.
3. `distillation`
   - убираем частный мусор;
   - оставляем trigger, условия, шаги, ограничения, ожидаемый результат.
4. `similar-skill check`
   - не плодим дубль, если похожий skill уже есть.
5. `shadow application`
   - candidate проверяется в фоне на похожей задаче без обязательного влияния на executor.
6. `trial application`
   - используем candidate на похожей задаче в контролируемом режиме.
7. `evaluator review`
   - отдельно оцениваем utility, safety, stability, scope legality.
8. `promote / patch / deprecate / quarantine`
   - только после этого меняем durable skill pool.

Какой у нас должен быть read-path для procedural memory:
1. `trigger match`
   - похожа ли текущая задача на условия запуска skill.
2. `scope / legality check`
   - можно ли вообще использовать этот skill в текущем проекте, агенте и policy scope.
3. `context fit check`
   - подходят ли текущие инструменты, модель, runtime и ограничения.
4. `trust / verification gate`
   - можно ли поднимать только verified skill или допускается trial skill.
5. `compact execution card`
   - в ход работы попадает не весь архив, а короткая исполнимая карточка.

Как должен выглядеть evaluator/trust contour:
- он не смешан с executor memory;
- он хранит отдельные verdict:
  - `useful / not_useful`
  - `safe / unsafe`
  - `stable / unstable`
  - `generalizable / overfit`
  - `fresh / stale`
- он может:
  - не дать повысить skill;
  - откатить skill в `trial`;
  - отправить skill в `deprecated` или `quarantined`.

Что обязательно проверять proof-тестами:
- skill не создаётся из одного случайного успеха;
- похожие skills не плодятся пачками;
- bad skill не проходит в verified только из-за utility;
- stale skill не продолжает всплывать как лучший способ;
- cross-project/shared procedural reuse obeys scope and policy;
- evaluator реально умеет тормозить memory misevolution.
- skill version history не рвётся при patch/merge;
- restore поднимает execution card, а не сырые procedural простыни.

### Мои дополнительные предложения именно для Amai

Это тоже уже заложено как approved design.

- `skill` должен уметь ссылаться на:
  - какие артефакты он использует;
  - какие policy его ограничивают;
  - какие task/fact graph-узлы его породили.
- `Amai` должна уметь отвечать:
  - почему skill был выбран;
  - почему skill был отвергнут;
  - почему skill понижен из `verified` обратно в `trial`.
- procedural memory нельзя мерить только “помогло / не помогло”;
  нужны отдельные линии:
  - utility;
  - trust;
  - stability;
  - freshness;
  - generalizability.
- для мультиагентной среды skill reuse должен сначала быть:
  - `agent_private`
  - потом `project_shared`
  - и только потом, при отдельном approval, выше.

То есть:
- нельзя автоматически считать любой удачный эпизод “навыком”;
- и нельзя позволять shared procedural memory писать без trust/provenance.

Почему не раньше:
- сначала нужно надёжно хранить задачи, факты и provenance;
- без этого procedural layer начнёт быстро деградировать и врать.

Проверка после этапа:
- агент помнит не только что делал, но и как лучше делать похожую работу.

## Этап 9. Forgetting, consolidation, pruning

Без этого память со временем станет токсичным складом.

Что делаем:
- utility scoring;
- freshness scoring;
- de-dup;
- compaction;
- pruning;
- archive to cold tier;
- quarantine/deprecation.

Какие частные задачи сюда входят (REQUIRED):
- `utility_score`;
- `freshness_score`;
- `access_count`;
- `last_accessed_at`;
- `retention_class`;
- `ttl`;
- `decay_policy`;
- `consolidation_status`.

Что ещё важно зафиксировать сразу:
- забывание не равно безусловному удалению;
- нельзя “чистить” immutable raw log как обычный мусор;
- нельзя удалять provenance и доказательства, на которых держится truth;
- сначала должны сжиматься и деградировать дешёвые производные слои:
  - summary;
  - soft hints;
  - stale caches;
  - weak graph suggestions;
- а не первичный source-of-truth.

Почему это уже не optional:
- `ReMe` прямо усиливает для нас идею utility-based refinement;
- `TAME` показывает, что без evaluator loop память может эволюционировать в плохую сторону;
- значит forgetting/consolidation для `Amai` это не “уборка на потом”, а часть correctness-модели.
Ссылки на ReMe/TAME фиксируются в [docs/REFERENCES.md](docs/REFERENCES.md) и считаются `concept-only`, пока не добавлены официальные источники.

Простая и безопасная модель такая:
- raw evidence и audit trail:
  - почти не забываются, только уходят в cold tier;
- verified truth:
  - не исчезает тихо, а либо устаревает, либо заменяется;
- summaries и hints:
  - могут схлопываться, деградировать и удаляться раньше.

Ещё нужно закрепить отдельные фоновые процессы:
- `de_duplication_job`
- `summarization_job`
- `compaction_job`
- `pruning_job`
- `cold_archive_job`
- `revalidation_job`

Текущая materialization truth (обязательная сверка):
- статус и факт materialization для jobs сверяются по `IMPLEMENTATION_STATUS.md` и `IMPLEMENTATION_GATES.md`;
- утверждения ниже считаются валидными только после такой сверки:
  - named forgetting jobs surfaced в runtime через `memory run-job --job-kind ...`;
  - `de_duplication_job`, `compaction_job`, `pruning_job`, `cold_archive_job`, `revalidation_job` исполняются как first-class CLI contour;
  - `summarization_job` materialized как реальная `episode-summarization-v1`: детерминированные digest-карточки с provenance и fingerprint источников (изменение текста/evidence без смены ID вызывает refresh), idempotent refresh, supersede предыдущей версии, отзыв сводок при утрате eligible-источников, periodic sweep и последующее индексирование. До введения sensitivity-aware retrieval разрешены только публичные source items.

И отдельно правило:
- forgetting должен быть explainable;
- система должна уметь ответить, почему объект схлопнули, устарели, архивировали или выкинули из горячего слоя.

Проверка после этапа:
- память не превращается в мусор;
- retrieval не деградирует со временем;
- stale knowledge не продолжает всплывать как новое.
- immutable truth и raw evidence не пропадают из-за агрессивной очистки.

## Этап 10. Governance, safety, evaluator loop

Это верхний слой качества и доверия.

Что делаем:
- poisoning detection;
- conflict objects;
- human overrides;
- memory trust states;
- abstention/evidence sufficiency;
- quality and safety evals.

Какие частные задачи сюда входят (REQUIRED):
- wrong-link rate;
- duplicate branch rate;
- stale-memory error rate;
- cross-project leak rate;
- poisoning alerts;
- abstention quality;
- recovery quality.

Что ещё обязательно входит в этот этап:
- memory poisoning detection
  - поиск подозрительных write-path, suspicious imports и unsafe write-back.
- privacy and extraction defense
  - проверка, что retrieval/restore не вытаскивают чувствительные данные в неподходящий scope.
- quarantine and appeal flow
  - подозрительная память уходит в quarantine;
  - дальше возможны verify, deprecate или hard delete по policy.
- trustworthy evolution control
  - память не может “улучшаться” только по utility;
  - evaluator contour обязан смотреть и на безопасность, и на стабильность, и на scope legality.
- human override + audit trail
  - любой ручной promote/quarantine/delete/revive должен оставлять след.

Проверка после этапа:
- система не только помнит больше;
- она помнит безопаснее, честнее и устойчивее.

## Scientific reinforcement contour

Это не отдельный "второй roadmap" и не новая параллельная архитектура.

Это documentation-grade adoption contour поверх уже существующих Stage 7 / 9 / 10.
Источник ручной сверки и triage:
- [AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md](AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md)

Implementation law для этого контура:
- `AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md` теперь выполняет не только роль synthesis-doc, но и роль authoritative execution-spec;
- exact queue order `Queue 0-5`, exact `v1` scope и out-of-scope границы берутся именно оттуда;
- implementer не имеет права silently reorder-ить очереди или расширять production scope beyond этого execution-spec.

Что сюда входит:
- probabilistic/statistical ideas берутся только после ручной сверки с текущим repo state;
- старые snapshot-claims не поднимаются в canonical laws автоматически;
- methodological ideas не получают authority выше текущих truth/proof/gate contours.

Production scope этого reinforcement contour:
- statistical benchmark honesty;
- lifecycle transition discipline;
- `Markov / hazard lifecycle v1` как advisory/explain contour;
- regression explain surface;
- Poisson/arrival capacity forecast как planning/observability contour.

Out-of-scope без отдельной ревизии execution-spec:
- truth-authoritative Bayesian belief-layer;
- destructive probabilistic auto-decision;
- replacement of `verified truth` with mathematical projection.

Как раскладывать по текущим этапам:
- `Bayesian / confidence / calibration`
  - future extension к `Этапу 10`;
  - не source of truth и не materialized truth law;
  - measured approval overlay уже частично materialized поверх compare/promotion plane;
  - final promotion остаётся human-gated;
  - статус: `partially_materialized / no truth-authority`.
- `statistical benchmark discipline + drift checks`
  - extension к `Этапу 7` и `Этапу 10`;
  - Queue 1 уже materialize-ит statistics/promotion/approval slices для `memory_task_matrix` и `mcp_task_matrix`;
  - fresh proof-refresh 2026-04-24: `memory_task_matrix`, `mcp_task_matrix`, benchmark contamination preflight and dependent observability/dashboard parity are green after the MCP matrix red-state/no-data defect was fixed;
  - статус: `in_progress / fresh-proof-green / measured-approval-human-gated`.
- `Markov / hazard lifecycle`
  - extension к `Этапу 9`;
  - нужен как explainable lifecycle planner, а не как truth-engine;
  - должен строиться поверх уже существующих lifecycle/policy traces:
    - `lifecycle_state`
    - `retention_class`
    - `decay_policy`
    - `consolidation_status`
    - forgetting/revalidation audit trail;
  - practical effect, который от него требуется:
    - лучшее `pending_review`/revalidation targeting;
    - более честный archive/prune forecast;
    - policy simulation по cohort-level переходам;
  - minimal advisory slice уже materialized как `memory cohort-risk`, governance/dashboard summary и MCP/observe snapshot summary;
  - broader approval/policy-simulation contour ещё не закрыт;
  - статус: `materialized_minimal_slice / advisory-only`.
- `Poisson capacity`
  - performance/capacity planning contour;
  - Queue 5 minimal forecast-only slice уже materialized для `nats_events`;
  - runtime/routing/truth authority запрещены;
  - статус: `materialized_minimal_slice / forecast-only`.
- `KAN-style context-pack utility explain`
  - research candidate under the scientific reinforcement contour, not a new
    core stage and not a product promise;
  - source-of-truth for this idea lives in `Candidate Queue 4A` inside
    `AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md`;
  - until `shadow_approved`, it stays `spec_only / not_materialized`;
  - even after future implementation it may only start as read-only shadow
    explanation over already allowed context-pack candidates.
- `regression / explainability`
  - read-only explain surface;
  - не authoritative truth-layer;
  - Queue 4 minimal slice уже materialized как CLI/snapshot/dashboard contour;
  - live measured quality пока честно остаётся `insufficient_sample`;
  - статус: `materialized_minimal_slice / insufficient_sample_for_measured_quality`.

Жёсткие ограничения:
- probabilistic score не имеет права переписывать verified truth без policy/evidence path;
- benchmark significance/drift не заменяют domain proof, а только усиливают measured discipline;
- lifecycle math обязана оставаться explainable и audit-safe;
- lifecycle model не имеет права сама объявлять truth verdict или destructive forgetting decision без policy/evidence path;
- regression допустима только как explain/forecast contour, а не как источник истины.

## Какие частные планы уже встроены в этот roadmap

### Частный план 1. `AMAI_TASK_TREE_PLAN.md`

Статус:
- не весь memory master plan;
- а модуль `Commitment / Task Graph`.

Значит:
- его продолжаем;
- но реализуем внутри Этапа 3.

### Частный план 2. `AMAI_COMPARE_EXPERIMENT_PLAN.md`

Статус:
- не memory core;
- а модуль user-facing evaluation.

Значит:
- его продолжаем;
- но реализуем внутри Этапа 7.

### Частный план 3. Token ledger / KPI work

Статус:
- отдельный truth-module для стоимости, пользы и product metering.

Значит:
- он проходит через все этапы;
- но особенно важен для Этапов 7 и 10.

## Что делать нельзя

Нельзя:
- свести всю память к одному дереву задач;
- свести всю память к одному retrieval store;
- сделать один общий memory pool на все проекты;
- искать по всем проектам сначала по похожести, а про scope думать потом;
- считать summary истиной;
- позволять shared procedural memory писать без trust/provenance;
- накапливать память бесконечно без forgetting/consolidation;
- делать user-facing UI раньше, чем готов truth/gate/debug.

## Как внедрять без накопления хаоса

После каждого большого этапа должно быть 6 обязательных вещей:
- machine-readable contract;
- schema/storage changes;
- runtime path;
- proof/eval;
- debug/explainability;
- human-readable docs update.

И только после этого следующий этап.

То есть нельзя:
- сначала сделать пять красивых слоёв “на глаз”;
- а потом надеяться, что они сложатся в систему.

## Что должно получиться в итоге

В итоге `Amai` должна стать не “архивом заметок” и не “одним деревом задач”, а связанной memory fabric, где:
- `scope plane` защищает границы;
- `continuity` продолжает работу;
- `working-state` держит живой рабочий контур;
- `commitment graph` держит обязательства и планы;
- `semantic memory` держит факты и связи;
- `temporal memory` держит историю по времени;
- `procedural memory` держит reusable способы работы;
- `policy/trust` защищает систему;
- `restore composer` поднимает готовый рабочий пакет;
- `evaluation/governance` доказывает, что всё это реально помогает, а не просто выглядит умно.

Именно в этом порядке проект будет расти без потери уже сделанного и без распада на несвязанные частные инициативы.

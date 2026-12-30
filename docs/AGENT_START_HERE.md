# Агент: старт, статус проекта и ближайший этап

> **OWNER OVERRIDE (2026-12-03): Amai-only.** All Amai work and assignments stay inside Amai. Chat2Agent may be used only via its existing identity/mailbox transport; do not inspect or work in its repository or any other project. Follow `AGENTS.md` and `~/amai-workbench/notes/OWNER_DIRECTIVE_AMAI_ONLY_20261203.md`; the latter supersedes older startup text that asks Amai agents to open external project files. H3's permanent work lane is Amai Graph Core formal correctness and independent oracles.
>
> **OWNER OVERRIDE (2026-12-13): internal Amai team only.** Project execution is limited to H0/Orin and internal H1–H3. No external executor, contractor, platform custodian, external reviewer or outside approver may be assigned, contacted for Amai work, or treated as a required dependency. Remote services/sinks are technical dependencies, not project staff. Missing evidence is an internal UNKNOWN/BLOCKED item for H0–H3 to investigate within authorized scope. The former external indexer-executor exception is withdrawn; `notes/INDEXER_WORKING_MEMORY.md` and `.agents/skills/amai-indexer-world-class/SKILL.md` are archived/deactivated, not current work instructions.
>
> **Internal role-based approval:** H0/Orin = chief architect and final disposition; H1/Мира = security, privacy, identity, trust and tenant isolation; H2/Атлас = data/storage, consistency, concurrency, recovery, SRE, resources and performance; H3/Логос = formal correctness, invariants, adversarial analysis, reference oracles and test architecture. For each material change H0 names the primary specialist and cross-review roles. Critical changes receive relevant H1/H2/H3 critique before implementation and independent role-based validation after fixes. Reviews are internal, attributed technical evidence, not external sign-offs or automatic vetoes. H0 resolves conflicts and accepts/returns/blocks. Role review never grants access beyond the task's explicit scope or proves unexecuted runtime behavior.

> **Current policy (2026-10-22):** Ollama/Gemma are removed from the active workflow. Do not run or require local Gemma/Ollama review or judge scripts. External benchmark datasets, judges, scorers and upstream parity are deferred until internal product readiness plus explicit owner authorization. Current readiness evidence is the isolated full test suite, local scope/isolation and negative-path proofs, local memory task matrix, and applicable local accuracy/performance/cold/load proofs. External benchmark notes below are historical/future-runbook material, not current gates or blockers.

## Зачем нужен этот документ

Если агент впервые заходит в `Amai`, он должен быстро понять:
- что это за проект;
- что уже реально materialized;
- что пока только в roadmap;
- какой этап внедрения следующий;
- какими документами руководствоваться;
- чего нельзя делать, чтобы не сломать проект.

Этот документ не заменяет остальные.

Его роль:
- дать новый вход в проект;
- развести `current-state` и `target-state`;
- убрать двусмысленность для любого агента;
- показать, что делать прямо сейчас.

Если нужен не только status/startup вход, но и целостная картина того, что вообще заложено в
`Amai`, отдельно открыть `AMAI_SYSTEM_OVERVIEW.md`.

### Current integrated Graph Core and compute model (2026-11-13)

Start with [Graph Core, Compute and Adaptive Resource Model](GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md) for the current whole-system target: Memory Core truth, five graph authorities, WMA, AGOP, scientific consumers, complete CPU execution, optional GPU acceleration and the adaptive Resource Governor envelope across all Amai processes/services. For detailed equations and agent review results, use the workbench synthesis `architecture-renewal/11_GRAPH_COMPUTE_ECOSYSTEM_SYNTHESIS_2026-11-13.md` and resource baseline `architecture-renewal/10_RESOURCE_ALLOCATION_BASELINE_2026-11-13.md`.

**Mandatory target-requirements companion for every Graph/Memory/WMA/performance design:** read `~/amai-workbench/architecture-renewal/01_TARGET_REQUIREMENTS.md` before making or evaluating architecture, complexity/cost calculations, algorithm choices, performance trade-offs or implementation plans. This pinned baseline determines which target contours apply and whether a number is a proposed target, approved floor, runtime baseline, stretch target or measured result. Read it together with the product Graph Core model above and `~/amai-workbench/architecture-renewal/12_AGOP_REPRODUCIBLE_BENCHMARK_PROTOCOL_2026-11-13.md` (measurement methodology, not an SLO source). For vector/retrieval work, also follow `docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md`, `config/indexer_world_class_targets.toml` and the sole canonical vector floor `config/amai_vector_retrieval_targets.toml`; for Governor work, include `docs/RESOURCE_GOVERNOR_DASHBOARD_INTEGRATION_DESIGN.md` and the workbench Resource Baseline. Every material proposal must include a short target-applicability crosswalk: exact contour, status, workload/cache/concurrency cohort, start/end clock, included/excluded stages, quality/security/recovery invariants and evidence required. Never mix vector-search latency with whole Graph/WMA/context-delivery latency, or indexing visibility/recovery with interactive recall. The 11 synthesis and 12 protocol refine formulas and measurement; neither silently approves a target.

The formal publication oracle and immutable DOD / typed-contract / WMA revisions below are versioned audit artifacts with their own scope and fingerprint. They are complementary layers; do not treat a formal-oracle revision number as the overall Graph Core architecture version.

### Historical formal Graph Core review lineage (2026-11-12)

Актуальный immutable кандидат формальной модели Graph Core base+delta publication находится в workbench:
`/home/art/amai-workbench/notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R6_20261112.md`,
SHA-256 `4cc48807415a40e4e737c7e407f3d8a30dc8d2215e8afe50124b10d7322098af`
(regular mode0600, 3,910 lines / 264,686 bytes; 55 invariants / 55 properties).
R6 сохраняет точный 218,015-byte R5 reviewed prefix. Architect disposition допускает R6 только к независимому H1/H2/H3 exact-hash post-audit;
все properties NOT_RUN; это не implementation proof и не разрешение на source/DB/runtime changes.
Disposition: `H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_R6_ARCHITECT_DISPOSITION_20261112.md`.
R5 review lineage caveat: аудиты H1/H2/H3 относятся к SHA `43a9cba2115cc6a79e5849cf900d64b24a3112c0f210ede7e86d160bc22b09c7`, 3,008 lines / 218,015 bytes. Поздний 1,060-byte suffix того же path не входил в их PRE/POST и не считается проверенным. Это сохранено в R6 §50.
Frozen R5/R4 parents не редактировать. R4 SHA-256 `3166dd93225e330ec7b9d8bd36b0c2b567c9d763a28069f4c2fed206ff89bc64`.
H1/H2/H3 получили отдельные поручения на R6; status execution подтверждается только checkpoint transition, output lease и exact PRE/read evidence; mailbox delivery/ACK само по себе не означает начало проверки.
Базовое внешнее исследование по динамическим графам, транзакционному replay и GraphBLAS (источники принципов; сторонние библиотеки/исполняемые файлы не подключать и не запускать):
`/home/art/amai-workbench/notes/GRAPH_CORE_DOD_PRIOR_ART_20261112.md`,
SHA `d750b768e2afd31f61c1f1aeb5b41c056ab336d0c99756932f7f68490b4bfa48`.
Не повторяй исследование без проверки этой версии; не переноси опубликованные benchmark ratios в Amai как budgets.

Актуальный R6 review status: H2 canonical post-audit получен (P0=0/P1=0/P2=1/P3=1); A-01..A-05 закрыты на уровне модели, но найден P2 в recoverability/visibility семантике DeliveryOutcomeValue.UNKNOWN; SRE P3 остаётся UNKNOWN/NOT_MEASURED. H1 R6 request ACKed, но его чат сейчас idle (0 connections), checkpoint остаётся на R5; один status-nudge сохранён в очереди до следующего attach той же постоянной identity. H3 R6 correctness post-audit завершён (P0=0/P1=0/P2=1/P3=1, PRE=POST exact) и checkpoint вернулся в WAIT/no-file-actions. H2 получил отдельный design-only continuation на том же P1 для формализации UNKNOWN/PENDING delivery semantics и R7 INV-056/PROP-56.

Три постоянные независимые роли: H1 security/privacy/tenant, H2 consistency/concurrency/performance/SRE,
H3 formal correctness/oracle. Всегда сверяй их существующие account-owned TaskCtl IDs, mailbox delivery,
ACK, checkpoint и file leases; не создавай новые identity/task ради продолжения. Project mailbox pull-based:
доставленное сообщение не означает, что idle/finished chat проснулся или начал работу.


Этот обзорный документ нужен затем, чтобы новый агент не сужал проект до одной из частей:
- не сводил `Amai` только к continuity;
- не сводил `Amai` только к retrieval;
- не сводил `Amai` только к task-memory;
- не забывал про интеграции, платформенную нейтральность, host/OS слой и научный advisory contour.

И отдельный языковой закон:
- проект развивается как low-level systems-language-first system: Rust — текущая база и кандидат, но не обязательный язык каждого компонента; C, C++, Zig, SIMD и assembly допустимы по результатам сравнений; внешние графовые библиотеки не подключаются, из них заимствуются только принципы;
- новый внутренний runtime/proof/verify/eval слой по умолчанию нельзя уводить в `python`;
- существующие `python`-пути в проекте относятся только к external benchmark compatibility contour, а не к новому core-развитию.

## Канонический алгоритм агента

**После открытия `AGENTS.md`, до содержательной работы обязательно войди в командный контур:** прочитай `~/amai-workbench/COORDINATION.md`, затем выполни `~/amai-workbench/tools/taskctl.sh join <agent-id> <client> <lane> "<цель сессии>"`, сохрани выданный `SESSION_ID` и вызови `~/amai-workbench/tools/resync.sh <SESSION_ID>`. Проверь текущие задачи и аренды; сначала помоги с ожидающей независимой проверкой, затем подхватывай существующую задачу, а не создавай копию. Heartbeat — после значимого шага и не реже одного раза в 6 часов; 24 часа без подтверждения закрывают сессию как `stale` и возвращают незавершённую задачу в очередь. Полный протокол, история передачи и лимит хранения — в `~/amai-workbench/COORDINATION.md`.

**Для главного архитектора это не полный startup без перечитывания мандата:** обязательно открыть `~/amai-workbench/notes/ARCHITECT_OWNER_DELEGATION_AND_STRATEGIC_CHANGE_BOUNDARY_20261112.md`, `ARCHITECT_COORDINATION_CHARTER_20261024.md`, `ARCHITECT_DECISION_CONTINUITY_PROTOCOL_20261110.md`, `CHECKPOINT.md`, актуальные items `ARCHITECT_INBOX.md` и BOARD. Владелец делегировал архитектору окончательные внутренние инженерные решения; документы и H1/H2 дают evidence, но не право вето. Исключение — фундаментальное изменение стратегического замысла Amai: отказ от Graph First/Graph Core, смена назначения или центральной системы памяти/truth/privacy, а также полное удаление/замена крупной продуктовой подсистемы или ключевой возможности, меняющей логику продукта. Сначала представить владельцу причины, альтернативу, влияние на продукт и последствия и получить его позицию. Обычную реализацию внутри принятой цели архитектор выбирает и исполняет самостоятельно. См. обязательную запись делегации в workbench.

При подключении дополнительных ChatGPT-аккаунтов, приглашениях, распределении ролей, работе с общим project mailbox или восстановлении старой рабочей линии обязательно прочитать `.agents/skills/amai-multi-account-team/SKILL.md`. Он описывает полный порядок командной работы Amai через Chat2Agent и DevSpace; личные mailbox разных аккаунтов остаются изолированными.

Если агент подключился к проекту и должен честно продолжать работу, он должен работать так:

1. Открыть `AGENTS.md`.
2. Обновить machine-readable preflight snapshot:
   - `./scripts/agent_preflight.sh --json`
3. Только после этого открыть этот документ.
4. Открыть `IMPLEMENTATION_STATUS.md`.
5. Понять:
   - что уже materialized;
   - что ещё нет;
   - какой этап следующий;
   - есть ли blocker.
6. Только потом открывать:
   - `ARCHITECTURE.md`;
   - если H0 явно возвращает code indexer, Qdrant, retrieval, performance, benchmark или observability в активный внутренний Amai scope: читать `docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md`, `config/indexer_world_class_targets.toml` и `config/amai_vector_retrieval_targets.toml`; до правки перечислить affected contours и их target status; для Resource Governor/host telemetry/dashboard integration дополнительно читать `docs/RESOURCE_GOVERNOR_DASHBOARD_INTEGRATION_DESIGN.md`. Не активировать деактивированный внешний indexer Skill/Working Memory и не создавать внешнюю роль исполнителя; TaskCtl scope и назначение H0 внутри H1–H3 обязательны.
   - для активной graph-first работы: IMPLEMENTATION_STATUS.md section Graph-first Restore Authority & Evidence Dependency Graph, IMPLEMENTATION_GATES.md, and AMAI_TASK_TREE_PLAN.md;
   - `OPERATIONS.md`;
   - `AMAI_GLOBAL_MEMORY_ROADMAP.md`;
   - `MAINTAINABILITY_ENFORCEMENT.md`, если изменение stage-based, архитектурное или затрагивает critical zone; для остальных содержательных правок этот документ всё равно остаётся binding law, а не опцией;
   - `IMPLEMENTATION_GATES.md`, если работа stage-based;
   - частные планы, если задача про их модуль.
7. Если работа implementation-stage:
   - идти по checkbox/checklist и по соответствующему этапу roadmap;
   - пройти `./scripts/maintainability_gate.sh --json`, если изменение не тривиальное и не purely local;
   - понимать, что gate materialize-ит trace в `.amai/onboarding/project-maintainability-gate-state.json`;
   - если как часть значимого шага меняется `docs/IMPLEMENTATION_STATUS.md`, подтвердить это через `./scripts/implementation_status_sync_guard.sh --json`;
   - перед изменением checkbox значимого этапа пройти `./scripts/maintainability_stage_close_guard.sh --json`;
   - если изменение маленькое и purely local, всё равно не нарушать `MAINTAINABILITY_ENFORCEMENT.md`; отсутствие отдельного gate-run не является разрешением игнорировать standard;
   - открыть matching section в `IMPLEMENTATION_GATES.md`;
   - если для этапа уже есть готовый внутренний test/proof harness, использовать сначала его;
   - не ждать, пока пользователь отдельно напомнит про обязательный внутренний proof из подходящего bundle;
   - если touched surface включает retrieval/vector lane, запускать внутренние accuracy/scope/isolation/performance proofs; external/Qdrant evaluation deferred until product readiness;
   - если harness публикует результат в dashboard, после прогона проверить и dashboard surface;
   - если contour не surfaced в dashboard, а для него закреплён raw-result lane, использовать именно raw result;
   - не считать reduced-sample benchmark stage-close proof;
   - не перепрыгивать через этапы;
   - не переоткрывать locked-решения.
8. После каждого значимого подшага:
   - tests;
   - manual check;
   - debug/fix;
   - retest;
   - update `IMPLEMENTATION_STATUS.md`;
   - keep the mandatory specialist-team workflow from `AGENTS.md` materialized through
     `agent_workflow_guard` and `workflow_promotion_state`;
  - if embedded MCP startup succeeds but the runtime state has a stale startup-contract SHA or
    misses `agent_workflow_guard` / `workflow_promotion_state`, treat that success as
    `stale_embedded_mcp_session`, run local `./scripts/continuity_startup.sh`, continue from the
    self-healed local payload in the same session, and keep reconnect only as diagnostic fallback
    for repeated transport/runtime failure;
     if local reconcile is unavailable, treat it as a report blocker;
   - before any final/report-style answer, make sure every plan item has specialist consensus and
     bughunter-style review;
   - before any substantive user-facing report, run `./scripts/proof_before_report.sh` and do not report while it fails; this guard also checks startup redirect freshness, so the newest promoted workline must already be reflected in the runtime state before you speak;
   - write continuity handoff.

Простое правило:
- агент не должен сначала “изучать весь репозиторий наугад”;
- сначала он обязан пройти preflight gate и этот документный входной алгоритм.

## Дерево решений агента

Это можно представлять не как россыпь документов, а как жёсткое дерево.

### Корень

В корне лежат главные документы:
- `AGENTS.md`
- `README.md`
- `AMAI_SYSTEM_OVERVIEW.md`
- `AGENT_START_HERE.md`
- `IMPLEMENTATION_STATUS.md`

Смысл корня:
- понять, что это за проект;
- понять общую концептуальную картину;
- понять current-state;
- понять target-state;
- понять, что делать прямо сейчас.

### Ствол

Стволом считается `IMPLEMENTATION_STATUS.md`.

Почему:
- там видно, что уже закрыто;
- что ещё не закрыто;
- какой этап следующий;
- по какому checkbox идти дальше.

Простое правило:
- если агент не понял, на каком этапе проект находится сейчас, он ещё не дошёл даже до ствола;
- начинать работу в коде раньше этого нельзя.
- canonical implementation ladder и запрет dashboard-first drift держатся не здесь, а в
  `IMPLEMENTATION_STATUS.md`; если работа началась с витрины раньше foundation/workline слоя, это
  считается ошибкой, а не допустимым ускорением.

### Ветви

От ствола агент идёт по одной из ветвей.

#### Ветвь 1. Current-state разбор или bugfix

Если задача про то, как проект работает уже сейчас:
- открыть `ARCHITECTURE.md`;
- открыть `OPERATIONS.md`;
- при необходимости смотреть runtime, schema, scripts и код;
- не путать это с target-state roadmap.

#### Ветвь 2. Новый implementation-stage

Если задача про развитие memory fabric:
- открыть нужный checkbox в `IMPLEMENTATION_STATUS.md`;
- перейти по ссылке в точный этап roadmap;
- работать только внутри этого этапа;
- не перепрыгивать через ещё не закрытые этапы.

#### Ветвь 3. Модульная работа

Если задача касается конкретного модуля:
- task/graph memory:
  - `AMAI_TASK_TREE_PLAN.md`;
- tokenomics:
  - сначала `TOKENOMICS_SIDECAR_ARCHITECTURE.md` как целевая архитектура и обязательный закон изоляции от Memory Core;
  - `TOKEN_LEDGER.md` использовать только как исторический/current-code reference для migration и аудита прежних метрик, не как target specification;
- compare/eval/dashboard:
  - `AMAI_COMPARE_EXPERIMENT_PLAN.md`;
- остальное:
  - master-roadmap + профильный current-state документ.

#### Ветвь 4. После значимого подшага

После любого значимого куска работы агент обязан вернуться к стволу:
- обновить `IMPLEMENTATION_STATUS.md`;
- убедиться, можно ли ставить checkbox;
- записать continuity handoff;
- только потом идти дальше.

То есть это не одноразовое дерево.
Это рабочий цикл:
- корень;
- ствол;
- нужная ветвь;
- обратно в ствол.

## Что это за проект

`Amai` — это отдельный внешний memory/retrieval/continuity инструмент для ИИ-агентов.

Он нужен затем, чтобы агент:
- не терял рабочую линию между разными рабочими поверхностями и сессиями;
- не смешивал разные проекты по умолчанию;
- поднимал полезный context pack вместо лишнего шума;
- имел source-of-truth вне IDE и вне одного конкретного чата;
- мог работать в multi-agent и multi-project режиме без тихих утечек памяти.

Проще говоря:
- это не “один длинный чат”;
- это не “ещё один vector search”;
- это не “только task tree”.

Это отдельный backend/tooling contour памяти и continuity для агентов.

Каноническая framing здесь такая:
- `Amai` — независимое ядро памяти и continuity;
- чат, окно IDE, новая сессия, `.txt` файл или другой client surface — только способ получить из
  `Amai` уже восстановленное рабочее состояние;
- transcript/history чата не является source of truth для памяти проекта.

## В каком состоянии проект сейчас

Ниже честное состояние проекта на сегодня.

### Что уже materialized

Уже есть и реально работает baseline:
- `continuity startup` как machine-readable front door;
- `agent preflight` как machine-readable doc/status front door;
- `working-state` и `chat-start restore` baseline;
- `ExecCtl` первый durable contour:
  - `project_task_ledger`;
  - `pending_return`;
  - `active lease`;
- `PostgreSQL` как truth-source;
- lexical/symbol retrieval + semantic accelerator;
- benchmark registry и measured matrix contour;
- separation между `live` и `proof/verify/benchmark` token lanes;
- install/bootstrap/onboarding/runtime контуры;
- fail-closed startup laws и continuity contract.
- `Этап 1` `scope / identity control plane` закрыт и подтверждён proof bundle;
- `Этап 2` `typed memory envelope + provenance` закрыт и materialized в truth/read pipeline;
- `Этап 3` `commitment / task graph` и `Этап 3A` `procedural seed contour` уже закрыты;
- `Этап 4` `workspace restore pack`, `Этап 5` `semantic + temporal strengthening`, `Этап 6` `multi-agent shared/private memory`, `Этап 7` `compare + benchmark plane`, `Этап 8` `procedural memory`, `Этап 9` `forgetting / consolidation / pruning` и `Этап 10` `governance / safety / evaluator loop` закрыты по текущему internal status checklist и fresh proof bundle.
- `Этап 10A. Skill-system production-grade hardening` закрыт и подтверждён proof bundle: авторизация UUID-мутаций skill-карт, rule-based evaluator, semantic trigger/rank и batch-эмбеддинг.

Важная оговорка:
- `closed` здесь означает `закрыто по внутреннему status/proof контурy проекта`;
- если текущая задача требует свежий эксплуатационный verdict, агент обязан заново прогнать matching bundle из `IMPLEMENTATION_GATES.md`;
- если fresh internal proof/dashboard/raw lane не подтверждены, агент обязан пометить claim как `proof-refresh-required` или `not-fully-materialized`; external benchmark maturity отдельно помечается как deferred/not evaluated и не блокирует product readiness.

### Что уже есть, но ещё не является полной целевой реализацией

Есть сильный промежуточный baseline:
- continuity между рабочими поверхностями уже работает на prompt/machine-readable стороне: любая новая или возобновлённая рабочая поверхность обязана сначала выполнить `amai_continuity_startup` и получить `chat_start_restore.prompt_text` вместе с ExecCtl `startup_next_action`, `required_return_task` и `required_task_set`; graph tree/ledger/validation не входят в model-visible summary до прохождения principal/ACL и snapshot-consistency gates;
- host-side auto-open clean surface (VS Code public bridge) удалён; seamless transition обеспечивается continuity restore, а не автооткрытием окна;
- reconnect/fresh-chat assist всё ещё surfaced по реальному клиенту, но теперь это manual fallback, а не замена auto-open;
- pending return и resume obligations уже surfaced;
- dashboard/eval/compare contours уже есть;
- scientific reinforcement overlay уже начат как отдельная queue-driven надстройка поверх Stage 7 / 9 / 10;
- часть probabilistic/statistical surfaces уже production-visible только как bounded advisory/read-only slices, а не как truth-authoritative decision layer.
- `KAN-style context-pack utility explain` уже зафиксирован в
  `AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md` как `Candidate Queue 4A`, но только
  со статусом `research_candidate / spec_only / not_materialized`; это не live
  runtime contour и не core roadmap promise.

### Что ещё не materialized полностью

Пока ещё не доведены до полного target-state:
- полноценный graph-wide restore continuity beyond уже materialized `workspace_restore_pack`;
- по-настоящему бесшовное продолжение длинной работы через новые client/runtime surfaces с
  несколькими старыми линиями работы; continuity restore уже переносит контекст, но live-доказательство автоматического запуска `amai_continuity_startup` на каждом клиенте остаётся за рамками этого baseline.
- external long-term memory benchmark registry из `IMPLEMENTATION_GATES.md` intentionally deferred until product readiness. Historical LongMemEval/MemoryAgentBench/LoCoMo/AMA-Bench prep and bounded-run notes below are provenance only; do not run or refresh them before explicit post-readiness authorization. Their absence does not block internal product readiness.
- Historical only: the old bounded `MemoryAgentBench / accurate_retrieval` profile recorded mixed retrieval-support results. It is not current release evidence, is not to be rerun before product readiness, and does not block the internal release gate.
- Queue 1 scientific benchmark honesty ещё не равна финальному automatic promotion: measured approval остаётся human-gated.
- Queue 4 regression explain surface production-visible, но measured regression quality на live sample остаётся `insufficient_sample`, пока не накоплен двусторонний sample contour.
- Queue 5 capacity forecast surface production-visible только как forecast-only/read-only contour; exact live window values из `observe snapshot` не являются долговечным implementation-status claim.
- host-side clean-chat auto-migration удалена: compact-chat launch state machine (`available_not_requested`, `bridge_unavailable`, `disabled_by_policy`, `requested`, `launch_failed`) и VS Code public bridge больше не являются частью architecture. Seamless transition теперь означает, что агент в новом чате автоматически получает контекст через `amai_continuity_startup`; live client-open/session proof всё ещё требуется перед тем, как называть UX полностью seamless для конкретного клиента.

### Главная честная оговорка

Continuity restore уже materialized: новый или возобновлённый чат получает `chat_start_restore` и компактный `working_state_restore` из PostgreSQL, если клиент следует managed startup instruction и вызывает `amai_continuity_startup`. Graph tree/ledger остаются shadow/operator-only read models и не выдаются в model-visible startup summary или persisted runtime artifact до прохождения principal/ACL и snapshot-consistency gates.

То есть:
- continuity и restore уже есть и являются определением бесшовного перехода;
- host-triggered auto-open чистой поверхности удалён и больше не считается необходимым условием;
- оставшийся gap — live-доказательство того, что каждый поддерживаемый клиент действительно автоматически вызывает `amai_continuity_startup` на новой поверхности, не требуя от пользователя ручного копирования prompt.

Это не скрытый баг документации.
Это один из главных product outcomes всего утверждённого roadmap.

## Чем руководствоваться

Агент не должен одинаково читать все документы подряд без понимания их роли.

### Документы про current-state

- `AGENTS.md`
  - обязательный startup law, runtime discipline, fail-closed правила.
- `README.md`
  - продуктовая картина и базовый старт.
- `docs/IMPLEMENTATION_STATUS.md`
  - живая короткая сводка:
    - что уже сделано;
    - что ещё нет;
    - что сейчас в работе;
    - какой этап следующий.
- `docs/ARCHITECTURE.md`
  - текущий materialized baseline и долговременные архитектурные законы.
- `docs/OPERATIONS.md`
  - как новый слой должен доказываться, проверяться и fail-closed защищаться.

### Документы про target-state

- `docs/AMAI_GLOBAL_MEMORY_ROADMAP.md`
  - главный target-state roadmap и канонический порядок внедрения.
- `docs/AMAI_TASK_TREE_PLAN.md`
  - частный план по модулю `Commitment / Task Graph`.
- `docs/AMAI_COMPARE_EXPERIMENT_PLAN.md`
  - частный план по compare/eval/dashboard surface.

### Простое правило чтения

- если нужно быстро понять, где проект находится прямо сейчас:
  - сначала читать `IMPLEMENTATION_STATUS`;
- если нужно понять, как проект работает сейчас:
  - читать `README`, `ARCHITECTURE`, `OPERATIONS`;
- если нужно понять, что строим дальше:
  - читать `AMAI_GLOBAL_MEMORY_ROADMAP`;
- если задача касается конкретного модуля:
  - затем читать его частный план.

## Что делать прямо сейчас

Для нового инженерного шага правильный порядок такой:

1. Сначала открыть `IMPLEMENTATION_STATUS` и увидеть, что уже сделано, а что нет.
2. Потом понять, это задача про current-state fix или про следующий roadmap stage.
3. Если это roadmap-внедрение, не перепрыгивать через этапы.
4. Брать следующий незавершённый этап из master-roadmap.
5. Перед кодом проверить:
   - proof/gate;
   - migration path;
   - kill-switch;
   - fail-closed поведение;
   - impact на truth, speed, quality и isolation.
   - и отдельно: не покупается ли одна ось проекта ценой тихой деградации другой.
6. После подшага сразу делать:
   - tests;
   - manual check;
   - debug/fix;
   - retest.
7. После этого обновлять `IMPLEMENTATION_STATUS` и continuity handoff.

## Какой этап следующий

Сейчас основной Stage 0-10 checklist закрыт по текущему internal status snapshot и fresh proof-refresh bundle.

### Ближайший обязательный контур

Ближайшая работа теперь не новый Stage 11 и не возврат к Stage 8.

Текущий обязательный контур:
- scientific reinforcement overlay из `AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md`;
- если задача касается `KAN` / Kolmogorov-Arnold / context-pack utility
  explainability, source-of-truth сейчас живёт именно в `Candidate Queue 4A`
  этого документа, а не в `IMPLEMENTATION_STATUS.md` как materialized feature;
- status-truth / proof-refresh аудит для claims, которые в документах названы `закрыто`, `green`, `materialized` или `работает`;
- устранение cross-doc drift между `IMPLEMENTATION_STATUS.md`, `AGENT_START_HERE.md`, `AMAI_GLOBAL_MEMORY_ROADMAP.md`, `IMPLEMENTATION_GATES.md`, `README.md` и machine-readable preflight state.

Что это значит practically:
- если claim уже закрыт, но fresh proof не прогнан в текущей рабочей линии, он не должен звучать как свежий green verdict;
- external prep/synthetic smoke and bounded benchmark artifacts are not current product-readiness evidence; do not claim external benchmark-grade maturity before a separately authorized post-readiness evaluation;
- если runtime surface возвращает `insufficient_sample`, `pending_human_review`, `blocked`, `partial` или `proof-refresh-required`, документация должна показывать именно это состояние;
- если proof реально красный, соответствующий checkbox или status claim должен быть снят до исправления и повторной проверки.

Fresh proof-refresh 2026-04-24:
- `proof_benchmark_contamination_preflight.sh` is green;
- `proof_mcp_task_matrix.sh` is green after strict-heavy contamination preflight and explicit failed-run artifact handling;
- `proof_observability.sh` is green; dashboard `MCP task matrix compare` no longer degrades to `ещё нет данных`;
- Historical/deferred only: previous `proof_memory_external_benchmarks.sh` runs covered dataset prep and synthetic smoke; do not rerun or count them toward current product readiness;
- therefore Stage 10 is again fresh-green, while historical red runs remain useful root-cause context only.

Fresh proof-refresh 2026-04-25:
- Historical/deferred record: `proof_memory_external_benchmarks.sh` previously ran in the prep/synthetic-smoke boundary; it is not part of the current workflow.
- MemoryAgentBench prep produced multi-GiB normalized/request artifacts, so agents must not treat this proof as a cheap recurring full benchmark runtime or as external maturity.
- `proof_observability.sh` reran green for Queue 4/5 read-only dashboard/raw snapshot guardrails only. It does not prove measured regression quality or durable capacity-quality numbers.

Fresh bounded real runtime 2026-04-26:
- `proof_memory_external_real_bounded.sh` proves a limited, dataset-specific LongMemEval `longmemeval_s_cleaned` runtime+baseline-score lane with retrieval-backed relaxed query retry.
- `proof_memory_external_real_bounded_ama_bench.sh` proves a limited, dataset-specific AMA-Bench `ama_bench_manual` runtime+baseline-score lane while keeping the official scorer contract unavailable/blocker-visible.
- It does not prove full external benchmark-grade maturity or official upstream scorer parity.
- Relaxed retry proves retrieval participation only, not semantic precision.

### Что нельзя делать сейчас

Нельзя:
- продолжать писать, что ближайший этап `Этап 8` или `Этап 1`;
- считать Stage 0-10 fresh-green без matching fresh proof bundle и dashboard/raw parity;
- принимать old docs line anchors за source-of-truth;
- запускать external datasets/judges/scorers до product readiness и отдельного разрешения владельца;
- выдавать advisory/projection surfaces за truth-authoritative runtime.

## Короткая карта внедрения

Ниже короткая карта, чтобы агент не потерял порядок.

1. `Memory Fabric model`
   - общая модель уже зафиксирована в документах.
2. `Scope / Identity Control Plane`
   - следующий кодовый этап.
3. `Typed Memory Envelope + Provenance`
   - сразу после scope plane.
4. `Commitment / Task Graph`
   - после scope и provenance.
5. `Early Procedural Seed`
   - ранний управляемый слой навыков.
6. `Workspace Restore Pack`
   - богатый restore вместо task-centric restore.
7. `Semantic + Temporal strengthening`
8. `Shared/Private multi-agent memory`
9. `Compare + Benchmark plane`
10. `Full Procedural Memory`
11. `Forgetting / Consolidation / Pruning`
12. `Governance / Safety / Evaluator loop`
13. `Skill-system production-grade hardening (Stage 10A)`
    - инкрементальный upgrade поверх Stage 10; авторизация skill-карт, rule-based evaluator, semantic rank/batch-embed.
14. `Scientific reinforcement overlay` — текущий ближайший фокус вне core Stage-лестницы.

Подробности этапов живут в [AMAI_GLOBAL_MEMORY_ROADMAP.md](AMAI_GLOBAL_MEMORY_ROADMAP.md).

## Что предусмотреть заранее

Агент не должен кодить “на удачу”.

Перед любым значимым этапом нужно заранее предусмотреть:
- machine-readable контракт;
- proof или честный evidence gap;
- migration plan;
- kill-switch;
- rollback path;
- audit/provenance след;
- fail-closed поведение;
- scope/isolation последствия;
- benchmark или eval impact;
- обновление документации и continuity handoff.

Отдельно обязательно применять `docs/standards/MAINTAINABILITY_SUPPORTABILITY_EVOLVABILITY_ANTI_HARDCODING_STANDARD.md` §28 `Safe Evolution / Upgrade Compatibility`: проектировать не только первую установку, но и последовательные обновления Amai и всех внешних зависимостей. Для каждого существенного изменения заранее определить versioned contracts, supported-version matrix, expand/migrate/verify/contract или rebuild path, mixed-version compatibility, resumable/idempotent migration, canary/stop conditions, kill-switch, rollback либо forward-fix, backup/restore proof и post-upgrade parity/security/performance checks. Нельзя считать, что откат бинарника автоматически откатывает схему или данные.

Upgrade-law для любого нового слоя простой:
- сначала фиксируем baseline затронутого контура;
- затем называем риск по `speed / accuracy / quality / truth`;
- затем выбираем полный stage-local и companion non-regression bundle;
- и только потом делаем promotion-решение.

## Чего нельзя делать

Агент не имеет права:
- считать `Qdrant` или UI source-of-truth;
- смешивать current-state и target-state как будто они уже одно и то же;
- перескакивать через `scope` и `provenance` к более “красивым” слоям;
- подмешивать unrelated projects “по смыслу”;
- молча считать seamless continuity уже решённой;
- внедрять новый слой без stage gate и rollback path;
- сохранять секреты в continuity или memory.

## Короткий итог

Если совсем коротко:
- `Amai` уже имеет сильный current-state baseline;
- глобальная memory fabric уже спроектирована;
- Stage 0-10 и Stage 10A закрыты по текущему internal status checklist и fresh proof bundle, а fresh proof всегда берётся из matching bundle, а не из старой фразы в документации;
- главный ближайший фокус:
  - scientific reinforcement overlay;
  - status-truth / proof-refresh аудит;
  - устранение cross-doc drift;
- главный общий закон:
  - скорость, точность, качество и правдивость нельзя разменивать друг на друга;
- главный продуктовый outcome:
  - по-настоящему бесшовное продолжение работы в новом чате через automatic `amai_continuity_startup` restore.


## Graph Core formal oracle R5 — current candidate (2026-11-12)

- Workbench target: `/home/art/amai-workbench/notes/H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_PLAN_R5_20261112.md`.
- SHA-256: `1b58baec4222c8212ccec61dc811e552ad46dbfdeafb6f76c8f4b4d33c50545c`; 3019 lines / 219075 bytes; regular mode0600.
- Immutable R4 prefix: exact first 153,517 bytes; 50 invariants and 50 properties.
- Architect disposition: `H3_GRAPH_CORE_DELTA_PUBLICATION_FORMAL_ORACLE_R5_ARCHITECT_DISPOSITION_20261112.md`, SHA-256 `d14b6cc3a478366c98aed2c1c7f85f40ce7f7e223efd769549cf7a40b870eae2`.
- Scope: operation-level control authority; per-sink privacy convergence and separate delivery receipts; closed TenantVisibleResult; complete S_R5 state; LIVE-only RenewPin and pre-base-read pin guard; exact cancellation receipt; Stage4A non-waiver; 0B/0C boundary; transient WMA vs durable retrieval-touch separation.
- R5 is accepted only as a candidate for H1/H2/H3 exact-hash post-audits. All properties remain NOT_RUN. No source/DB/runtime/implementation/release authority.
- R4/R3 and all reports remain immutable historical predecessors.

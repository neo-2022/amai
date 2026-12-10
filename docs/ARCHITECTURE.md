modified_at: 2026-05-29 20:04 MSK
Ручная сверка guide/docs: 2026-05-29 20:04 MSK

# Architecture

> Для изменений code-indexer/retrieval/performance архитектурные решения сверяются с обязательным нормативом `docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md`, машинным реестром `config/indexer_world_class_targets.toml` и каноническим vector profile `config/amai_vector_retrieval_targets.toml`; текущие этапы и доказательства — в `notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md`. Норматив не отменяет canonical source-of-truth и isolation laws, а дополняет их измеримыми performance/quality constraints.

## Важная оговорка про роль этого документа

Этот документ описывает прежде всего:
- текущий materialized architectural baseline;
- долговременные архитектурные законы проекта;
- текущие source-of-truth и retrieval laws.

Он не является полным target-state roadmap всей будущей памяти.

Если нужно понять:
- где проект находится сейчас;
- что уже реализовано;
- какой этап следующий;
- как current-state соотносится с future memory fabric;

сначала откройте [AGENT_START_HERE.md](AGENT_START_HERE.md), а затем [AMAI_GLOBAL_MEMORY_ROADMAP.md](AMAI_GLOBAL_MEMORY_ROADMAP.md).

## Главный закон: память Core первична, Tokenomics вынесена наружу

Память — основной продукт Amai. Её скорость, точность, полнота, truth semantics и способность вернуть уже запомненное не должны зависеть от токеномики, финансовых расчётов, provider API, отчётности или прогнозов.

Tokenomics — отдельный, необязательный Sidecar с собственным процессом, хранилищем, connection pools, worker pool, credentials и resource quotas. Обычные memory операции не вызывают его, не ставят ему задачи, не пишут аналитические события и не ждут его ответа. Никаких callbacks/try_send/queue/IPC/SQL/provider calls из remember, recall, retrieval, context-pack, Continuity, ExecCtl или startup ради аналитики.

Sidecar работает по независимым read-only источникам: provider usage/invoice exports, клиентским usage records, ранее существующим артефактам и отдельному host telemetry. Если источника нет, показатель остаётся unknown; запрещено возвращать аналитические writes в Memory Core ради полноты отчёта.

Tokenomics не имеет права влиять на memory ranking, выбор воспоминаний, trust/currentness, task/evidence graphs, context-pack composition, restore/fallback или содержание ответа. При остановке/перегрузке/удалении Sidecar Memory Core должен работать без изменения результата и доступности. Не допускается конкуренция за Core workers, locks, queues, CPU/RAM quotas или DB pools.

Полная целевая спецификация: [TOKENOMICS_SIDECAR_ARCHITECTURE.md](TOKENOMICS_SIDECAR_ARCHITECTURE.md). Старый [TOKEN_LEDGER.md](TOKEN_LEDGER.md) — справочник прежних метрик и migration evidence, а не target architecture.

## Цель

`Amai` должен расти не только по возможностям, но и по дисциплине.

Архитектурно это означает:
- новая функциональность не имеет права ухудшать старые контуры незаметно;
- новый claim сначала должен быть machine-readable, затем proof-driven, и только потом user-facing;
- новый UX не может обгонять safety/truth semantics;
- рост ledger/history требует semantic compaction, а не бесконечного накопления без модели;
- moat `Amai` должен жить прежде всего в `semantics`, `proofs`, `evidence`, `replay corpus`
  и `failure libraries`, а не во внешнем ornament-слое.

Эти правила относятся ко всем доменам:
- retrieval;
- continuity;
- tokenonomics;
- observability;
- будущий execution-control contour.

Сделать внешний стек для ИИ-агентов, который:
- по умолчанию держит проекты раздельно;
- умеет при необходимости читать связанный проект по явным правилам;
- быстро работает локально;
- остаётся бесплатным и self-hosted;
- спокойно расширяется примерно до `10` проектов и дальше без переделки основы.

Проще говоря, это не «ещё один индексатор кода».
Это общий служебный слой для агентов, который отвечает за память, поиск, правила доступа и сбор готового контекста.

## Главные роли слоёв

### PostgreSQL

Source of truth для:
- projects;
- namespaces;
- project_relations;
- retrieval policies;
- agent identities;
- runs/sessions metadata;
- memory cards metadata;
- code document metadata;
- exact lexical lookup.

### Qdrant

Semantic accelerator:
- code chunk vectors;
- memory card vectors;
- поиск похожих по смыслу фрагментов только после того, как правила уже определили допустимую область поиска.

### Memory-card semantic retrieval

- `ami.memory_cards` в PostgreSQL — authoritative truth для scope, lifecycle и provenance.
- `src/memory_vectors.rs` — Qdrant projection: batch indexing pending cards, direct indexing карточки после `amai_memory_remember`, semantic candidate search и cleanup неактивных points.
- `config/memory_retrieval.toml` — runtime source of truth для `minimum_semantic_similarity` и `semantic_preferred_fraction`; значения являются стартовой operational policy, а не доказательством benchmark-grade precision.
- MCP recall сначала выполняет scoped PostgreSQL lexical lookup, затем при доступности политики/эмбеддингов/Qdrant добавляет semantic-only кандидатов. Каждый векторный hit повторно проверяется по PostgreSQL на project, namespace, `status=active` и `truth_state=current`.
- Ошибка семантического слоя или invalid policy не должна ломать lexical fallback. Qdrant никогда не авторитетен для разрешения доступа или истины.
- Изменение threshold или fusion поведения требует внутренних retrieval accuracy/isolation regressions и обновления соответствующего memory-retrieval evidence. Внешняя benchmark calibration намеренно отложена до product readiness и не является текущим gate; benchmark-grade claims без отдельной post-readiness оценки запрещены.

### S3-compatible storage

Artifact plane:
- transcripts;
- snapshots;
- context bundles;
- raw evidence files.

Человечески:
- это слой, куда складываются тяжёлые артефакты;
- он не решает, что агенту можно видеть;
- он только хранит уже разрешённые результаты.

### NATS Core + JetStream

Event/work plane:
- indexing tasks;
- planner events;
- retries;
- fan-out notifications.

## Benchmark control plane

`Amai` держит benchmark-ориентиры не как набор заметок в чате, а как machine-readable registry:
- `config/benchmark_matrix.toml`
- `src/benchmark_matrix.rs`
- `config/mcp_task_matrix.toml`
- `src/mcp_task_matrix.rs`
- `config/memory_task_matrix.toml`
- `src/memory_task_matrix.rs`

Зачем это нужно:
- не терять связь между нашими proof-контрами и внешним benchmark landscape;
- видеть, какие benchmark-семейства уже mapped или materialized;
- не спорить каждый раз заново, что проверять следующим по `MCP`, `continuity`, `coding`, `multi-agent isolation` и будущим browser или GUI contour-ам.

Источник внешней карты:
- `philschmid/ai-agent-benchmark-compendium`
- <https://github.com/philschmid/ai-agent-benchmark-compendium>
- `Letta Leaderboard`
- <https://www.letta.com/blog/letta-leaderboard>

Важный архитектурный закон:
- внешний compendium для `Amai` — это не runtime dependency;
- это benchmark taxonomy, которую мы переводим в свой Rust-first registry и потом уже привязываем к нашим собственным proof и hostile harness-ам.

Отдельный важный слой здесь:
- `benchmark_matrix.toml`
  - карта benchmark-классов и их продуктового статуса для `Amai`;
- `mcp_task_matrix.toml`
  - уже живой measured eval contour для MCP-класса задач.
- `memory_task_matrix.toml`
  - отдельный measured eval contour для памяти:
  - `core read`
  - `core write`
  - `core update`
  - `archival read`
  - `archival write`
  - `archival update`
  - `multi-agent isolation`
  - `multi-project isolation`

То есть первая матрица отвечает на вопрос:
- что именно нужно benchmark-ить вообще?

А вторая отвечает:
- какие конкретные MCP-задачи `Amai` уже реально проходит и с какими measured цифрами?

А третья отвечает:
- какие memory-задачи `Amai` уже реально проходит и сохраняет ли он рабочее состояние честно, а не только красиво рассказывает про память.

Не source of truth для state/policy.

### tree-sitter

Code structure plane:
- symbol extraction;
- module/function/type boundaries;
- symbol-aware chunking.

Человечески:
- этот слой понимает форму кода, а не только текст;
- поэтому агент может искать не только по словам, но и по функциям, типам и модулям.

### SQLite edge cache

Локальный cache агента:
- exact results;
- recent context packs;
- local FTS retrieval;
- cached document slices для быстрых повторных сессий.

### LanceDB

Не ядро.
Только optional local semantic edge cache при offline/local-first режиме.

## Retrieval modes

- `local_strict`
- `local_plus_related`
- `explicit_foreign`
- `audit_global`

В понятных словах:
- `local_strict`
  - смотреть только текущий проект;
- `local_plus_related`
  - смотреть текущий проект и явно связанные с ним;
- `explicit_foreign`
  - смотреть чужой проект только по прямой команде или политике;
- `audit_global`
  - редкий режим общего аудита.

## Provenance minimum

Каждый fragment обязан хранить:
- `source_project`
- `repo_root`
- `commit_sha`
- `path`
- `symbol`
- `chunk_id`
- `source_kind`
- `trust_level`

## Project identity vs runtime bindings

`Amai` не имеет права считать, что логический проект равен одному-единственному `repo_root`.

Иначе continuity ломается при любом из сценариев:
- project relocation;
- новый чат в другом окне;
- другой агентный клиент;
- смена IDE;
- временный старый worktree рядом с новым.

Поэтому архитектурный law теперь такой:
- source of truth для project identity — это `project_code`;
- текущий primary path хранится в `ami.projects.repo_root`;
- дополнительные path bindings живут в отдельном `project root alias / relocation contour`;
- path-based resolvers обязаны читать этот contour, а не только primary root;
- exact root, ancestor root и relocated/descendant hints должны возвращать canonical project record
  из `ami.projects`, а не alias-row из `ami.project_repo_roots`;
- подпапка внутри уже bound root является repo-root hint для существующего project, а не поводом
  заводить второй project с похожим именем;
- parent/root hint, под которым найдено несколько child project bindings, считается ambiguous и
  обязан fail-closed остановиться;
- continuity startup должен сначала доверять canonical `repo_root` hint, а stale client-side
  `project` code принимать только если он не конфликтует с resolved project;
- cross-project path steal обязан fail-closed останавливаться.

Это даёт два инварианта сразу:
- continuity переживает перенос проекта в новый path;
- чужой проект не может молча присвоить старый root через повторную регистрацию.

Отсюда следует ещё один архитектурный law:
- `project identity` и `client/runtime binding` — это разные слои;
- открыть папку проекта в IDE ещё не означает, что continuity автоматически восстановится;
- auto-restore обязан выполняться клиентским startup contour после разового подключения клиента
  к `Amai`;
- пользователь не должен вручную запускать restore в каждом новом чате.

## First ExecCtl slice

Полный workflow/state-machine layer для `ExecCtl` ещё впереди, но первый durable task store
в `PostgreSQL` уже materialized поверх restore-side contour.

Его задача простая:
- новый `continuity handoff` не должен тихо стирать предыдущую рабочую линию;
- same-thread same-scope competing handoff должен fail-closed без explicit promotion contract;
- если агент временно уходит на другой contour того же проекта, предыдущая линия должна
  сохраниться как machine-readable `pending return`;
- новый startup/restore обязан поднять не только active line, но и suspended workline,
  к которой потом надо вернуться.

Для этого baseline сейчас materialize-ит:
- `pending_return_queue`
- `pending_return_summary`
- `required_task_set`
- `required_task_set_summary`
- `execctl_resume_state`
- `execctl_resume_contract`
- `execctl_resume_contract_summary`
- `startup_next_action`
- `startup_next_action_summary`
- `project_task_tree`
- `project_task_tree_summary`
- `project_task_ledger`
- `project_task_ledger_summary`
- `ami.execctl_task_ledger_entries`
- `execctl_active_lease`
- `execctl_active_lease_summary`
- `ami.execctl_task_leases`

Graph tree/ledger projections are internal shadow/operator read models only. They are not admitted
into the model-visible MCP startup summary or persisted startup runtime artifact until principal/ACL
binding, complete visibility generation, and same-snapshot consistency gates pass. ExecCtl lease and
required-return fields remain the only admitted startup control surface.

Truthful статус теперь такой:
- `working_state` всё ещё собирает restore-side append-only ledger как fallback/shadow lane;
- каждый `continuity_handoff` параллельно пишет durable task entry в `ami.execctl_task_ledger_entries`;
- startup/restore предпочитает этот durable SQL lane и только при его отсутствии падает обратно
  на restore-side ledger.

Это ещё не финальный workflow engine, но уже fail-closed защита против silent preemption и против
тихой потери project-bound task inventory после compaction, relocation или client switch.
Новый слой `execctl_resume_contract` нужен именно затем, чтобы pending worklines поднимались не
как свободный human hint, а как machine-readable `required_return_task`.
Если один пользовательский запрос несёт несколько явных подпунктов, они теперь должны жить не
в `details`-тексте, а в отдельном machine-readable `required_task_set`, чтобы startup/runtime не
мог silently narrow обязательный объём работы после первого частичного успеха.
Отдельный active-lease слой нужен затем, чтобы startup видел не только дерево задач и обязательство
к возврату, но и живого владельца текущей линии.

Архитектурное следствие для runtime:
- `continuity startup`, `restore`, `answer` и `handoff` теперь сами выполняют schema-sync перед
  чтением/записью `ExecCtl` durable lanes;
- partial-upgrade не должен рвать новый startup contour только потому, что старая БД ещё не
  материализовала `ami.execctl_task_leases`.

Архитектурный закон здесь такой:
- continuity не равна “последний headline победил”;
- project-bound task memory должна помнить и active line, и обязательные линии к возврату,
  и выводить их не только как открытое дерево задач проекта, но и как append-only handoff ledger;
- любой следующий `ExecCtl` layer должен расти поверх этого состояния, а не заменять его
  prompt-договорённостью.

## Startup Stale-Success Reconcile

`amai_continuity_startup` success сам по себе не является достаточной правдой, если embedded MCP
сервер старее workspace startup contract.

Canonical transition:
1. `MCP startup success`.
2. Агент читает `.amai/continuity/project-chat-startup-state.json`.
3. Если обнаружен stale-success признак:
   - startup-contract SHA не совпал;
   - нет `agent_workflow_guard`;
   - нет `workflow_promotion_state`;
   - нет lineage/source event id;
   - `workflow_promotion_state.source_event_match != true`;
   - `gate_semantics_consistent != true`.
4. Success понижается до `stale_embedded_mcp_session`.
5. Агент обязан выполнить local CLI reconcile:
   - `./scripts/continuity_startup.sh --repo-root ... --namespace ... --json`.
6. До успешного local payload отчёт пользователю запрещён.
7. После успешного local payload агент продолжает от self-healed локального state в том же
   сеансе; reconnect helper остаётся только диагностическим fallback, если transport продолжает
   падать или следующий MCP startup снова не доходит до self-healed состояния.

Отдельный обязательный случай auto-reconcile:
- если latest `continuity_handoff` уже новее, чем последний materialized `working_state_restore`,
  startup сначала обязан перестроить restore snapshot из текущей authoritative truth и только потом
  собирать startup payload;
- новый handoff не имеет права ждать ручного refresh, пока старый `next_step` просочится в startup
  contour.

Этот contour нужен не для удобства, а для truth non-regression: stale embedded tool не имеет права
тихо перезаписать новый workflow contract старым runtime-state и тем самым обойти обязательный
specialist-team workflow.

## Compatibility contour

Чтобы стек не ломался молча при частичном обновлении компонентов, в `Amai` есть отдельный compatibility contour.

Он делает три вещи:
- хранит machine-readable профиль совместимости;
- проверяет live версии ключевых сервисов;
- сверяет профиль в коде с profile/schema записью в PostgreSQL.

Сейчас compatibility профиль удерживает:
- schema version;
- поддерживаемый major для `PostgreSQL`;
- поддерживаемый major/minor для `Qdrant`;
- поддерживаемый major/minor для `NATS`;
- S3-family check без жёсткой блокировки по vendor string.

Принцип fail-closed:
- если стек вышел за поддерживаемый профиль, `Amai` не должен молча продолжать indexing/context-pack operations;
- сначала оператор должен увидеть drift и либо вернуть совместимую версию, либо осознанно обновить compatibility manifest.

## Materialized baseline

Текущий baseline этого проекта materialize-ится как Rust-first CLI `amai`:
- `bootstrap stack`
  - применяет PostgreSQL schema;
  - создаёт app-role и grants;
  - создаёт Qdrant collections и aliases;
  - создаёт S3 buckets;
  - создаёт NATS streams;
  - создаёт SQLite edge cache.
- `project register`
  - регистрирует project root, `default` namespace и `continuity` namespace;
  - перед записью canonicalize-ит `repo_root` до абсолютного физического пути;
  - блокирует alias-регистрацию, если тот же canonical root уже принадлежит другому `project code`.
  - если тот же `project code` регистрируется на новом root, materialize-ит relocation contour:
    новый root становится primary, а старый сохраняется как `relocated_from`.
  - если старый child-root позже становится alias после регистрации parent-root для того же project,
    path-based startup должен резолвить child hint обратно в canonical parent project.
- `namespace ensure`
  - создаёт namespace внутри уже зарегистрированного проекта.
- `relation add`
  - создаёт controlled cross-project relation edge.
- `index project`
  - индексирует файлы в PostgreSQL;
  - canonicalize-ит входной index root до физического пути, чтобы `relative_path` всегда
    считался от того же canonical repo root, который уже живёт в `projects`;
  - извлекает symbols/chunks через прямые Rust grammar crates поверх `tree-sitter`;
  - пишет code chunk vectors в Qdrant;
  - пишет exact cache в SQLite.
- `context pack`
  - определяет effective retrieval mode;
  - строит visible project set через relation graph;
  - для каждого видимого проекта дополнительно разрешает только тот же `namespace` code, который запросил агент;
  - делает exact document lookup в PostgreSQL;
  - для extensionless filename-запроса может честно матчить basename без расширения
    (`CHECKLIST_00_MASTER_ART_REGART` -> `CHECKLIST_00_MASTER_ART_REGART.md`), но только внутри
    того же видимого контура и без cross-project guess;
  - делает symbol lookup в PostgreSQL;
  - делает lexical chunk lookup в PostgreSQL;
  - сначала делает semantic chunk recall в Qdrant;
  - если vector tier временно возвращает пустой результат на локальном tiny contour, использует уже найденные lexical chunks как explicit semantic fallback, не скрывая provenance;
  - если lexical/symbol/exact evidence вообще нет, а semantic hits не перекрывают query terms по path/content, делает semantic abstention вместо слабого шума;
  - materialize-ит provenance-rich context pack в PostgreSQL, SQLite edge cache и S3 context bucket.
- `mcp serve`
  - materialize-ит stdio MCP server поверх уже существующего retrieval/observability baseline;
  - отдаёт tools для `list projects`, `list namespaces`, `context pack`, `token benchmark`, `observe snapshot`, `warm cache`;
  - отдаёт prompts, которые сразу объясняют новому ИИ, что `Amai` делает и почему по умолчанию нужен `local_strict`.
- `mcp config`
  - генерирует client-specific config snippets без ручного копирования внутренних runtime настроек в IDE.

Текущий parser baseline:
- полноценный AST/symbol contour для `rust`, `toml`, `javascript`, `typescript`, `tsx`, `json`;
- честный lexical fallback для остальных файлов до добавления отдельных grammar crates.

## Verification plane

Отдельно от runtime planes у проекта теперь materialized verification plane.

Его задача:
- не только проверять, что стек поднимается;
- но и доказывать, что он:
  - fail-closed ведёт себя при partial-service loss;
  - восстанавливается после возврата сервиса;
  - держит practical latency baseline для живого `context pack` path.

Текущие verification contours:
- `scripts/proof_local.sh`
  - быстрый formatting + test + compat + status proof;
- `scripts/proof_hardening.sh`
  - repeat bootstrap, relation-aware retrieval и restart recovery;
- `scripts/proof_performance.sh`
  - end-to-end latency proof для `context pack` с hot guard `<10ms p95`, полным benchmark режимом `warmup >= 3`, `iterations >= 20` и обязательным dashboard-check, если contour публикуется на dashboard;
- `scripts/proof_accuracy.sh`
  - relation-aware precision и zero-leakage isolation proof;
- `scripts/proof_load.sh`
  - concurrent hot-load proof для reproducible QPS/error-rate baseline c guard `qps >= 5000` и `p95 < 10ms`;
- `scripts/proof_token_benchmark.sh`
  - measured token-economy proof для naivе scope vs compact context-pack render;
- `scripts/proof_token_benchmark_suite.sh`
  - multi-query token-economy proof, который мерит уже не один удачный prompt, а серию запросов и агрегирует `mean/p50/p95`;
- `scripts/proof_mcp.sh`
  - end-to-end MCP handshake/tool/prompt proof на живом fixture stack;
- `scripts/proof_hostile.sh`
  - hostile proof на `stack_meta` drift и service loss для `postgres`, `qdrant`, `minio`, `nats`;
- `cargo run -- verify benchmark ...`
  - Rust-native latency verifier с threshold enforcement;
- `cargo run -- verify accuracy ...`
  - Rust-native verifier для `cross_project_leakage`, `symbol_precision`, `semantic_precision`;
- `cargo run -- verify load ...`
  - Rust-native concurrent load verifier для `qps/error_rate/p95`;
- `cargo run -- verify token-benchmark ...`
  - Rust-native measured token-economy verifier;
- `cargo run -- verify token-benchmark-suite ...`
  - Rust-native verifier для набора запросов с честным агрегированием продуктовой экономии токенов;
- `cargo run -- verify mcp ...`
  - Rust-native verifier, который сам проходит MCP handshake, tools, prompts и tool calls;
- `cargo run -- verify hostile ...`
  - Rust-native hostile verifier с fail-closed and recovery proof.

## Observability plane

Поверх verification plane теперь materialized и отдельный observability plane.

Его задача:
- не только сказать, что сервисы поднялись;
- а снять воспроизводимый snapshot состояния стека;
- сравнить его с machine-readable SLA профилем;
- сохранить этот snapshot в PostgreSQL для следующих сравнений.

Канонические команды:
- `cargo run -- observe snapshot`
- `cargo run -- observe sla-check`
- `cargo run -- observe serve --bind 0.0.0.0:9464`

Machine-readable профиль:
- [observability.toml](../config/observability.toml)

Слои observability:
- `PostgreSQL`
  - connection saturation
  - probe latency
  - transaction counters
  - deadlocks
  - WAL bytes
- `Qdrant`
  - vectors total
  - optimization queue
  - update queue
  - resident memory
  - semantic search stage p95 через last cold retrieval benchmark
- `NATS`
  - publish probe latency
  - consumer lag
  - JetStream disk usage
- `Indexing`
  - last index throughput
 - `Accuracy`
   - cross-project leakage
   - symbol precision
   - semantic precision
- `Load`
  - hot qps
  - hot error rate
- `Token economy`
  - naive visible-scope tokens
  - context-pack tokens
  - saved tokens
  - savings factor / savings percent
  - parser coverage ratio
- `Retrieval`
  - `hot benchmark`
  - `cold benchmark`

Принцип честности:
- `hot` и `cold` retrieval не смешиваются;
- `hot` нужен для реальной скорости повторной сессии агента;
- `cold` нужен для оценки настоящего retrieval path без result-cache shortcut;
- быстрый hot-path измеряется в микросекундах и сохраняется как дробные миллисекунды, чтобы убрать ложный `0ms` эффект после агрессивной локальной оптимизации;
- exact document path в cold contour теперь не должен сканировать весь namespace через regex:
  SQL layer materialize-ит и индексирует `relative_path`, `relative_basename` и `relative_basename_stem`;
- single exact-document pack и single symbol-only pack теперь разрешены как minimal provenance contour:
  если retrieval возвращает ровно один document или ровно один symbol и больше ничего, `workspace_graph`
  собирается без полного `structure/symbol/call/import` обхода файла;
- SLA нельзя честно считать выполненным, если известен только один из этих режимов;
- scrape path Prometheus exporter обязан быть read-only;
- exporter не должен писать `system_snapshot` в PostgreSQL на каждый scrape, иначе monitoring сам начнёт искажать state и latency baseline.

## Monitoring profile

Поверх observability plane materialized и monitoring profile:
- встроенный human dashboard `/`;
- Prometheus rules;
- Grafana dashboard;
- встроенный Rust exporter `/metrics`.

Роли:
- `observe snapshot`
  - снимает и сохраняет canonical snapshot в PostgreSQL;
- `observe sla-check`
  - снимает snapshot и fail-ит при `critical`/`unknown`;
- `observe serve`
  - публикует human dashboard, raw dashboard JSON, raw snapshot JSON и Prometheus metrics;
  - не становится source of truth и не подменяет explicit snapshots.

Таким образом monitoring разделён на два слоя:
- stateful evidence layer;
- read-only runtime publish layer.

Внутри read-only runtime publish layer теперь тоже есть два подслоя:
- human-first dashboard для обычного пользователя;
- engineering scrape layer для Prometheus/Grafana.


## Graph-first task and versioned evidence graph (active extension, 2026-10-23)

PostgreSQL remains the canonical store. The task dependency graph and evidence graph are separate,
scope-bound layers joined by explicit revisioned references:

- ami.task_nodes and ami.task_node_edges hold task commitments and typed directed dependencies.
- ami.task_node_edge_events is the append-only task-edge lifecycle journal; dependency-cycle checks
  run in PostgreSQL so direct SQL writers cannot bypass the topology invariant.
- ami.evidence_nodes stores immutable references to canonical memory_item, memory_provenance,
  code_document and code_symbol records. Each node captures an entity revision; code references
  include the indexed file hash and content fingerprint, while memory references include the object
  version and policy/content fields.
- ami.evidence_nodes_currentness derives current/stale/missing/expired/quarantined state from the
  canonical source. Evidence snapshots do not silently follow a changed source.
- ami.task_evidence_edges connects a task node to one captured evidence revision. Composite scope
  foreign keys prevent cross-workspace/project/namespace links. Database row locks plus a revision
  recheck serialize evidence-link writes against source mutations; a stale reference is rejected.
- ami.task_evidence_edge_events records link creation, direct lifecycle transitions and idempotent
  stale detections. Current-only reads omit stale evidence while diagnostic reads can expose it.
- Canonical write/indexer triggers capture revisions automatically; task-node creation or binding
  updates automatically link matching current evidence, and source changes automatically audit stale
  links and propose links to the new revision. Existing sources are backfilled once at schema bootstrap.
- Startup/restore consumes a bounded evidence preview attached to visible task nodes. Only current
  revisions enter usable context; stale references are diagnostic-only, and an evidence read failure
  falls back to ExecCtl. The projection remains truth_claim=false.
  This is an internal runtime contract, not a user-operated evidence CRUD workflow.

This remains an active extension, not a claim of authority promotion. The bounded startup/restore
projection remains shadow-only (truth_claim=false); ExecCtl is still the control authority until a
separate graph/ExecCtl parity and non-regression gate passes. See IMPLEMENTATION_STATUS.md,
IMPLEMENTATION_GATES.md and AMAI_TASK_TREE_PLAN.md for the live acceptance contract.

## Graph Core — current integrated compute and resource architecture (2026-11-13)

The current product-level contract is summarized in [Graph Core, Compute and Adaptive Resource Model](GRAPH_CORE_COMPUTE_AND_ADAPTIVE_RESOURCE_MODEL_20261113.md). It connects Memory Core, Graph Core, WMA, scientific consumers, CPU/GPU execution and the whole-Amai Resource Governor as one architecture.

Graph Core is the shared graph representation and computation foundation; Memory Core remains canonical truth authority. Five graph domains remain separately authoritative and connect through typed, revisioned references. The runtime design uses stable VertexKey/EdgeKey identities, hot/cold SoA, immutable segmented CSR, ordered delta/tombstones, local dirty-block compaction, generation pins/reclamation and generation/ACL-aware adjacency caches.

AGOP selects only semantically valid plans, then checks resource feasibility, then minimizes conservative end-to-end cost. CPU is the complete execution path on every installation. GPU is detected at runtime and accelerates only supported, resident, budget-feasible workloads. CPU/GPU paths preserve the same identity, ACL, provenance, temporal, witness and completion contracts.

The whole-Amai Resource Governor owns one adaptive parent envelope shared by PostgreSQL, Qdrant, NATS, object storage, application workers, Graph Core/WMA, embeddings and maintenance. Rising external host pressure reduces Amai's own concurrency, frontier/batch budgets and background work; under critical pressure even interactive work can shrink and return a truthful partial/deferred result. The current measured runtime state remains recorded in the workbench resource baseline and is reported separately from the target behavior.

### Historical cross-domain audit snapshot — 2026-11-12 22:38 MSK

Graph Core is the primary architecture workline, spanning memory truth, evidence/provenance, task commitments, structural code and associative activation. It is not a single merged graph or a replacement for the existing source-of-truth and control planes. The current cross-domain decision register is maintained in the Amai workbench:
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_DECISION_REGISTER_20261112.md` — SHA-256 `1184865d0e86bcf3ef0767c895d3c4e0f87a94fc983c23c8af2a3260832570a4`, 22,418 bytes, mode 0600. This exact-hash parent register is frozen/read-only.
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R2.md` — SHA-256 `d02234ae791fa27b380ea97ed35e325c52f146c982da073b1f29db1518200c4a`, 308 lines / 34,249 bytes, mode 0600. R2 V2 is an immutable architect-reviewed DESIGN-ONLY candidate; all three exact-hash H1/H2/H3 post-audits are accepted and the final adjudication is recorded in the workbench. No implementation authority follows. It integrates the accepted H1 R1 security result `b3e973af`, H2 parent + R1 consistency reviews `b7fdf6e2` / `76863bef`, H3 R1 review `67b1d526`, seven-group oracle `ac16c8b1` and five-delta interlock oracle `f7e08ad5`. A first R2 fingerprint was superseded before accepted review; only the SHA above is current. R2 V2 exact-hash audits are all accepted: H1 final V3 `cf497800` (P0/P1=0/P2=3/P3-01 OWNER_UNKNOWN), H2 `0a6e2eba` (P0/P1=0/P2=6/P3=1), H3 final `c0d333a3` (P0/P1=0/P2=3/P3=1). H2's independent actor/claim-holder pre-review `ef1db418` is a valid additional proposed P2; H3 formal erratum `e757b488` resolves C_stage/T/PublishedBaseCut/F and ActorClaimKey semantics. R3 immutable successor candidate is created at SHA `bc5bb1af...48dac7a` (129 lines/16,190 bytes/mode0600); A2 prefix_blocking selected, H1 P1 and H2 conditional P2 closed at design level. R3 exact-hash audits are complete: H1 `bff58e6e` P0/P1=0/P2=1/P3-01 OWNER_UNKNOWN; H2 `087905be` P0/P1=0/P2=1/P3=0; H3 `974c55bf` plus supplement `98c9ea65` P0/P1=0/P2=1/P3=1. H2/H3 share one Mode A effect-caller/delegation P2; H1 adds a distinct H3 five-delta evidence-traceability P2. R3 frozen. R4 is now an immutable successor candidate; H3 exact-hash audit is accepted (P0/P1/P2=0/P3=1 OWNER_UNKNOWN), while H1 security and H2 consistency/SRE exact-hash audits remain pending. No combined R4 disposition.
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R3.md` — SHA-256 `bc5bb1afedeb75cf6af0843db68ea2b700398b9a660ed6a9a6f064a9485dac7a`, 129 lines / 16,190 bytes, mode 0600. R3 is a distinct immutable successor candidate, DESIGN ONLY. H1 matrix V2 `c59e9bcf` identified P1 cursor ambiguity + six P2; architect resolves P1 by selecting A2 `prefix_blocking` after inspecting DOD R3 §5.2.1 (C is not a separate staging cursor; no new cursor). H2 final matrix `28e79ff9` conditional P2 is closed by the same A2 choice. R3 includes the complete seven-group correction set: tombstone incarnation domain, terminal-no-output branch, independent ACK/APP_ACK/derivative schedules, ACCESS output-exclusion wording, owner-sealed physical purge, pin/retention non-authority and H2-originated actor/delegation/claim-holder binding. H3 five-delta supplement `f7e08ad5` is accepted/integrated. H2 exact-hash R3 post-audit `087905be` is accepted (PRE=POST, P0/P1=0/P2=1/P3=0); H3 base `974c55bf` plus supplemental `98c9ea65` confirms the same effect-caller/delegation P2 and updates H3 to P0/P1=0/P2=1/P3=1. H1 exact-hash R3 post-audit `bff58e6e` is accepted (PRE=POST, P0/P1=0/P2=1/P3-01 OWNER_UNKNOWN); its P2 requires traceable H3 five-delta evidence. Original `f7e08ad5` full UUID/ACK are unrecoverable; fresh replacement re-attestation `8e92f8f1-58a1-43b0-8e18-4c85f4da90bf` is architect-ACKed separately by `c53ed6df-5e32-4f04-927c-5b42e30b9fea`, with exact five-delta scope and ACCEPTED/INTEGRATED disposition. R4 will cite replacement and preserve original-ID limitation. H1 cross-review `8a75ba0f` confirms the effect-caller P2 as H2-originated and distinct; H1 traceability-closure question `68b35dfc` remains queued. R2 and all parents remain unchanged. No implementation/proof authority.
- `/home/art/amai-workbench/notes/GRAPH_CORE_ARCHITECTURE_INTEGRATION_CORRECTION_ADDENDUM_20261112_R4.md` — SHA-256 `b28cae8e48290fe1f77c7e7e7dfd277176912414e2bdb6fc60d3d790c49e8c88`, 111 lines / 11,712 bytes, mode 0600. R4 is a distinct immutable DESIGN-ONLY successor to R3; it supersedes only R3 §§8–9. Adds authenticated `effect_caller_id`/relay principal, exact execution-delegation revision or NOT_DELEGATED, immutable claim/holder binding, and same-linearization caller==initiating actor or valid scoped-delegate predicate. It also replaces the untraceable short H3 five-delta prefix with fresh re-attestation result `8e92f8f1-58a1-43b0-8e18-4c85f4da90bf` and separate architect ACK status `c53ed6df-5e32-4f04-927c-5b42e30b9fea`, explicitly stating original `f7e08ad5` full UUID/original ACK are unrecoverable. R3/R2 and parents unchanged. H3 exact-hash R4 result `a8b1dc9f-fdde-4a86-bfef-b22929532f5e` is accepted (PRE=POST, P0/P1/P2=0/P3=1 OWNER_UNKNOWN). H1 exact-hash R4 result `0c1f18b2` is accepted (PRE=POST, P0/P1/P2=0/P3-01 OWNER_UNKNOWN carried); H1 confirms both R3 documentary corrections, with no runtime proof. H2 exact-hash R4 result `7a815900` is accepted (P0/P1/P2=0/P3=1 source-verification limitation). H3 direct source note `8eeb9bbd` with canonical replacement result `8e92f8f1` and separate architect ACK `c53ed6df` has been delivered to H2; H2 supplemental reassessment is pending. No combined R4 disposition until H2 reassesses P3. R4 remains DESIGN ONLY; no implementation/proof authority.
- Formal Graph Core R7 remains frozen at SHA-256 `1a035afdad07f2e2aab58e2c496e8c96b1f7461bf7ecce9392b19d00b259ade2`. R6 remains unchanged; no R8 artifact exists.

The integrated model keeps five separately authoritative domains: (1) canonical memory-item truth, (2) adjunct memory-card retrieval neighborhood, (3) task commitments/dependencies, (4) source/evidence/provenance, and (5) structural code graph. A typed query planner may connect them through explicit references, but it cannot merge their truth, ACL, lifecycle, temporal semantics or authority. PostgreSQL remains canonical truth; Qdrant and SQLite remain derived retrieval accelerators/caches; S3 stores artifacts; NATS transports durable feeds/events; ExecCtl remains the sole task/lease/control authority.

The target runtime direction is low-level, workload-selected Data-Oriented Design: typed stable IDs separated from generation-local ordinals; hot/cold SoA; immutable segmented CSR base plus ordered delta/tombstones; versioned dirty blocks and local compaction; atomic target publication; explicit generation ownership/reclamation; and adjacency capacity-skin separated from actual membership and invalidation. Direct owner instruction (2026-12-04): Rust is the default implementation language for Amai product code and must be idiomatic Rust. The implementation portfolio may also use C, C++ and Zig for subsystem slices where OS/ABI integration, specialized compute, allocation control or measured performance justifies them; SIMD/intrinsics/assembly are last-mile optimizations after profiling, and GPU languages remain an optional later stage. Every non-Rust module requires an explicit H0 decision with a narrow boundary, comparative evidence, ownership/ABI/error/concurrency contract, reproducible toolchain, tests and rollback. Use the programming paradigm suited to the workload: DOD/SoA/segmented-CSR for high-volume graph hot paths; OOP encapsulation/composition and polymorphic interfaces at lifecycle/module boundaries; functional style for pure deterministic transforms; actor/event-driven services only with bounded queues and explicit recovery; structured concurrency for parallel work. Avoid object-per-edge allocation/deep inheritance/dynamic dispatch in hot loops unless measured evidence supports them. Semantic Graph Core contracts remain language-neutral. No third-party graph library/runtime is a product dependency/backend; GraphBLAS contributes principles only, with isolated comparator stages governed separately by AR-0094-GRAPH. SQL-only bounded reads and retained projections remain distinct paths.

Memory activation and scientific methods remain downstream of typed admission. An incoming word/sentence may activate nearby long-term nodes only with current scope/authorization, provenance, temporal validity and relation/evidence sufficiency; implicit recall, similarity or co-occurrence does not create truth or durable touch. Markov/hazard, regression/explain, Poisson, KAN and SAT-family methods remain separate advisory/selection planes and cannot bypass admission.

Current review evidence is documentary/design-only. R2 V2 exact-hash H1/H2/H3 audits are accepted; canonical results cf497800 / 0a6e2eba / c0d333a3, all on PRE=POST SHA d02234ae...18200c4a. R3 is immutable at SHA bc5bb1af...48dac7a and has complete H1/H2/H3 exact-hash post-audits: H1 bff58e6e (P0/P1=0/P2=1 traceability/P3-01 OWNER_UNKNOWN), H2 087905be (P0/P1=0/P2=1 effect-caller/P3=0), H3 974c55bf (P0/P1/P2=0/P3=1), with H3 supplement 98c9ea65 confirming the H2 P2. H1 cross-review 8a75ba0f and cfd149f2 confirms H2 effect-caller as one H2-originated P2, distinct from H2 actor/claim-holder P2 ef1db418 and H1 traceability P2. H3 replacement re-attestation 8e92f8f1 plus separate architect ACK c53ed6df closes the traceability gap for successor documentation only; original f7e08ad5 full UUID and original ACK UUID remain unrecoverable. R4 is now an immutable design-only successor candidate at SHA b28cae8e...c49e8c88 (111 lines/11,712 bytes/mode0600), correcting only R3 §§8–9. H3 exact-hash R4 result a8b1dc9f is accepted: PRE=POST, P0/P1/P2=0/P3=1 OWNER_UNKNOWN. R4 final exact-hash adjudication: H1 result 0c1f18b2 ACCEPT, P0/P1/P2=0, P3-01 lower completion class × BEYOND_USE OWNER_UNKNOWN carried. H3 result a8b1dc9f ACCEPT, P0/P1/P2=0, same P3-01 carried. H2 result 7a815900 ACCEPT, initially P3=1 source-verification limit; supplemental result ad590ed6 confirms H3 direct source note 8eeb9bbd delivered and closes that P3, updated H2 P0/P1/P2/P3=0. All three role audits reconciled; no new P0/P1/P2. R4 accepted as immutable DESIGN-ONLY successor; H2 actor/claim-holder P2 ef1db418 remains separate from R4 effect-caller correction; its closure status against R3 §8 is under dedicated H1/H2/H3 cross-role adjudication. Original H3 f7e08ad5 full UUID/original ACK remain unrecoverable. Final R4 adjudication is in workbench note GRAPH_CORE_R4_POSTAUDIT_FINAL_ADJUDICATION_20261112.md, SHA-256 cd2c54b7a2e927e3cd3c96fe0fc963b1aeca70394b3a4994a6876f42e3490e42 (70 lines/7,025 bytes/mode0600). H1 independent security result `81fc799e` now classifies original H2 actor/claim-holder P2 `ef1db418` as PARTIALLY CLOSED by R3 §8: `claim_holder_id and/or capability digest` leaves same-key holder substitution ambiguous (H1/C1 original → H2/C1 retry). This is a design-contract gap, not an observed runtime exploit. H1 report: `notes/H1_GRAPH_CORE_ACTOR_CLAIM_HOLDER_P2_CLOSURE_SECURITY_REVIEW_20261112.md`, SHA `b614a77b2de416f9cb9c5aa0cc68bc4f7d8bdea374285d0813dfa8eefe7d8e76`. A separate R5 pre-review proposal (NOT FROZEN) is in workbench: `notes/GRAPH_CORE_HOLDER_BINDING_R5_PRE_REVIEW_20261112.md`, SHA `7633b9d46ecc4874d7620a2af0fd51f203bbe35df7e2ea32e48c3f935d170b3a`, 155 lines/13,969 bytes/mode0600. H2 consistency/SRE and H3 formal pre-reviews are queued on the same permanent tasks (`14ff4631`, `3a60810a`); exact PRE=POST and bounded windows 1–80/81–155. Proposed correction requires mandatory atomic dual binding of holder ID + capability identity/digest, authenticated subject equality in the same tenant/domain/issuer namespace, and independent same-key mismatch rejection. R3/R4 remain frozen; R4 effect_caller P2 `087905be` stays distinct. No immutable R5 until H2/H3 findings and architect adjudication; R4 itself remains accepted. No runtime/implementation authority. R2/R3/R4 remain DESIGN ONLY; implementation and all proof gates remain closed.

Gates are unchanged: Phase 0 NOT PASSED; ODD-01..08 OPEN/NOT_AUTHORIZED/NOT_RUN; G1 BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; Stage4A NOT MATERIALIZED; P1-A/P1-B OPEN; PROP-01..60 DESIGN ONLY/NOT_RUN. No implementation, proof, benchmark, runtime, deployment or authority promotion is implied.

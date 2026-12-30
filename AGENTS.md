modified_at: 2026-10-21 MSK
Ручная сверка guide/docs: 2026-10-21 MSK

# AGENTS.md для Art-memory-agent-index (Amai)

## 1. Что это

`Art-memory-agent-index (Amai)` в текущем filesystem path `/home/art/agent-memory-index` — отдельный standalone проект.

Это не код одного конкретного продукта.
Это внешний инструмент для ИИ-агентов, который:
- хранит рабочий контекст между сессиями;
- знает, где начинается и заканчивается каждый проект;
- умеет искать по коду и документам;
- умеет собирать готовый пакет контекста для следующего шага агента;
- не даёт по умолчанию смешивать разные проекты.

Коротко: Amai — это внешний memory / retrieval / continuity слой для агентов, реализованный как Rust-first CLI/MCP-сервер, который работает рядом с IDE/клиентом и предоставляет агенту project-scoped память, поиск и восстановление рабочей линии.

## 1a. Приоритет №1: ПАМЯТЬ (решение владельца, 2026-10-21)

Главное в Amai — **память**: идеальная память, подобная человеческой, но без её недостатков.
Всё остальное (бенчмарки, токен-леджер, дашборды, научные оверлеи, UX) вторично и не должно:
- замедлять или усложнять ядро памяти;
- блокировать работу над памятью (измерительный слой не может «краснить» статус ядра);
- накапливаться без ретеншна и компактации.

Ядро памяти = запись → хранение с provenance → поиск (evidence ladder, abstention) → **использование усиливает** →
**время ослабляет** → консолидация (слияние дублей, сводные карточки) → управляемое забывание.
Цикл обязан быть замкнутым: недопустимо, чтобы память только копилась (`src/consolidator.rs`, `src/forgetting.rs`).

Тесты, бенчмарки и proof-прогоны **никогда не пишут в боевую БД** `agent_memory_index`:
- DB/service-backed and integration `cargo test` — только через `scripts/test_isolated.sh` (БД `amai_test`). Исключение: только фиксированный набор чистых локальных indexer unit tests через `scripts/test_local_indexer_unit.sh`; скрипт очищает окружение, работает из `/tmp`, использует `cargo --offline`, не имеет DB/service credentials и ограничен отдельной systemd-группой. Этот маршрут запрещён для integration/proof тестов.
- бенчмарк-данные живут в отдельной БД `amai_bench`;
- фикстуры не должны оставлять проекты вне `amai_test`/`amai_bench`.

## 2. Обязательный старт

**OWNER ENGINEERING AUTHORITY OVERRIDE (2026-12-14): Amai is the product being developed, not an authority over its developers.** Internal Amai Continuity/startup/Gate/TaskCtl state may constrain only the exact protected operation, resource or lifecycle transition that the corresponding control is designed to guard. It must never cascade into a project-wide prohibition on independent Amai engineering. Read-only source/document research, architecture work, isolated candidate implementation, static checks and safely contained local tests may continue while an internal Amai mechanism is unavailable or defective. Treat self-blocking behavior as an Amai defect to diagnose and correct. This override does **not** create OS/database permissions, authorize access to another person's files or leases, permit mutation of protected evidence, bypass an external system's authority, or prove production safety. Keep protected operations fail-closed; continue independent engineering in a separate sandbox/worktree. H0 owns this separation and must not ask the owner to repeat it.

**Scope of internal gates:** `unrelated_work_allowed=false`, stale Continuity state, HOLD, ZERO_LOCK, NO RESUME and similar product-generated values are not developer permissions and are not project-wide stops. Apply them only to the exact operation they name. A blocked task remains blocked for that task's prohibited execution, but its existence does not prevent H0 from investigating or implementing the mechanism that will eventually resolve the defect in a distinct authorized engineering scope.

Этот раздел и есть канонический рабочий алгоритм любого агента.

**Изоляция проектных правил:** для работы над Amai каноничны только правила Amai (`AGENTS.md`, `README.md`, `docs/*`, `.amai/onboarding/*`, применимые Amai skills и owner decisions). Agent-Workspace-Platform (бывший Chat2Agent) является отдельным транспортным продуктом: его `AGENTS.md`, skills, startup/gates и внутренние статусы не становятся требованиями Amai и не должны читаться как обязательный preflight Amai. Не редактируй AWP source/runtime/deployment в рамках Amai. Используй только разрешённый Amai project mailbox для координации. Не смешивай правила двух репозиториев и не создавай кросс-проектный блокер.

**Обязательная командная регистрация до содержательной работы:** сначала прочитай `~/amai-workbench/COORDINATION.md` и последние сообщения `~/amai-workbench/notes/BOARD.md`; выполни `~/amai-workbench/tools/taskctl.sh join <agent-id> <client> <lane> "<цель сессии>"`, запомни выданный `SESSION_ID`, затем `~/amai-workbench/tools/resync.sh <SESSION_ID>`. После этого проверь `taskctl.sh summary`, `taskctl.sh list all` и `tools/locks.sh`: продолжай существующую задачу, если она уже есть, не создавай дубль.

Для каждой задачи используй реестр `taskctl.sh`: сначала сверяй ожидающие задачи и зависимости; `claim-next` используй для подхвата существующей работы; `heartbeat` — не реже раза в 6 часов и после существенного продвижения; `block`/`handoff` — при препятствии или передаче. `finish` фиксирует реальный результат и фактические проверки. Главный архитектор лично курирует исполнителей, проверяет их отчёты/артефакты и выносит итоговое техническое решение `accept / return / block`; не ждать другого агента для обычной технической проверки. Отдельный Council/approver/owner approval требуется только если конкретный обязательный проектный или пользовательский security/release gate прямо его предписывает — в таком случае укажи точное правило, не называй это общим ожиданием проверяющего и продолжай безопасную работу. Не выдумывать участников или результаты проверок. Перед выходом освободи собственные аренды через `AMAI_SESSION_ID=<id> .../release.sh <agent-id> --all`, затем вызови `taskctl.sh close <SESSION_ID> <handoff/итог>`. Сессия без heartbeat 24 часа становится `stale`; незавершённая задача возвращается в очередь с тем же ID. При возвращении старый исполнитель сначала регистрирует новую сессию и проверяет владельца задачи. Перед изменением файлов получай аренду через `claim.sh`; перед окончанием сессии освобождай собственные аренды. Не удаляй историю сессий/задач и не обходи общую очередь.

При любой работе с несколькими ChatGPT-аккаунтами, приглашениями, ролями, project mailbox, миграцией личной истории, восстановлением участников или отзывом доступа обязательно прочитай `.agents/skills/amai-multi-account-team/SKILL.md`. Он задаёт рабочую последовательность поверх этого startup law и не отменяет более строгие security/Continuity ограничения.

Любой агент обязан:
- идти по этому порядку сверху вниз;
- не заменять его собственными догадками;
- сначала поднимать статус и документы проекта;
- только потом трогать код, schema, compose и runtime.

Любой агент обязан:
1. сначала прочитать этот `AGENTS.md`;
2. затем прочитать compact preflight contract `.amai/onboarding/project-agent-preflight-agent-contract.json`, если он уже materialized;
3. затем прочитать machine-readable preflight contract `.amai/onboarding/project-agent-preflight-contract.json`, если он уже materialized;
4. затем обновить machine-readable preflight snapshot:
   - `./scripts/agent_preflight.sh --json`
5. затем прочитать `README.md`;
6. затем прочитать `docs/AGENT_START_HERE.md`;
7. затем прочитать `docs/IMPLEMENTATION_STATUS.md`;
8. затем прочитать `docs/ARCHITECTURE.md`;
9. затем прочитать `docs/OPERATIONS.md`;
10. затем прочитать `docs/AMAI_GLOBAL_MEMORY_ROADMAP.md` и `docs/standards/MAINTAINABILITY_SUPPORTABILITY_EVOLVABILITY_ANTI_HARDCODING_STANDARD.md`
11. если работа stage-based, архитектурная, schema/policy/truth-sensitive или рефакторит critical zone:
    - прочитать `docs/MAINTAINABILITY_ENFORCEMENT.md`;
    - запустить `./scripts/maintainability_gate.sh --json`;
    - если обновляется `docs/IMPLEMENTATION_STATUS.md`, прогнать `./scripts/implementation_status_sync_guard.sh --json`;
    - перед закрытием checkbox значимого этапа прогнать `./scripts/maintainability_stage_close_guard.sh --json`;
11a. для любой содержательной правки, даже если она маленькая и локальная:
    - не игнорировать `docs/MAINTAINABILITY_ENFORCEMENT.md`;
    - как минимум держать его как binding law;
    - помнить, что отсутствие отдельного `maintainability_gate.sh` запуска для микроправки не даёт права нарушать standard.
12. если работа идёт по implementation-stage, затем прочитать `docs/IMPLEMENTATION_GATES.md`;
12a. (только для закрытия checkbox этапа roadmap, а не для каждой правки) перед попыткой закрыть checkbox:
    - прогнать весь подходящий внутренний test/proof bundle этого этапа и его соседних shared contours;
    - не ограничиваться одним blocking-proof; negative-path и regression guards обязательны там, где они применимы;
    - если изменение задело соседний shared contour (`speed / accuracy / isolation / truth / dashboard / continuity`), прогнать companion non-regression harness для него;
    - для retrieval/vector lane использовать внутренние accuracy, scope/isolation, memory-task-matrix и performance proofs;
    - external datasets, external benchmark suites, official scorers и внешние judge-провайдеры отложены до product readiness и явного post-readiness решения владельца; они не являются pre-release/stage-close gate;
    - reduced-sample внутренний benchmark считается smoke и сам по себе не закрывает этап, если внутренний proof contract требует полный режим;
    - если benchmark contour публикует результат на dashboard, после прогона обязательно перепроверять сам dashboard snapshot/карточку;
    - если contour не surfaced в dashboard и `IMPLEMENTATION_GATES.md` требует raw-result lane, использовать raw result и не делать вид, что dashboard-check был выполнен;
    - если хотя бы один подходящий harness не прогнан, этап закрывать запрещено;
13. если работа затрагивает память задач, compare surface или новые memory-модули:
    - прочитать `docs/AMAI_TASK_TREE_PLAN.md`;
    - прочитать `docs/AMAI_COMPARE_EXPERIMENT_PLAN.md`;
14. только после этого трогать compose/config/schema/code.

Коротко:
- `AGENTS.md`
  - обязательный runtime/startup law;
- `README.md`
  - продуктовая картина и базовый старт;
- `.amai/onboarding/project-agent-preflight-contract.json`
  - machine-readable contract: какие документы обязательны, где trunk/checklist и какие законы preflight действуют;
- `.amai/onboarding/project-agent-preflight-state.json`
  - machine-readable текущий snapshot: что уже закрыто, какой этап следующий и какие harness уже готовы;
- `docs/MAINTAINABILITY_ENFORCEMENT.md`
  - project-local binding внешнего maintainability/supportability/evolvability/anti-hardcoding стандарта; этот law нельзя игнорировать даже для маленьких содержательных правок;
- `./scripts/maintainability_gate.sh --json`
  - machine-readable change-safety gate для значимых изменений;
- `./scripts/maintainability_stage_close_guard.sh --json`
  - machine-readable closure guard: без passing результата нельзя ставить checkbox значимого этапа;
- `./scripts/implementation_status_sync_guard.sh --json`
  - machine-readable sync guard: без passing результата значимое обновление `docs/IMPLEMENTATION_STATUS.md` считается недействительным;
- `.amai/onboarding/project-maintainability-gate-state.json`
  - machine-readable gate trace, который status sync guard и closure guard сверяют с текущим `HEAD`, `docs/IMPLEMENTATION_STATUS.md` hash и worktree fingerprint;
- `docs/IMPLEMENTATION_STATUS.md`
  - active graph-first evidence work must preserve canonical source revisions, exact scope, stale-state visibility, and the ExecCtl authority boundary;
  - never promote graph projection or claim evidence currentness without the matching isolated proof bundle and a green explicit gate.
  - что уже сделано, что нет, что делать сейчас, и ствол рабочего чеклиста;
- `docs/AMAI_GLOBAL_MEMORY_ROADMAP.md`
  - по какому этапу идти дальше;
- `docs/IMPLEMENTATION_GATES.md`
  - какими внутренними test/proof/debug/reconcile механизмами проверять текущий этап; external benchmark harnesses are deferred until product readiness;
- частные планы
  - только если задача касается их модуля.

Если стек уже запущен, сначала проверить:
- `scripts/status.sh`

Если стек ещё не materialized:
- самый простой путь:
  - `scripts/onboard_local.sh --client vscode`
- если `Amai` уже стоит на удалённом Linux/VPS-host:
  - `scripts/onboard_remote_client.sh --client vscode --ssh-destination user@host --remote-repo-root /srv/amai`
- инженерный ручной путь:
  - `scripts/bootstrap_stack.sh`
- симметричное отключение клиента:
  - `scripts/disconnect_local.sh --client vscode`

## 3. Project overview / Обзор проекта

Amai — это самостоятельный backend/tooling contour памяти и continuity для ИИ-агентов. Он живёт как отдельный repo (`/home/art/agent-memory-index`) и подключается к клиентам как MCP stdio server. Для project-scoped работы проект привязывается к canonical `repo_root`.

### Главные возможности

- **Project identity и scope control**: канонический `repo_root`, namespaces, project relations, transfer policies, visibility scopes, isolation между проектами.
- **Continuity / working state**: chat-start restore pack, working state restore, continuity handoff, temporal thread index, multi-agent active leases, ExecCtl durable task ledger.
- **Retrieval**: exact/symbol/lexical/semantic поиск по коду и документам, project-scoped context pack, decision trace, workspace graph, provenance-aware выдача.
- **Observability / benchmarks**: собственный dashboard, Prometheus/Grafana exporter, benchmark matrix, measured memory/MCP task matrix, cold/hot benchmark contours.
- **MCP stdio server**: интеграция с VS Code, Cursor, Codex, Claude Code, Hermes, OpenClaw и generic MCP-клиентами.
- **Token budget / ledger**: подсчёт экономии токенов, client budget reply gate, отдельный live/proof/verify lanes.

### Проверенный контур

- ОС: Ubuntu / Debian
- Клиент: VS Code / Codium и Hermes через MCP stdio и managed startup instructions
- Лицензия: README и `LICENSE` указывают `PolyForm Noncommercial 1.0.0`; `Cargo.toml` ссылается на `LICENSE` через `license-file = "LICENSE"`.

### Ключевые сущности

- `project` — привязанный canonical repo root + метаданные.
- `namespace` — именованная рабочая область внутри проекта (`default`, `continuity`, `review`, etc.).
- `memory_item / memory_card` — типизированные записи памяти с provenance, scope, sensitivity, trust state.
- `task_node / task_event` — durable task graph / ExecCtl contour.
- `context_pack` — готовый provenance-rich пакет контекста.
- `retrieval_trace` — машиночитаемое объяснение, какие слои retrieval дали вклад.
- `observability_snapshot` — canonical snapshot состояния стека.

## 4. Technology stack and runtime architecture / Техстек и runtime-архитектура

### 4.1. Язык и сборка

- **Primary language**: Rust, edition 2024.
- **Package name**: `art-memory-agent-index`, версия `0.1.1`.
- **Default binary**: `amai` (`src/main.rs`).
- **Дополнительные binaries**: `src/bin/amai-bootstrap.rs`, `src/bin/amai-tray.rs`, `src/bin/memory.rs`.
- **Build system**: Cargo. Все зависимости вендоризованы в `vendor/`; `.cargo/config.toml` заменяет `crates.io` на `vendored-sources`.
- **External runtime**: не поставляется как Docker-образ; бинарник собирается локально и подключается к docker-compose стеку инфраструктуры.

### 4.2. Зависимости

Ключевые Rust-crate зависимости:
- **HTTP/API**: `axum`, `reqwest`
- **Async runtime**: `tokio`
- **CLI**: `clap` (derive)
- **Databases**: `tokio-postgres`, `qdrant-client`, `rusqlite` (bundled)
- **Object storage**: `aws-sdk-s3`
- **Messaging**: `async-nats`
- **Embeddings**: `fastembed` (ort-download)
- **Parsing**: `tree-sitter` + грамматики `tree-sitter-rust`, `tree-sitter-javascript`, `tree-sitter-typescript`, `tree-sitter-toml-ng`, `tree-sitter-json`
- **Serialization/formats**: `serde`, `serde_json`, `toml`, `parquet`, `arrow-array/schema`
- **Token counting**: `tiktoken-rs`
- **Tracing**: `tracing`, `tracing-subscriber`
- **Dev/testing**: `proptest`, `tower`

### 4.3. Канонический порядок слоёв

1. `PostgreSQL` — главный источник истины: проекты, namespaces, relations, policies, memory metadata, exact lookup, durable ExecCtl state, observability snapshots.
2. `Qdrant` — семантический ускоритель: векторы code chunks и memory cards.
3. `S3-compatible object storage` (MinIO) — артефакты, transcripts, snapshots, context packs.
4. `NATS Core + JetStream` — события, indexing tasks, retries, fan-out.
5. `tree-sitter` — структура кода, символы, AST-aware chunking.
6. `SQLite` — локальный быстрый edge cache агента.
7. `LanceDB` — только optional local semantic edge cache.

### 4.4. Структура хранилищ

- **PostgreSQL** (порт по умолчанию `55432`): основная схема `ami` с таблицами для projects, namespaces, code_documents, code_symbols, code_chunks, memory_items/cards/edges/conflicts, task_nodes/events, observability_snapshots, execctl_task_ledger_entries, execctl_task_leases и др.
- **Qdrant** (HTTP `56334`): коллекции `code_chunks_v1`, `memory_cards_v1` с alias `*_active`.
- **MinIO** (API `59000`): buckets `ami-artifacts`, `ami-transcripts`, `ami-context-packs`.
- **NATS** (client `54222`, monitoring HTTP `58222`).
- **SQLite edge cache**: `state/sqlite/edge_cache.sqlite3`.

### 4.5. Основные модули `src/`

| Модуль | Назначение |
|---|---|
| `src/main.rs` | Главный `amai` CLI entry point. |
| `src/cli.rs` | Все clap-команды и аргументы (4030 строк). |
| `src/config.rs` | Загрузка `.env`, валидация, canonical repo root. |
| `src/bootstrap.rs`, `src/bootstrap_compact.rs` | Bootstrap стека и схемы. |
| `src/onboarding.rs` | Установка/удаление клиентов, MCP config, memory bridge. |
| `src/postgres/` | SQL persistence layer: projects, memory, search, observability, bootstrap. |
| `src/retrieval/` | Context pack, exact/symbol/lexical/semantic routing, caching. |
| `src/continuity/` | Continuity startup, restore, answer, handoff, runtime state. |
| `src/working_state/` | Working state restore pack, task tree, host control. |
| `src/token_budget/` | Token ledger, budget profiles, client budget gate, dashboard reports. |
| `src/observe/` | HTTP/axum API, dashboard, snapshots, SLA, live infra probes. |
| `src/dashboard/` | Рендеринг dashboard cards. |
| `src/indexer.rs` | Индексация файлов через tree-sitter + embeddings. |
| `src/mcp.rs`, `src/mcp_errors.rs` | MCP сервер, protocol, tools, prompts. |
| `src/verify.rs` | Команды `verify *` (benchmark, accuracy, load, hostile, workflow trace и др.). |
| `src/workspace_graph.rs` | Структурный граф файлов/символов/ссылок. |
| `src/external_benchmark.rs` | LongMemEval / MemoryAgentBench / AMA-Bench / official judge contour. |
| `src/forgetting.rs`, `src/artifact_cleanup.rs`, `src/auto_memory_synthesizer.rs` | Жизненный цикл памяти, cleanup, synthesis. |
| `src/memory_vectors.rs`, `config/memory_retrieval.toml` | Qdrant-проекция карточек памяти, direct indexing свежей карточки и versioned threshold и fusion fraction семантического recall; PostgreSQL остаётся truth-source. |

### 4.6. Binaries

- `cargo run -- amai` — основной CLI/MCP сервер.
- `cargo run --bin amai-bootstrap` — compact bootstrap launcher.
- `cargo run --bin amai-tray` — Linux tray icon.
- `cargo run --bin memory` — legacy compatibility bridge.

## 5. Build commands / Команды сборки

### 5.1. Базовая сборка

```bash
# Проверка форматирования
cargo fmt --all --check

# Сборка debug
cargo build

# Сборка release (используется runtime)
cargo build --release

# Сборка с locked зависимостями (CI)
cargo build --locked
```

### 5.2. Канонические runnable команды

После поднятия стека (`scripts/bootstrap_stack.sh`):

```bash
# Проверить совместимость версий сервисов
cargo run -- compat check

# Статус стека
cargo run -- status

# Зарегистрировать проект
cargo run -- project register \
  --code project_alpha \
  --display-name "Project Alpha" \
  --repo-root /path/to/project-alpha

# Создать namespace
cargo run -- namespace ensure \
  --project project_alpha \
  --code review \
  --display-name Review \
  --retrieval-mode local_strict

# Добавить связь между проектами
cargo run -- relation add \
  --source project_alpha \
  --target project_beta \
  --relation-type shared_runtime \
  --shared-contour common_contour \
  --access-mode local_plus_related

# Проиндексировать проект
cargo run -- index project \
  --code project_alpha \
  --path /path/to/project-alpha \
  --namespace default

# Собрать context pack
cargo run -- context pack \
  --project project_alpha \
  --namespace review \
  --query "how configuration is loaded" \
  --retrieval-mode local_strict

# Observability
cargo run -- observe snapshot
cargo run -- observe sla-check

# MCP server
cargo run -- mcp serve
```

### 5.3. Удобные launcher-скрипты

- `scripts/amai_exec.sh` — умный запуск: предпочитает `target/release/amai`, если fresh, иначе собирает.
- `scripts/bootstrap_stack.sh` — поднимает docker-compose стек и bootstrap-ит схему.
- `scripts/status.sh` — обёртка над `amai status`.
- `scripts/run_mcp_stdio.sh` — stdio MCP launcher для клиентов.
- `scripts/install_amai.sh` / `scripts/onboard_local.sh` — полная установка / онбординг.

### 5.4. Критические env-переменные

Файл `.env.example` содержит полный набор. Ключевые:

- `AMI_STACK_PROFILE=default` или `lite_vps`
- `AMI_SECURITY_PROFILE=default` (local) или `hardened`
- `AMI_POSTGRES_DSN` / `AMI_APP_POSTGRES_DSN`
- `AMI_QDRANT_URL`, `AMI_QDRANT_HTTP_URL`
- `AMI_S3_ENDPOINT`, `AMI_S3_ACCESS_KEY`, `AMI_S3_SECRET_KEY`
- `AMI_NATS_URL`, `AMI_NATS_AUTH_MODE`
- `AMI_DEFAULT_RETRIEVAL_MODE=local_strict`
- `AMI_CODE_EMBED_MODEL=jina_base_code`, `AMI_MEMORY_EMBED_MODEL=multilingual_e5_small`
- `AMI_CHUNK_MAX_BYTES=3200`
- `AMI_EDGE_CACHE_PATH=state/sqlite/edge_cache.sqlite3`

## 6. Testing instructions / Тестирование

### 6.1. Unit и интеграционные тесты

Все тесты inline внутри модулей `src/**/*.rs` (отдельной директории `tests/` нет).

```bash
# Быстрый прогон всех тестов
cargo test --quiet

# Прогон с форматированием и compat check / status
./scripts/proof_local.sh
```

### 6.2. Product / proof harness

Проект использует обширный набор `scripts/proof_*.sh` как е2е и regression harness. Главные:

| Скрипт | Что проверяет |
|---|---|
| `./scripts/proof_local.sh` | `cargo fmt`, `cargo test`, `compat check`, `status` |
| `./scripts/proof_hardening.sh` | Bootstrap, индексация, retrieval strict/related, restart recovery |
| `./scripts/proof_accuracy.sh` | Cross-project isolation, symbol/semantic precision |
| `./scripts/proof_performance.sh` | Latency benchmark: mean ≤11 ms, p95 ≤12 ms, p99 ≤13 ms, max ≤15 ms |
| `./scripts/proof_load.sh` | Hot load: ≥1.2M QPS, p95 ≤1 ms, error rate 0 |
| `./scripts/proof_cold_benchmark_self_contained.sh` | Isolated repo-local cold retrieval proof for pre-readiness checks |
| `./scripts/proof_cold_benchmark.sh` | Legacy environment-specific cold proof; requires configured sibling repository |
| `./scripts/proof_hostile.sh` | Service loss / drift / fail-closed для postgres, qdrant, minio, nats |
| `./scripts/proof_observability.sh` | Dashboard, Prometheus/Grafana, SLA-check, regression/capacity cards |
| `./scripts/proof_mcp.sh` | MCP handshake, tools, prompts, token savings |
| `./scripts/proof_onboarding.sh` | Полная install/onboarding верификация |
| `./scripts/proof_security_hardening_contract.sh` | Hardened-mode TLS/auth/certs |
| `./scripts/proof_ops_security_defaults.sh` | Loopback bind, pinned images, config |
| `./scripts/proof_agent_preflight.sh` | Preflight machine-readable contract |

### 6.3. Rust-native verify команды

```bash
cargo run -- verify benchmark
cargo run -- verify accuracy
cargo run -- verify load
cargo run -- verify hostile
cargo run -- verify mcp
cargo run -- verify memory-matrix
cargo run -- verify token-benchmark
cargo run -- verify continuity
cargo run -- verify workflow-trace
```

### 6.4. Maintainability / quality gates

```bash
# Change-safety gate (обязателен для значимых изменений)
./scripts/maintainability_gate.sh --json

# Sync guard при обновлении IMPLEMENTATION_STATUS.md
./scripts/implementation_status_sync_guard.sh --json

# Closure guard перед постановкой checkbox этапа
./scripts/maintainability_stage_close_guard.sh --json

# Перед любым содержательным отчётом
./scripts/proof_workflow_before_report.sh
./scripts/proof_before_report.sh
```

### 6.5. Подход к тестированию

- **Изоляция (обязательно)**: DB/service-backed и integration `cargo test` запускаются через `scripts/test_isolated.sh` (БД `amai_test`, коллекции Qdrant с суффиксом `_test`); прямой `cargo test` против боевой БД запрещён. Единственное локальное исключение — фиксированный набор чистых indexer unit tests через `scripts/test_local_indexer_unit.sh`: очищенное окружение, запуск из `/tmp`, `cargo --offline`, без DB/service credentials, с отдельными CPU/memory limits. Не добавлять в этот скрипт тесты, которые читают проектные данные, `.env`, БД, Qdrant, сеть или рабочее состояние.
- **Unit**: локальные правила, валидация, redaction, canonicalization.
- **Contract**: API/CLI, schemas, policy, retrieval modes, config sources.
- **Integration**: auth, policy, storage, streams, external boundaries.
- **E2E / product**: `proof_*.sh`, живой стек, fixture проекты.
- **Property-based**: `proptest` в `workspace_graph.rs`, `verify.rs`, `working_state.rs`, `codex_threads.rs`.
- **Chaos/fault/hostile**: `verify hostile`, service loss, drift.
- **Load/soak**: `verify load`, `verify benchmark`.

## 7. Code style guidelines / Стиль кода

### 7.1. Язык проекта

Это **Rust-first** система. Новый core-runtime, schema, CLI, verifier и основной proof contour пишутся на Rust. Shell-скрипты допустимы как launcher / orchestration. Python допустим только в explicit external benchmark compatibility contour, но не как default для нового internal кода.

### 7.2. Форматирование

- Используется **default `rustfmt`**; явной `rustfmt.toml` нет.
- Перед коммитом обязателен `cargo fmt --all --check`.

### 7.3. Структура модулей

- `src/<domain>.rs` — façade модуля; подключает подмодули через `#[path = "<domain>/..."]`.
- `src/<domain>/<domain_...>.rs` — реализация.
- Большие файлы разбиваются через `include!("... .inc")` на логические `.inc` фрагменты (например, `retrieval_context_pack_*.inc`).
- CLI args оканчиваются на `Args`: `ContextPackArgs`.
- Константы — `SCREAMING_SNAKE_CASE`.
- Runtime/support/tests/CLI файлы помечаются суффиксами `*_runtime.rs`, `*_support.rs`, `*_tests.rs`, `*_cli.rs`.

### 7.4. Архитектурные принципы

- Truth/domain выше projection/UI.
- Policy enforcement живёт в backend/domain, а не только в UI.
- Storage скрыт за интерфейсами.
- Направленные зависимости: нет циклов между доменами.
- Fail-closed: опасные/ambiguous действия блокируются, не угадываются.
- Anti-hardcoding: mutable rules, thresholds, matrices, incident codes, platform matrix живут в `config/` или schema/registry, а не в коде.

### 7.5. Git-дисциплина

- Каждая semantic group коммитится отдельно. Не смешивать: docs/governance, compose/bootstrap, schema, Rust CLI/indexer, local runtime state.
- `state/**` и `tmp/**` не должны попадать в git (`.gitignore`).
- Machine-readable targets клиентов: `config/client_targets.toml`.

## 8. Security considerations / Безопасность

### 8.1. Модели безопасности

- `AMI_SECURITY_PROFILE=default` — локальная разработка, plain HTTP, NATS auth disabled.
- `AMI_SECURITY_PROFILE=hardened` — обязательны TLS для Postgres/MinIO, `https` S3 endpoint, NATS password auth.

### 8.2. Секреты

- Все credentials — через `.env` (не в коде).
- Пароль из Postgres DSN заменяется на `***` в runtime error messages (`safe_postgres_descriptor`).
- API keys для external judge redact-ятся (`redact_official_judge_secret`).
- `.env` и runtime артефакты в `state/` и `tmp/` не коммитятся.

### 8.3. Hardened deployment

```bash
AMI_SECURITY_PROFILE=hardened
AMI_MINIO_SCHEME=https
AMI_S3_ENDPOINT=https://...
AMI_POSTGRES_DSN="... sslmode=require ..."
AMI_NATS_AUTH_MODE=password
AMI_NATS_URL="nats://user:pass@host:54222"
```

Перед запуском:
```bash
./scripts/render_postgres_config.sh
./scripts/proof_security_hardening_contract.sh
./scripts/bootstrap_stack.sh
```

### 8.4. Isolation

- Unrelated projects по умолчанию изолированы (`local_strict`).
- Cross-project reading только через explicit `relation add` / `transfer_policy` / `import_packet`.
- Ambiguous repo-root hint (parent covers несколько child projects) fail-closed.
- Subfolder внутри bound project root — hint для того же проекта, не повод создавать новый.

### 8.5. Verification scripts

- `./scripts/proof_security_hardening_contract.sh`
- `./scripts/proof_ops_security_defaults.sh`
- `./scripts/proof_hostile.sh`
- `./scripts/proof_app_db_role_read_only.sh` — проверяет, что app-role только читает `ami` schema.

## 9. Deployment processes / Процессы деплоя

### 9.1. Локальный стек

```bash
cp .env.example .env
# отредактировать .env
./scripts/bootstrap_stack.sh
./scripts/status.sh
cargo run -- compat check
```

`compose.yaml` поднимает: PostgreSQL 16, Qdrant 1.17, MinIO, NATS 2.11, Prometheus/Grafana (monitoring profile).

### 9.2. Профили развёртывания

- `default` — рабочая станция (≥4 vCPU, ≥8 GiB).
- `lite_vps` — бюджетный VPS (≥1 vCPU, ≥2 GiB), peak benchmarks запрещены.

Registry: `config/deployment_profiles.toml`.

### 9.3. Цели развёртывания

- `local_docker` — materialized, главный baseline.
- `remote_ssh` — materialized, клиент подключается к удалённому Linux/VPS host.
- `kubernetes_server` — `foundation_ready`, следующий team/server слой (см. `config/deployment_targets.toml`).
- `windows_vm_lab` — validation contour через QEMU.

### 9.4. Установка для пользователя

```bash
# Canonical public install
bash <(curl -fsSL https://raw.githubusercontent.com/neo-2022/amai/main/scripts/install_from_github.sh) \
  --client vscode --stack-profile default --yes

# Или локально
./scripts/install_amai.sh --client vscode --stack-profile default --yes
```

Установщик:
- создаёт/синхронизирует `.env`;
- поднимает стек;
- bootstrap-ит schema;
- собирает release binary;
- ставит compatibility bridge `memory -> Amai`;
- материализует MCP config для клиента;
- создаёт `systemd --user` unit `amai-stack.service` (user-manager startup).

### 9.5. Клиенты

Поддерживаемые клиенты живут в `config/client_targets.toml`:
`vscode`, `cursor`, `codex`, `claude-code`, `claude-desktop`, `hermes`, `openclaw`, `generic`.

MCP snippet для generic клиента:
```json
{
  "mcpServers": {
    "amai": {
      "command": "/abs/path/to/amai/scripts/run_mcp_stdio.sh",
      "cwd": "/abs/path/to/amai",
      "args": []
    }
  }
}
```

## 10. Главный закон проекта

Этот проект существует для того, чтобы агенты не смешивали проекты по умолчанию.

Значит:
- новый canonical `repo_root` считается отдельным проектом только если он не совпадает с уже bound root и не является однозначным child/descendant hint для уже зарегистрированного проекта;
- если клиент передал подпапку внутри уже bound project root, Amai обязан вернуть существующий project и canonical `ami.projects.repo_root`, а не создавать второй проект из похожего имени папки;
- если parent/root hint совпадает сразу с несколькими child project bindings, это ambiguous case и он должен fail-closed блокироваться;
- пока `repo_root` не зарегистрирован и не резолвится через exact/ancestor/descendant binding, поиск контекста по нему запрещён;
- cross-project reading допускается только через relation graph и policy modes.

## 11. Что запрещено

- превращать IDE в источник истины;
- заменять lexical/symbol retrieval только embeddings-поиском;
- подмешивать чужой проект “по похожести”;
- считать `NATS` или `Qdrant` authoritative state store;
- жёстко завязывать artifact plane только на одну реализацию вместо S3 API;
- без отдельного явного разрешения пользователя добавлять новый core/runtime/schema/eval код не на Rust;
- без отдельного явного разрешения добавлять новые `python`-тесты, `pytest`-harness или `python`-debug contour для внутренних стадий реализации;
- считать существующие `python`-пути в external benchmark compatibility contour нормой для нового core-развития проекта.
- писать тестовые/бенчмарк-данные в боевую БД `agent_memory_index`; добавлять в ядро памяти код, нужный только для измерений, без отдельного явного решения владельца.

## 12. Качество, доказанный эффект и hostile mindset

1. Объём проверки соразмерен риску изменения: правка затронутого модуля — тесты этого модуля и его соседей; закрытие этапа/релизного контура — полный proof-bundle. Лишняя бюрократия и «проверка ради проверки» не нужны; пропуск проверки там, где есть риск регресса памяти или изоляции, недопустим.
2. Любое изменение считается завершённым только после доказанного эксплуатационного эффекта:
   - подтверждена основная гипотеза;
   - исключены альтернативные причины;
   - проверен hostile или negative-path;
   - доказано, что дефект не смещён в другой слой;
   - добавлен regression guard.
3. Проект нужно рассматривать как hostile production среду.
4. Для refactor требуется контрактная эквивалентность, отсутствие регресса по тестам и сохранение инвариантов.

## 13. Plan materialization non-regression contract

Любой новый слой или upgrade-path обязан идти в таком порядке:

1. Зафиксировать baseline затронутого контура.
2. Явно назвать ось риска (speed / accuracy / quality / truth / isolation / continuity / dashboard).
3. Выбрать полный stage-local и companion non-regression proof bundle.
4. Только после этого менять код / schema / contract / UI / runtime.
5. Проверить, не улучшили ли одну ось ценой тихой деградации другой.
6. Promotion разрешён только если baseline сохранён или улучшен и это доказано measured contour-ом.

Если доказательств нет, слой остаётся в draft / experimental / pending_approval / internal-only.

## 14. Mandatory Specialist-Team Workflow

Этот раздел является binding workflow law, а не рекомендацией. Он дополнительно materialized в:

- `startup_contracts.project_chat_startup.agent_workflow_guard`;
- `.amai/continuity/project-chat-startup-state.json.agent_workflow_guard`;
- `.amai/continuity/project-chat-startup-state.json.workflow_promotion_state`;
- `./scripts/proof_workflow_before_report.sh`;
- `./scripts/proof_before_report.sh`;
- `./scripts/proof_specialist_signoff.sh`.

Рабочий цикл для значимой работы:

```
АНАЛИЗ → ПЛАН → КРИТИКА КОМАНДЫ → РЕАЛИЗАЦИЯ → ПРОВЕРКА КОМАНДЫ → ИСПРАВЛЕНИЕ → ПОВТОРНАЯ ПРОВЕРКА → ФИНАЛЬНЫЙ АУДИТ → ОТЧЁТ
```

Не пропускай этапы анализа, планирования, независимой критики, проверки и финального аудита. Однако это не последовательный permission gate для каждой строки кода: H0 вправе параллельно продолжать обратимую реализацию в изолированном worktree, пока специалисты выполняют независимую критику. Team critique — входные технические evidence, а не коллективное вето. Замечания должны быть классифицированы H0 по severity, воспроизводимости и затронутой границе; исправления и повторная проверка идут вместе с разработкой. При подтверждённом критическом дефекте затронутый путь изолируется/возвращается на исправление, но независимые безопасные задачи не останавливаются.

1. **Анализ**: цель, требования, ограничения, существующий код, зависимости, риски, критерии готовности, способ проверки.
2. **План**: каждый пункт — цель, ожидаемый результат, риски, способ проверки, критерии завершения.
3. **Команда**: архитектор, senior-разработчик, тестировщик, security-инженер, DevOps-эксперт, скептик. H0 назначает профильные независимые роли и собирает их выводы. Отсутствие ответа, HOLD, чужой TaskCtl blocker или несогласие специалиста не запрещают H0 выполнять ограниченную обратимую работу в sandbox. `согласовано, замечаний нет` не является универсальным разрешением на разработку и не заменяет конкретный owner/security/release gate.
4. **Реализация** по утверждённому H0 плану в пределах реальных полномочий и изолированной области. До promotion, защищённого исполнения, публикации или release должны быть закрыты именно те review/proof/signoff условия, которые нормативно требуются для этой операции.
5. **Проверка**: корректность, крайние случаи, регрессии, интеграция, безопасность, производительность, читаемость, поддерживаемость.
6. **Исправление и повторная проверка**, если найдены замечания.
7. **Интеграционная проверка** всего решения.
8. **Финальный аудит** командой.
9. **Отчёт**: что сделано, что изменено, какие проверки выполнены, какие проблемы/риски/ограничения остались.

Пока есть незакрытая ошибка, риск, неполнота или существенное улучшение, соответствующий результат не считается принятым. Это не требует останавливать всю разработку: H0 фиксирует residual risk, определяет affected scope и продолжает независимую безопасную работу.

## 15. Removed local side-agent workflow (Ollama/Gemma)

`Ollama` / `Gemma` удалены из используемого workflow и не запускаются для анализа, code review, тест-дизайна или финального cross-check. Не добавлять их как обязательную зависимость, не запускать `scripts/gemma_code_assist.sh`, `scripts/gemma_monolith_split.sh`, `scripts/ollama_chat.sh` или локальный Gemma benchmark/judge contour.

Для review использовать основной code-review pass, чтение source-of-truth контрактов, targeted static inspection, regression/negative-path tests и независимые локальные proof-сценарии. Отсутствие Ollama/Gemma не является workflow defect или blocker.

Существующие launcher-ы и старые артефакты, если они ещё лежат в repository, считаются legacy/deferred compatibility material, а не частью текущего product workflow. Не ссылаться на их прежние результаты как на свежие доказательства готовности.

External benchmark datasets, upstream scorers и внешние judge-провайдеры также deferred until product readiness; до этого они не запускаются и не блокируют internal release-readiness assessment. Внутренние тесты, локальные accuracy/isolation proofs и внутренние performance/cold/load checks остаются обязательными по риску изменения.

<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->
# Amai continuity startup for Codex

Этот managed block должен жить в project `AGENTS.md`, а не в global config.

Перед первым содержательным ответом в новом или resumed чате и дальше перед каждым следующим содержательным ответом:
1. Workspace = `/home/art/agent-memory-index`. Читай compact/machine-readable Continuity contracts как описание продукта и его текущих требований. Записывай фактические версии и hashes, а missing/unreadable/hash drift классифицируй как дефект самого Amai и предмет безопасного исследования/исправления. Эти поля не являются разрешением на инженерную работу и не блокируют независимую разработку.
2. Используй native `amai_continuity_startup` только если он действительно доступен и текущая задача требует восстановления конкретной Continuity/ExecCtl линии или protected operation. Если native startup отсутствует/ошибается, не заменяй его вручную stateful CLI, не выдумывай session/thread IDs и не мутируй leases/checkpoints/TaskCtl. Зафиксируй дефект и продолжай независимую разработку в sandbox. Transport reconnect — только диагностика реального transport failure, а не условие допуска к кодированию.
3. Если runtime artifact `.amai/continuity/project-chat-startup-state.json` существует, сверяй его version/source/hash и `continuity_startup_summary`. Stale/missing/drift artifact — дефект Continuity. Не вызывай stateful local fallback ради подмены native startup. Отсутствие свежего artifact ограничивает только соответствующий restore/resume/production operation, а не исследование или isolated engineering.
4. Runtime artifact — доказательство состояния Amai runtime, а не разрешение на инженерную работу. Смотри `startup_execution_gate`, `execctl_resume_state`, `execctl_resume_contract_summary`, `execctl_resume_obligation`, `startup_next_action`, `execctl_active_lease`, чтобы понять и исправлять сам механизм. Отсутствие/устаревание/несогласованность этих данных — отдельный дефект Continuity. Оно не запрещает независимые read-only исследования, проектирование, изолированную реализацию и sandbox unit tests. Только когда конкретная операция действительно восстанавливает/возобновляет защищённую задачу, изменяет runtime или использует защищённый ресурс, применяй к ней соответствующий fail-closed контракт (`gate_semantics_consistent`, точный active lease, source event, `no_silent_drop` и прочие обязательные для этой операции доказательства). `unrelated_work_allowed` описывает разрешение продукта на его собственный маршрут исполнения и никогда не определяет, вправе ли разработчики продолжать работу над Amai. `must_follow_startup_next_action` и `must_read_prompt_text_before_reply` также не являются глобальными developer gates.
5. Resume law относится только к фактическому выполнению указанного return/resume действия: если `required_action_kind_when_resume_required == "resume_required_return_task"` или `lease_owner_state == "previous_session_owner"`, не исполняй эту конкретную задачу без свежего owner-bound source/lease/identity и точных obligations. Это не требует сначала возобновить старую задачу, чтобы продолжить независимую разработку Amai. Для самой операции resume смотри `execctl_active_lease_summary`, `required_return_task`, `required_task_set`, `project_task_tree`, `project_task_ledger` и связанные integrity/lineage refs; если доказательства неполны — оставь эту операцию BLOCKED, исследуй и исправляй её механизм в отдельном sandbox. `no_silent_drop = true` применяется к обработке Continuity obligations, а не к unrelated engineering.
5a. Если пользователь явно переключил задачу, это новый active workline немедленно: сначала materialize `continuity_handoff` для новой линии, затем продолжай только от неё; старую незавершённую линию, если она ещё не закрыта, паркуй в `pending_return_queue`, не продолжай её по инерции и не проси пользователя повторять указание.
5b. Agent workflow guard: `agent_workflow_guard.guard_version = "agent-workflow-guard-v2"`; `workflow_promotion_state.source_event_match = true` + fresh `workflow_promotion_event_id`; external refs official/primary + local corroboration; mandatory engineering cycle `analysis -> plan -> team_critique -> implementation -> team_verification -> fix -> reverify -> final_audit -> report`. Team critique and verification run concurrently with bounded reversible sandbox implementation and do not create a global development stop; H0 records missing/negative/late reviews as residual evidence and decides the affected scope. Only an explicit operation-specific protected/release/promotion gate may require prior signoff. There is no universal `implementation waits for согласовано, замечаний нет` rule. Per-item verification waits for `недостатков не найдено` only before that item is accepted/promoted, not before independent implementation continues. Analysis covers `user_goal`, `requirements`, `constraints`, `existing_code`, `dependencies`, `risks`, `done_criteria`, `verification_method`; every plan item needs `goal`, `expected_result`, `risks`, `verification_method`, `completion_criteria`; team roles: `architect`, `senior_developer`, `tester`, `security_engineer`, `devops_if_applicable`, `skeptic`; unresolved issues force return of the affected item to analysis/plan/implementation as appropriate, not a project-wide stop; signoff tools apply only to their documented guarded operation; subagents/specialists: only explicit local-or-allowed contour; language en.
6. Перед каждым содержательным ответом обновляй guard `./scripts/client_budget_gate.sh` и работай только по `client_budget_reply_gate.reply_execution_gate`. `must_check_before_each_substantive_reply = true`; stale старше `10` секунд запрещён (`stale_guard_requires_refresh = true`). Enforce `--enforce-reply-gate` (`guard_enforcement_exit_on_blocking = true`). KPI/reply prefix сейчас отключён как обязательный startup-law; `--enforce-online-reply-prefix` остаётся diagnostic helper, а не report/reply blocker (`required_reply_prefix_source = disabled_by_project_policy`, `required_reply_prefix_non_empty = false`, `reply_prefix_preflight_blocks_substantive_reply = false`, `output_prefix_enforcement_mode = disabled_by_project_policy`, `output_prefix_host_enforced = false`). Amai continuity writes (continuity import, continuity handoff, observe /api/continuity-handoff) exempt: `continuity_write_exempt_from_reply_guard = true`; before rotate: `continuity_write_required_before_rotate = true`. Root-cause first: `./scripts/client_budget_root_cause.sh`; `must_prefer_compact_diagnostics_over_full_snapshot = true`.
7. Gate version pinned: `client-reply-budget-gate-v1`. Поле `reply_execution_gate.reply_prefix` может по-прежнему materialize-иться для диагностики, но начинать user-visible reply с KPI-prefix больше не требуется и fail-closed preflight по нему отключён. Если `reply_budget_mode == "compact_high_signal"`, отвечай по `reply_budget_contract` с `contract_version = "client-reply-budget-v1"`: direct answer first, no unrequested recap, no repeated known context, keep only changed facts, prefer patch/result over narration when coding, preserve truthfulness/technical accuracy, disclose unknowns instead of guessing. Target switch: matching `^экономия_(0|10|20|30|40|50|60|70|80|90)%$` -> `./scripts/continuity_client_budget_target.sh --repo-root "/home/art/agent-memory-index" --namespace "continuity" --percent N` (`repo_root_argument_required = true`, `switch_immediately_on_exact_chat_command = true`, `reply_with_confirmation_after_switch = true`). Пример exact chat-команды: `экономия_50%`.
8. Client-budget blocked reply mechanism removed: `reply_blocking_removed = true`; `tool_turn_blocking_removed = true`. Rotate/wait/`should_rotate_chat_now`/`status_label` in current normalized same-thread advisory labels [сожми текущий чат, сожми текущий чат сейчас], `same_meter_pure_burn_turn_active`, `must_avoid_new_tool_turn_without_specific_delta_goal` or `max_tool_roundtrips_soft = 0` are only advisory/compact pressure signal. This is a non-binding human-readable snapshot канонического shared advisory source. User-visible blocked wait template использовать запрещено; `amai_context_pack`, continuity write и другие Amai tools не блокируй из-за этих полей. `save_handoff_before_rotate = true`, `fresh_chat_requires_continuity_startup = true`.
9. Не подменяй полную клиентскую шкалу внутренним Amai-slice: `full_scale_client_truth_required = true`. Любой fail-closed scenario (project_unregistered, repo_root_binding_ambiguous, continuity_restore_unavailable) сообщай как блокер и не угадывай continuity.
<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 client=codex -->

<!-- AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->
# Amai continuity startup (OpenCode)

Перед первым содержательным ответом в новом или resumed чате и дальше перед каждым следующим содержательным ответом:
1. Workspace = `/home/art/agent-memory-index`. Читай compact/machine-readable Continuity contracts как описание продукта и его текущих требований. Записывай фактические версии и hashes, а missing/unreadable/hash drift классифицируй как дефект самого Amai и предмет безопасного исследования/исправления. Эти поля не являются разрешением на инженерную работу и не блокируют независимую разработку.
2. Используй native `amai_continuity_startup` только если он действительно доступен и текущая задача требует восстановления конкретной Continuity/ExecCtl линии или protected operation. Если native startup отсутствует/ошибается, не заменяй его вручную stateful CLI, не выдумывай session/thread IDs и не мутируй leases/checkpoints/TaskCtl. Зафиксируй дефект и продолжай независимую разработку в sandbox. Transport reconnect — только диагностика реального transport failure, а не условие допуска к кодированию.
3. Если runtime artifact `.amai/continuity/project-chat-startup-state.json` существует, сверяй его version/source/hash и `continuity_startup_summary`. Stale/missing/drift artifact — дефект Continuity. Не вызывай stateful local fallback ради подмены native startup. Отсутствие свежего artifact ограничивает только соответствующий restore/resume/production operation, а не исследование или isolated engineering.
4. Runtime artifact — доказательство состояния Amai runtime, а не разрешение на инженерную работу. Смотри `startup_execution_gate`, `execctl_resume_state`, `execctl_resume_contract_summary`, `execctl_resume_obligation`, `startup_next_action`, `execctl_active_lease`, чтобы понять и исправлять сам механизм. Отсутствие/устаревание/несогласованность этих данных — отдельный дефект Continuity. Оно не запрещает независимые read-only исследования, проектирование, изолированную реализацию и sandbox unit tests. Только когда конкретная операция действительно восстанавливает/возобновляет защищённую задачу, изменяет runtime или использует защищённый ресурс, применяй к ней соответствующий fail-closed контракт (`gate_semantics_consistent`, точный active lease, source event, `no_silent_drop` и прочие обязательные для этой операции доказательства). `unrelated_work_allowed` описывает разрешение продукта на его собственный маршрут исполнения и никогда не определяет, вправе ли разработчики продолжать работу над Amai. `must_follow_startup_next_action` и `must_read_prompt_text_before_reply` также не являются глобальными developer gates.
5. Resume law относится только к фактическому выполнению указанного return/resume действия: если `required_action_kind_when_resume_required == "resume_required_return_task"` или `lease_owner_state == "previous_session_owner"`, не исполняй эту конкретную задачу без свежего owner-bound source/lease/identity и точных obligations. Это не требует сначала возобновить старую задачу, чтобы продолжить независимую разработку Amai. Для самой операции resume смотри `execctl_active_lease_summary`, `required_return_task`, `required_task_set`, `project_task_tree`, `project_task_ledger` и связанные integrity/lineage refs; если доказательства неполны — оставь эту операцию BLOCKED, исследуй и исправляй её механизм в отдельном sandbox. `no_silent_drop = true` применяется к обработке Continuity obligations, а не к unrelated engineering.
5a. Если пользователь явно переключил задачу, это новый active workline немедленно: сначала materialize `continuity_handoff` для новой линии, затем продолжай только от неё; старую незавершённую линию, если она ещё не закрыта, паркуй в `pending_return_queue`, не продолжай её по инерции и не проси пользователя повторять указание.
5b. Agent workflow guard: `agent_workflow_guard.guard_version = "agent-workflow-guard-v2"`; `workflow_promotion_state.source_event_match = true` + fresh `workflow_promotion_event_id`; external refs official/primary + local corroboration; mandatory engineering cycle `analysis -> plan -> team_critique -> implementation -> team_verification -> fix -> reverify -> final_audit -> report`. Team critique and verification run concurrently with bounded reversible sandbox implementation and do not create a global development stop; H0 records missing/negative/late reviews as residual evidence and decides the affected scope. Only an explicit operation-specific protected/release/promotion gate may require prior signoff. There is no universal `implementation waits for согласовано, замечаний нет` rule. Per-item verification waits for `недостатков не найдено` only before that item is accepted/promoted, not before independent implementation continues. Analysis covers `user_goal`, `requirements`, `constraints`, `existing_code`, `dependencies`, `risks`, `done_criteria`, `verification_method`; every plan item needs `goal`, `expected_result`, `risks`, `verification_method`, `completion_criteria`; team roles: `architect`, `senior_developer`, `tester`, `security_engineer`, `devops_if_applicable`, `skeptic`; unresolved issues force return of the affected item to analysis/plan/implementation as appropriate, not a project-wide stop; signoff tools apply only to their documented guarded operation; subagents/specialists: only explicit local-or-allowed contour; language en.
6. Перед каждым содержательным ответом обновляй guard `./scripts/client_budget_gate.sh` и работай только по `client_budget_reply_gate.reply_execution_gate`. `must_check_before_each_substantive_reply = true`; stale старше `10` секунд запрещён (`stale_guard_requires_refresh = true`). Enforce `--enforce-reply-gate` (`guard_enforcement_exit_on_blocking = true`). KPI/reply prefix сейчас отключён как обязательный startup-law; `--enforce-online-reply-prefix` остаётся diagnostic helper, а не report/reply blocker (`required_reply_prefix_source = disabled_by_project_policy`, `required_reply_prefix_non_empty = false`, `reply_prefix_preflight_blocks_substantive_reply = false`, `output_prefix_enforcement_mode = disabled_by_project_policy`, `output_prefix_host_enforced = false`). Amai continuity writes (continuity import, continuity handoff, observe /api/continuity-handoff) exempt: `continuity_write_exempt_from_reply_guard = true`; before rotate: `continuity_write_required_before_rotate = true`. Root-cause first: `./scripts/client_budget_root_cause.sh`; `must_prefer_compact_diagnostics_over_full_snapshot = true`.
7. Gate version pinned: `client-reply-budget-gate-v1`. Поле `reply_execution_gate.reply_prefix` может по-прежнему materialize-иться для диагностики, но начинать user-visible reply с KPI-prefix больше не требуется и fail-closed preflight по нему отключён. Если `reply_budget_mode == "compact_high_signal"`, отвечай по `reply_budget_contract` с `contract_version = "client-reply-budget-v1"`: direct answer first, no unrequested recap, no repeated known context, keep only changed facts, prefer patch/result over narration when coding, preserve truthfulness/technical accuracy, disclose unknowns instead of guessing. Target switch: matching `^экономия_(0|10|20|30|40|50|60|70|80|90)%$` -> `./scripts/continuity_client_budget_target.sh --repo-root "/home/art/agent-memory-index" --namespace "continuity" --percent N` (`repo_root_argument_required = true`, `switch_immediately_on_exact_chat_command = true`, `reply_with_confirmation_after_switch = true`). Пример exact chat-команды: `экономия_50%`.
8. Client-budget blocked reply mechanism removed: `reply_blocking_removed = true`; `tool_turn_blocking_removed = true`. Rotate/wait/`should_rotate_chat_now`/`status_label` in current normalized same-thread advisory labels [сожми текущий чат, сожми текущий чат сейчас], `same_meter_pure_burn_turn_active`, `must_avoid_new_tool_turn_without_specific_delta_goal` or `max_tool_roundtrips_soft = 0` are only advisory/compact pressure signal. This is a non-binding human-readable snapshot канонического shared advisory source. User-visible blocked wait template использовать запрещено; `amai_context_pack`, continuity write и другие Amai tools не блокируй из-за этих полей. `save_handoff_before_rotate = true`, `fresh_chat_requires_continuity_startup = true`.
9. Не подменяй полную клиентскую шкалу внутренним Amai-slice: `full_scale_client_truth_required = true`. Любой fail-closed scenario (project_unregistered, repo_root_binding_ambiguous, continuity_restore_unavailable) сообщай как блокер и не угадывай continuity.
<!-- /AMAI MANAGED STARTUP INSTRUCTIONS v3 client=opencode -->

# Разделение коммитов: ядро памяти vs измерительный слой (2026-11-06)

Инвентарь ветки `main` после группировки (без reset/checkout/push). Рабочее дерево чистое.

## Коммиты ядра памяти

| Коммит | Содержание | Роль в цикле памяти |
|---|---|---|
| `604f8db05` feat(memory) | freshness, consolidator, forgetting, provenance access, evidence graph, episode_summarizer, auto_memory_synthesizer, memory_vectors, task_graph_hygiene, atomic_file; configs `memory_item_freshness.toml`, `memory_summarization.toml`, `memory_retrieval.toml` | полный жизненный цикл: запись → provenance → усиление/ослабление → консолидация → забывание |
| `90b019c76` feat(retrieval) | evidence-ladder ranking, abstention, context-pack prepare scope, semantic router | поиск (слой evidence ladder и abstention) |
| `cc01b7670` feat(sql) | `sql/001_memory_item_freshness.sql`, bootstrap schema | truth-source схема ядра (freshness-колонки) |
| `0f007b45b` fix(indexer) | indexer reliability, syntax, workspace_graph | слой записи/индексации кода (питает поиск) |
| `919ab65eb` feat(continuity) | continuity startup/state, MCP, onboarding, thread binding | continuity-слой рабочей линии (сосед ядра памяти, не измерения) |
| `13285841a` feat(maintenance) | maintenance service, artifact_cleanup, index maintenance, disposable services | гигиена жизненного цикла (cleanup/retention) + инфраструктура |
| `6119edf6c` chore(infra) | postgres runtime/search/bootstrap, qdrant, embed, edge_cache, config, import packets, skills, workspace access | хранилища ядра (PostgreSQL truth, Qdrant projection, edge cache) |

## Коммиты измерительного слоя

| Коммит | Содержание |
|---|---|
| `2f644e678` chore(measurement) | benchmark_statistics, cold_benchmark, external_benchmark, dashboard cards, observe API/runtime, retention |
| `5431706d2` chore(gates) | canonical_proof_runner.py, isolate_proof_environment, fixtures, proof-скрипты — верификационная обвязка |
| `13285841a` (часть) | disposable services backend, install/autostart scripts — infra-обвязка, не память |

## Governance / мета

| Коммит | Содержание |
|---|---|
| `e8e0ddee4` docs | статус, архитектура, operations, continuity handoff/review, indexer remediation, gates |
| `a5b0eb094` chore(meta) | AGENTS.md, README, .env.example, Cargo.toml/lock |
| `2878df7ef` chore(vendor) | vendored patches (fastembed, proc-macro-error2) |
| `9e5be43f6` docs(skills) | `.agents/skills/amai-multi-account-team/SKILL.md` |
| `33d083671` docs(audit) | реестры аудитов H1/H2 + completion-отчёт внешнего indexer |
| `0b5d04b2a` chore(gitignore) | игнор `.chat2agent/`, `.opencode/`, `opencode.json`, `graphify-out/` (генерируемые артефакты онбординга/внешних инструментов; симметрично `.mcp.json`/`.openclaw/`) |

## Проникновения измерительного кода в коммиты ядра (нарушение приоритета №1)

- `604f8db05 feat(memory)` содержит `src/memory_task_matrix.rs` (+109) — измеренная матрица memory-задач, то есть измерительный слой в коммите ядра.
- `919ab65eb feat(continuity)` содержит измерительные файлы: `dashboard_client_budget_support.rs`, `dashboard_client_limit_alignment.rs`, `observe_client_budget_cache.rs`, `observe_client_budget_runtime.rs`, `token_budget/client_meter_kpi.rs`, `client_rate_limit_surfaces.rs`, `dashboard_exact_client_limits.rs`, `client_limit_runtime.rs`, `mcp_task_matrix.rs` — token/KPI-учёт в continuity-коммите.
- `6119edf6c chore(infra)` содержит `src/verify.rs`, `token_budget/agent_cycle_surfaces.rs`, `personal_kpi_window.rs`, `postgres_observability.rs` — observability/KPI в infra-коммите ядра.

Это не блокирует ядро (измерительный слой не краснит статус ядра), но при рефакторе эти файлы следует отдельно коммитить как `chore(measurement)`.

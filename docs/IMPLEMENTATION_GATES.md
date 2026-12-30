# Карта проверок и дебаггинга по этапам

> Для всех задач indexer/retrieval/Qdrant/benchmark обязательны также `docs/INDEXER_PERFORMANCE_AND_BENCHMARK_STANDARD.md`, `config/indexer_world_class_targets.toml` и канонический vector profile `config/amai_vector_retrieval_targets.toml`. Этот файл определяет применимые proof/gate команды; нормативный документ определяет целевые значения, их статусы и правила сопоставимости. External benchmark suites остаются deferred до product readiness и отдельного разрешения: наличие внешних reference values в нормативе не означает разрешения запускать внешние datasets или считать их pre-release gate.

## Зачем нужен этот документ

Этот документ отвечает на один вопрос:
- как агент понимает, какими proof, verify, debug и reconcile механизмами проверять текущий этап.

Агент не должен угадывать это по названиям скриптов.

## Главный закон этого документа

Если для этапа уже существует готовый внутренний benchmark, proof-script или measured matrix harness, агент обязан сначала использовать именно его. External benchmark suites остаются deferred до product readiness.

То есть:
- применимые внутренние test/proof контуры обязательны; external benchmark suites are deferred until product readiness;
- ad-hoc локальная проверка может быть только дополнением;
- локальная самопроверка не заменяет существующий применимый внутренний benchmark/proof harness;
- если внутренний harness подходит этапу, без него этап нельзя честно закрывать; external harnesses до product readiness не требуются.
- checkbox этапа нельзя закрывать после одного удобного blocking-proof;
- сначала обязателен весь уже materialized и подходящий для этапа набор harness;
- если изменение задевает соседний shared contour того же этапа
  (`speed / accuracy / isolation / truth / dashboard / continuity`),
  обязателен и companion non-regression harness для этого контура;
- любой harness, который используется для stage-close, обязан сам идти в полном benchmark режиме;
- если скрипт запускает урезанные `warmup/iterations`, это smoke-contour, а не stage-close proof;
- если benchmark публикует результат в dashboard, после прогона обязателен ещё и dashboard-check по соответствующей карточке или snapshot surface;
- canonical dashboard-check path:
  - использовать уже поднятый observe host и читать `/api/dashboard`;
  - для локального default bind это обычно `http://127.0.0.1:9464/api/dashboard`;
  - проверять именно matching `benchmark_cards[]`, а не гадать по сырым payload source lane;
- агент не имеет права ждать, пока пользователь отдельно напомнит про какой-то benchmark;
- если contour уже materialized и подходит touched surface, его надо запускать проактивно;
- правило простое:
  сначала полный подходящий stage bundle, потом решение о закрытии этапа.
- при каждом stage gate нужно проверять non-regression по 4 осям проекта:
  - скорость;
  - точность;
  - качество;
  - правдивость.
- если хотя бы одна ось просела, этап не закрывается:
  - сначала root-cause;
  - потом fix/recovery;
  - потом повторный benchmark/proof.

И ещё один жёсткий закон:
- для внутренних стадий проекта default verification/runtime language = `Rust`;
- если уже есть Rust-native contour, агент не имеет права обходить его новым `python`-harness “для удобства”;
- существующие `python`-пути допустимы только внутри уже materialized external benchmark compatibility paths.

## Как агент должен им пользоваться

Порядок такой:

1. Открыть `IMPLEMENTATION_STATUS.md`.
2. Определить текущий этап по checkbox и статусу.
3. Открыть соответствующий этап в `AMAI_GLOBAL_MEMORY_ROADMAP.md`.
4. Если изменение затрагивает critical zone или делает заметный refactor, пройти `./scripts/maintainability_gate.sh --json`.
4a. Если как часть значимого шага обновляется `docs/IMPLEMENTATION_STATUS.md`, после обновления пройти `./scripts/implementation_status_sync_guard.sh --json`.
4b. Если значимый этап собираются закрывать checkbox-ом, перед изменением checkbox пройти `./scripts/maintainability_stage_close_guard.sh --json`.
5. Открыть соответствующий раздел этого документа.
6. Использовать:
   - базовые механизмы;
   - stage-specific proof;
   - stage-specific debug/reconcile path.
   - существующие benchmark/proof harness раньше ad-hoc проверок.
7. Закрывать этап только после полного цикла:
   - tests;
   - весь подходящий stage-local и companion benchmark/proof bundle;
   - dashboard-check для всех benchmark contours, которые публикуются в dashboard;
   - manual check;
   - debug/fix;
   - retest.

## Client onboarding / continuity lifecycle bundle

Если изменение затрагивает MCP client config, connect/reconnect/disconnect, managed startup instructions, native hooks или workspace/global config ownership, использовать существующие proofs:

- `./scripts/proof_client_continuity_lifecycle.sh` — isolated connect/reconnect/disconnect, preservation of unrelated settings, guarded edits, and shared Codex/Cline user-global config conflicts; Continue workspace-local behavior is included.
- `./scripts/proof_client_auto_startup_opencode.sh` — isolated OpenCode artifacts/startup contract; synthetic-only.
- `./scripts/proof_client_auto_startup_kimi_code.sh` — isolated Kimi dispatcher/config contract; synthetic-only.
- `./scripts/proof_client_auto_startup_opencode_live.sh` — when the OpenCode CLI is installed, actual headless `session.created` hook evidence, exact session-ID/ExecCtl lease-owner equality, and disabled-marker negative control. It creates a local OpenCode session but does not invoke a model and does not certify GUI/TUI interaction.

Truth boundary: a synthetic Kimi dispatcher test does not establish a native Kimi Code SessionStart. Kimi Code remains Tier-2 until the actual CLI/session is available and its session anchor and negative control pass. Do not close the required-return workline or report task-wide Tier-1 while that native evidence is missing.

## Канонический benchmark registry

Этот список нужен затем, чтобы агент не выбирал benchmarks по памяти и не ждал напоминаний пользователя.

### Retrieval / memory bundle

Если изменение задевает retrieval, scope filtering, visibility, relation graph, context pack, truth/artifact split, dashboard benchmark surface или любую memory-plane производительность, обязательны применимые внутренние proof-ы:
- `./scripts/proof_performance.sh`
- `./scripts/proof_accuracy.sh`
- `./scripts/proof_load.sh`
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_cold_benchmark_self_contained.sh` (isolated, repo-local pre-readiness cold proof)
- `./scripts/proof_cold_benchmark.sh` only when its configured sibling repository exists and is explicitly prepared in the isolated contour; absence of `../my_langgraph_agent` is not a product blocker
- `./scripts/proof_cold_benchmark_canonical.sh` is deferred until product readiness because it materializes a repo pool with remote Git clones; do not run it before explicit post-readiness authorization
- dashboard-check через `/api/dashboard` для:
  - `Hot Load Benchmark / latest_retrieval_load_hot`
  - `Hot Retrieval Benchmark / latest_retrieval_hot`
  - `Cold End-to-End Benchmark / latest_cold_path_benchmark`
  - `Accuracy / Isolation Verification / latest_retrieval_accuracy`

### Internal vector / Qdrant regression bundle

Если изменение задевает vector path, semantic retrieval, Qdrant integration или scope filtering, до product readiness обязательны внутренние проверки по риску изменения:
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_accuracy.sh`
- `./scripts/proof_performance.sh`
- relevant scope/isolation and negative-path proofs.

External VectorDBBench / ANN datasets, external harvest and external adapter proofs are deferred until product readiness and explicit owner authorization. They are not pre-release gates. Если legacy external benchmark card already exists in a dashboard snapshot, it is historical/deferred data and must not be presented as a current release-readiness verdict.

### Token / compare bundle

Если изменение задевает compare-plane, token telemetry, savings surface или benchmark UX, обязательны:
- `./scripts/proof_token_benchmark.sh`
- `./scripts/proof_token_benchmark_suite.sh`
- `./scripts/proof_token_live_turn_savings_matrix.sh`
- `./scripts/proof_token_art_live_turn_savings.sh`
- `./scripts/proof_benchmark_matrix.sh`

### External memory benchmark registry (deferred until product readiness)

LongMemEval, AMA-Bench, MemoryAgentBench, LoCoMo, official upstream scorers and external judge providers are intentionally deferred until the product reaches internal product readiness and the owner explicitly authorizes a post-readiness evaluation. Do not download external datasets, run external benchmark harnesses, invoke external judges, or spend time on scorer parity during pre-release implementation.

Pre-release readiness is established through internal source-of-truth checks, the isolated full test suite, scope/isolation and negative-path proofs, local memory task matrix, and applicable local accuracy/performance/cold/load proofs. External benchmark maturity is not a prerequisite for internal stage closure or product readiness.

Truth boundary:
- do not claim external benchmark-grade maturity before an authorized external evaluation actually runs;
- existing registry/harness/source/real-runtime/real-score/upstream-parity notes below are historical/future-runbook material only, not active pre-release instructions;
- do not refresh, download, score, or promote those artifacts until product readiness and explicit authorization;
- after readiness, external benchmark evaluation may be planned as a separate optional workstream, with its own scope, budget, privacy and provider approvals.

#### Historical implementation notes (future-only; do not execute before product readiness)

The detailed dataset/scorer requirements below are retained as future-runbook provenance. They apply only if external evaluation is explicitly authorized after product readiness; they are not current stage-close or release gates.

Fresh status 2026-04-24:
- `./scripts/proof_memory_external_benchmarks.sh` теперь является proof для `download + adapter workspace + normalized case preparation + synthetic runtime/score smoke`, а не для полного scored benchmark verdict;
- LongMemEval `longmemeval_s_cleaned`, MemoryAgentBench (`accurate_retrieval`, `conflict_resolution`, `long_range_understanding`, `test_time_learning`) и LoCoMo `locomo10` обязаны иметь non-empty normalized cases with question/context/id before proof can pass;
- LoCoMo converter должен раскрывать `qa[]` в отдельные cases и рендерить `conversation.session_*` as context; прежнее состояние `10 cases / missing question+context+answer` считается fixed proof-harness defect;
- AMA-Bench now has proof-backed normalized cases and bounded runtime+baseline-score evidence from the manual HF dataset install; full dataset runtime and benchmark-grade maturity remain `external-maturity-gap`;
- external memory benchmark-grade maturity остаётся не доказанной, пока не пройден полный real benchmark runtime+score contour и, где применимо, official upstream scorer parity.

Fresh refresh 2026-04-25:
- `./scripts/proof_memory_external_benchmarks.sh` rerun green in the same bounded lane; it did not add real benchmark predictions, real scored outputs or upstream scorer parity.
- MemoryAgentBench prep is operationally heavy: `accurate_retrieval` produced multi-GiB normalized/request artifacts for 2000 cases. Future stage-close or regular benchmark automation must account for artifact size, runtime and cleanup separately from correctness.

Fresh bounded real runtime 2026-04-26:
- `./scripts/proof_memory_external_real_bounded.sh` materializes bounded, dataset-specific LongMemEval execution evidence: limited `longmemeval_s_cleaned` normalized cases, real `external-memory-run` predictions, runtime status/case metrics and `external-memory-score` baseline output.
- `./scripts/proof_memory_external_real_bounded_ama_bench.sh` materializes bounded, dataset-specific AMA-Bench execution evidence: limited `ama_bench_manual` normalized cases, real `external-memory-run` predictions, runtime status/case metrics and `external-memory-score` baseline output, while keeping `official_scorer_boundary.source_kind=official_scorer_contract_unavailable`.
- `./scripts/proof_memory_external_real_bounded_memoryagentbench.sh` materializes bounded, dataset-specific MemoryAgentBench execution evidence: limited `memoryagentbench_conflict_resolution`, `memoryagentbench_long_range_understanding`, and `memoryagentbench_test_time_learning` normalized cases, real `external-memory-run` predictions, runtime status/case metrics and `external-memory-score` baseline output, while keeping `official_scorer_boundary.source_kind=official_scorer_contract_unavailable`. Fresh reruns also materialize and bounded-proof-check the joint invariant `top_ranked_relevance_and_gold_answer_supported_retrieval_cases <= top_ranked_gold_answer_supported_retrieval_cases` for these named profiles, and now fail-closed on explicit boolean-typed `runtime_corpus_sha256` / `runtime_corpus_reused_from_previous_case` fields. On the current default bounded limit (`AMAI_EXTERNAL_MEMORY_REAL_LIMIT=3`), the bounded truth is profile-specific: `conflict_resolution` and `test_time_learning` must show one corpus hash with `2/3` reused cases and `index_project_ms=0` on the reused cases, while `long_range_understanding` must show three distinct corpus hashes with `0/3` reused cases. This is a bounded proof requirement for those datasets, not a general promotion gate or cache maturity claim.
- `./scripts/proof_memory_external_real_bounded_memoryagentbench_accurate_retrieval_blocked.sh` materializes the bounded `memoryagentbench_accurate_retrieval` slice as a still-blocker-visible contour, and the benchmark-specific shaping blocker is indeed gone in the bounded run. But the truthful retrieval story is explicitly split: on the current default bounded limit (`AMAI_EXTERNAL_MEMORY_REAL_LIMIT=3`), the slice carries perfect baseline answers while the primary local semantic retrieval lane stays negative (`question_relevant_cases=0/3`, `gold_answer_supported_cases=0/3`). The runtime proxy surfaces are mixed rather than uniformly positive: `retrieval_answer_cases=2`, `fallback_scan_cases=1`, `top_ranked_relevant_retrieval_cases=2`, `gold_answer_supported_retrieval_cases=0`, `top_ranked_structural_fact_supported_cases=0`, `benchmark_specific_query_override_cases=0`, `benchmark_specific_answer_extraction_cases=0`, `benchmark_specific_shaping_present=false` and `generic_runtime_maturity=true`. The runtime also now proves identical-corpus reuse on this default fixed slice: `runtime_corpus_unique_sha_count=1`, `runtime_corpus_reused_cases=2`, reused cases keep `index_project_ms=0`. The bounded latency story has also advanced further: after correcting the synthetic-runtime edge-cache skip gate to match the actual `.md` runtime corpus shape, the current bounded run now materializes cold first-case `index_project_ms` at about `0.87s`, bounded `index_project_ms.avg` at about `0.29s`, and bounded `total_case_ms.avg` at about `0.91s`. `latency_maturity=false` still stays blocker-visible, but no longer because cold indexing dominates the slice average; the remaining latency blocker is simply that this is not a latency-grade contour, only a fixed bounded slice. This reuse is intentionally narrow and fail-closed: it is same-process, same-run, byte-identical materialized runtime-corpus reuse guarded by the current `paths.txt` materialization, not a persistent cross-run cache, not a claim about hidden environment dependencies, and not semantic equivalence. That means the bounded slice is now generic on the runtime/query/extraction side, but it still does not show positive semantic retrieval support on the current ranked-preview-set lane. The same proof writes `bounded-proof-contract.json`, and that contract must keep `benchmark_grade_maturity=false`, `official_upstream_scorer_parity=false`, `answer_source_rate_semantic_proof=false`, `latency_maturity=false` and blocker-visible semantic/scorer reasons. The script now also re-runs targeted Rust negative tests for malformed/missing resume identity fields and for the `paths.txt`/same-hash reuse gate, so the bounded contour no longer relies on a happy-path-only launcher story for those reject paths; those tests prove reject-path behavior, not a broader filesystem-stability guarantee.
- `./scripts/proof_qdrant_postgres_failure_contract.sh` materializes the cross-store `Qdrant/Postgres` recovery-contract contour as a standalone harness instead of leaving it implicit inside the bounded MemoryAgentBench lane. It must keep the four branch classes explicit and green via targeted Rust tests: `before_qdrant_update` must surface `consistency_state=postgres_failure_before_qdrant_update` with `required_action=retry_or_investigate_postgres_before_retrying_qdrant_mutation`; compensated rollback branches must surface `cross_store_consistency_restored_by_compensation` with `no_further_cross_store_recovery_required`; `commit_outcome_unknown` branches must surface `cross_store_consistency_unknown_commit_outcome` with `manual_cross_store_investigation_required`; compensation-failure branches must surface `cross_store_inconsistent_after_compensation_failure` with the same manual-investigation action. The harness also requires an emitter-level observability test for `index_project.qdrant_postgres_failure_verdict`, a forced runtime test entering `index_project_file_under_lock`, and a test-only remediation-bundle assertion for manual-investigation branches. **The remediation-bundle writer and verdict structures are under `#[cfg(test)]`; they are not a production recovery queue.** Also, the test-only `AMAI_TEST_FORCE_REPLACE_DOCUMENT_INDEX_FAILURE` seam returns its synthetic `commit_outcome_unknown` error after transactional DML but before `transaction.commit()` is called. Dropping that transaction rolls it back; this seam tests error-branch selection and logging, not a real lost COMMIT acknowledgement or a server-committed/client-unacknowledged outcome. Production cleanup retry is a separate mechanism: the source persists fsynced scoped cleanup-intent markers before Qdrant mutation, and on a publication error it re-reads canonical PostgreSQL point IDs and prunes the pinned Qdrant collection; if the read/prune cannot complete, the marker remains for maintenance replay. That production marker lifecycle still requires isolated fault-injection tests, including both commit-not-applied and commit-applied/ack-lost cases, and must not be inferred from this unit harness. A dedicated ignored isolated test, `durable_replay_resolves_real_commit_ack_loss_and_precommit_backend_termination`, is now wired into `scripts/proof_qdrant_point_id_integrity.sh`; it drives a real PostgreSQL transaction through a localhost protocol proxy that drops `CommandComplete("COMMIT")`, then separately terminates a PostgreSQL backend before COMMIT. It verifies canonical PostgreSQL state, durable marker replay and the exact resulting Qdrant point set. Until this exact-tree test runs successfully, this is a test implementation—not acceptance evidence. The script runs in a hermetic offline environment, clears production PostgreSQL/Qdrant credential variables, pins `--bin amai-indexer-proof`, and preflights a fixed 11-filter allowlist against that binary's `--list` output. Every filter must match at least one test and its executed test count must equal the preflight count; a zero-test filter or changed selection fails closed. It writes one log per filter and `tmp/qdrant-postgres-failure-contract/proof-contract.json`, including exact Git HEAD, source-tree SHA-256, filter names, 11 filter count and selected case count. The current 2026-11-13 run passed 11 filters / 12 Rust test cases on HEAD `50ef0d7cb012921f4440a651682d08869f03c1b1`, source-tree SHA-256 `14aeb7fd3abc9dffea994461016eebeda5b0523e93cd71ac73fc49700d60a9b1`. Use the artifact only as a machine-readable disclaimer for explicit branch mapping, emitted observability fields, the forced runtime seam, and the fact that this remains forced-failure proof rather than distributed-transaction or crash-safe runtime maturity. This harness does not prove production durable retry, distributed-transaction maturity, or semantic benchmark behavior.
- This proof explicitly remains `bounded_real_runtime_score`, not full external benchmark-grade maturity: it is limited by `AMAI_EXTERNAL_MEMORY_REAL_LIMIT`, uses Amai baseline scoring, and still lacks official upstream scorer parity.
- Runtime metrics must show at least one retrieval-backed case after relaxed benchmark-query retry; fallback-only real predictions are not accepted as retrieval/runtime evidence.
- Runtime metrics must include `answer_source_boundary.boundary_version = external_memory_answer_source_boundary_v1`; bounded proof must require non-zero `retrieval_hit_cases`, but `retrieval_answer_cases > 0` is no longer a universal closure contract because some bounded slices truthfully complete through fallback scan while still materializing retrieval hits and local semantic evidence. `semantic_precision_maturity` stays `false` until retrieval-answer coverage and semantic relevance are separately validated.
- Runtime metrics must still include `retrieval_relevance_boundary.boundary_version = external_memory_retrieval_relevance_boundary_v1` and `gold_answer_relevance_boundary.boundary_version = external_memory_gold_answer_relevance_boundary_v1`, but bounded proof closure must no longer depend on their positive proxy counts as the primary evidence layer. These two boundaries remain legacy accounting only: `judge_kind=query_overlap_proxy` and `judge_kind=gold_answer_lexical_overlap` must stay visible as blocker-bearing secondary signals, not be silently promoted into semantic precision.
- Future-only requirement if external evaluation is explicitly re-authorized: a bounded real external-memory proof would also run `./scripts/proof_memory_external_local_semantic_retrieval_judge.sh` and validate its summary `boundary_version = external_memory_local_semantic_retrieval_judge_v2`. That local lane is the primary bounded semantic-evidence contour: it judges the ranked preview set against the benchmark question and, when a gold answer exists, against the benchmark answer through a legacy local model provider (deprecated; not used in the current workflow). The underlying lane historically validated the ranked-preview contract itself: empty cases, empty case-metrics, blank base URL or model, and case-metric bench/dataset mismatches fail closed before the live judge loop, while malformed ranked preview rows are surfaced as case-level blockers in `case_blocker_counts` instead of being silently treated as clean evidence. It must keep `official_upstream_provenance_eligible=false`, `official_upstream_scorer_parity=false`, `semantic_precision_maturity=false`, and blocker `ranked_retrieval_preview_set_only` visible because it is still a bounded local diagnostic lane, not full retrieval-distribution maturity or upstream parity.
- For bounded `memoryagentbench_accurate_retrieval`, runtime metrics must also include `structural_fact_relevance_boundary.boundary_version = external_memory_structural_fact_relevance_boundary_v1`; `judge_kind=anchored_fact_shape_proxy`, `proxy_applicable_cases > 0`, and `top_ranked_structural_fact_supported_cases <= proxy_applicable_cases` are required. This is a stronger bounded contract than raw query overlap because it checks whether the top-ranked snippet structurally expresses the asked fact shape, but it is explicitly limited to those structural fact question shapes. It does not redefine the benchmark name, does not prove generic retrieval accuracy outside that shape, still keeps `semantic_precision_maturity=false`, and must stay blocker-visible as `anchored_fact_shape_proxy_not_semantic_judgment`.
- For bounded `memoryagentbench_accurate_retrieval`, proof must also keep the human-visible winner preview aligned with the support verdict: when `retrieval_payload_top_ranked_gold_answer_supported=true` on the bounded winner, `retrieval_payload_top_ranked_preview` must surface the answer-bearing span rather than an arbitrary leading excerpt. This is an explainability contract only, not a semantic-maturity gate.
- Relaxed benchmark-query retry is recall recovery evidence only. Query-overlap and gold-answer lexical overlap relevance are bounded proxies only. Neither proves semantic precision, answer relevance or upstream scorer parity.
- `external-memory-score.evidence_boundary.boundary_version` must be version-pinned; semantic changes to the bounded score boundary require proof/runbook updates.
- `external-memory-score.evidence_boundary.maturity_blocking_reasons` must remain explicit while the scorer is baseline-only and full dataset/upstream parity lanes are absent.
- `external-memory-score.official_scorer_boundary.boundary_version` must be version-pinned as `external_memory_official_scorer_boundary_v1`; for LongMemEval it records the official upstream scorer contract (`evaluate_qa.py`, `print_qa_metrics.py`, `gpt-4o-2024-08-06`) while keeping `official_upstream_scorer_parity=false`.
- `external-memory-score.official_scorer_boundary.official_prompt_templates_embedded=false` is intentional for this slice: the boundary records input/output/model/metric contract only, not prompt-template parity.
- `external-memory-score.official_scorer_boundary.maturity_blocking_reasons` must keep `live_official_llm_judge_not_run`, `official_eval_log_not_materialized`, `official_upstream_metrics_not_materialized` and `official_prompt_templates_not_embedded` visible until the live official scorer lane is run and reconciled.
- `external-memory-official-judge.boundary_version` must be version-pinned as `external_memory_official_judge_execution_v1`; this lane embeds the upstream LongMemEval prompt templates and may write eval-results JSONL only when `--allow-live`, the official `gpt-4o-2024-08-06` model and the configured API key env are present. Its default proof must stay fail-closed without writing a synthetic live log.
- `./scripts/proof_memory_external_official_judge.sh` must cover no-live, missing-key and non-official-model blockers before this lane can be cited as materialized.
- `./scripts/proof_memory_external_official_judge_api_failure.sh` must cover local API-failure blockers for simulated HTTP 429, HTTP 5xx, HTTP 200 response-contract violations and connection-refused transport responses: summary status stays `blocked`, `official_judge_live_execution_failed` plus the classified failure are visible, eval-results JSONL is absent, and the configured dummy key value is not written to the summary, including hostile fake error bodies that echo the key.
- `./scripts/proof_memory_external_official_judge_live_bounded.sh` is the bounded live-operator guard: without the configured API key it must prove `official_judge_api_key_not_materialized` and no eval log; with the key it must materialize the bounded official eval log, verify provenance fields do not persist the key value, and run `external-memory-official-score` on that log.
- `./scripts/proof_memory_external_provider_diagnostic.sh` is the provider-path diagnostic guard for this gap: it must enumerate the provider catalog through `/models`, probe the current client model through `/responses`, and separately probe `/chat/completions` for both the provider model and the official LongMemEval judge model. It may prove `provider live` and `official judge incompatible` at the same time; that combination is diagnostic truth, not official scorer evidence.
- Deprecated historical artifact only: `./scripts/proof_memory_external_local_gemma_judge_live_balanced.sh` and its local judge output are retired, must not be run, and are not current readiness evidence.
- Deferred future-only artifact: `./scripts/proof_memory_external_local_semantic_retrieval_judge.sh` is not part of the active workflow; its old local judge dependency and artifacts are not used for current readiness.
- `external-memory-run` itself must not materialize a nested synthetic project from `state/external-benchmarks/runtime/**/repo`. Runtime corpus indexing for benchmark cases must stay inside the already bound caller project plus the requested namespace; creating a descendant alias project there is a fail-closed defect against the repo-root binding law.
- Missing-key/offline official judge summaries, including the default proof plus bounded and balanced live-operator summaries, must not contain `[REDACTED_OFFICIAL_JUDGE_API_KEY]`; the marker is allowed only in hostile echo-key or key-backed response redaction paths where a materialized key value was actually removed.
- This no-key/offline hygiene guard validates artifact cleanliness only. It does not prove live/API-dependent judge execution, upstream scorer parity, or benchmark-grade maturity.
- Key-backed live-operator proofs must also run the Rust `external-memory-secret-scan` verifier across every regular file in the proof output directory and fail closed on any configured API key value match. This check verifies absence of the secret value, not merely `api_key_value_persisted=false` metadata, and prevents unlisted intermediate artifacts from bypassing the guard.
- `./scripts/proof_memory_external_official_judge_live_balanced.sh` is the six-type bounded guard: it must select one raw `longmemeval_s_cleaned` record for each official question type, normalize through `external-memory-prepare --source-path`, run six Amai runtime predictions, and then enforce the same live/no-key official judge boundary. This is required before citing bounded live evidence as capable of a full official-score reconciliation.
- `external-memory-official-score.boundary_version` must be version-pinned as `external_memory_official_score_reconciliation_v1`; it reconciles upstream-style LongMemEval eval-results JSONL only and must not convert a synthetic or manually supplied log into a live scorer parity claim.
- `./scripts/proof_memory_external_official_score_reconcile.sh` must cover the reconciled path, missing eval-log path and invalid eval-log path before this lane can be cited as materialized.

Accepted evidence boundary для этого registry:
- `external-check` = source/tool preflight only;
- non-empty normalized cases + clean manifest = prep lane only;
- synthetic `external-memory-run/score` exact-match smoke = command-contract only;
- `external-memory-official-judge` default/offline proof = live-judge execution/log lane contract plus fail-closed blockers only; scorer parity still requires a real live run, reconciliation and full dataset runtime evidence;
- local official judge API-failure proof = deterministic fake-provider contract only; it must not be cited as live provider evidence or benchmark-grade maturity;
- bounded live official judge proof = operator lane for the current `longmemeval_s_cleaned` bounded artifacts only; no-key success is a secret-gate proof, while key-backed success remains bounded and does not close full dataset/upstream parity;
- balanced six-type live official judge proof = bounded official-question-type coverage and source-path normalization proof only; it avoids first-N sample type gaps but still does not prove distributional representativeness, full runtime, or upstream parity;
- legacy local Gemma judge artifacts are historical only and are not accepted as current proof or used in the product-readiness workflow;
- synthetic `external-memory-official-score` eval-log reconciliation = official log schema/metric contract only;
- bounded real `external-memory-run/score` proof = named dataset/limit runtime+baseline-score evidence plus answer-source accounting, with local semantic retrieval evidence judged through `external_memory_local_semantic_retrieval_judge_v2`; this is still bounded/local evidence, not full retrieval precision or benchmark maturity;
- empty `cases.jsonl`, `total=0` manifest, manual marker or stale `stage=running` status = no closure evidence;
- full maturity = real dataset predictions + real scored outputs + upstream scorer parity.

Current consensus record ids:
- `AMAI-AUDIT-EXTMEM-001`: internal stage closure split from external benchmark maturity;
- `AMAI-AUDIT-EXTMEM-002`: LoCoMo normalized-case prep verified, full maturity still open;
- `AMAI-AUDIT-EXTMEM-003`: AMA-Bench bounded prep/runtime/score evidence is materialized, but full dataset and benchmark-grade maturity remain open;
- `AMAI-AUDIT-EXTMEM-004`: runtime/score CLI is synthetic command-contract smoke until real benchmark runs exist.
- `AMAI-AUDIT-EXTMEM-005`: bounded, dataset-specific LongMemEval real runtime+baseline-score proof exists and bounded retrieval evidence now has a repo-owned local semantic judge lane; full-dataset maturity, full retrieval-distribution precision and upstream parity still stay open.

#### LongMemEval

Ссылки:
- GitHub: https://github.com/xiaowu0162/LongMemEval
- arXiv: https://arxiv.org/abs/2410.10813
- Project page: https://xiaowu0162.github.io/long-mem-eval/

Покрытие:
- information extraction
- multi-session reasoning
- temporal reasoning
- knowledge updates
- abstention

#### AMA-Bench (Agent Memory with Any length)

Ссылки:
- arXiv: https://arxiv.org/abs/2602.22769
- Dataset (HF): https://huggingface.co/datasets/AMA-bench/AMA-bench
- Leaderboard (HF Space): https://huggingface.co/spaces/AMA-bench/AMA-bench-Leaderboard

TODO:
- GitHub репозиторий (не найден в публичных источниках)
- Official project page (если есть отдельная)

Покрытие:
- long-horizon agent memory
- causality / objective information
- agent trajectories + tool/action streams

#### MemoryAgentBench

Ссылки:
- GitHub: https://github.com/HUST-AI-HYZ/MemoryAgentBench
- arXiv: https://arxiv.org/abs/2507.05257
- OpenReview: https://openreview.net/pdf?id=ZgQ0t3zYTQ

Покрытие:
- accurate retrieval
- test-time learning
- long-range understanding
- conflict resolution

#### LoCoMo

Ссылки:
- GitHub (data/code): https://github.com/snap-research/locomo
- arXiv: https://arxiv.org/abs/2402.17753

Покрытие:
- very long-term conversational memory
- temporal/causal dynamics across multi-session dialogs

## Где лежат механизмы проверки и что они значат

Агент не должен угадывать назначение инструмента по одному имени.

Ниже короткая карта:

### `scripts/proof_*.sh`

Где лежат:
- каталог `scripts/`

Что это:
- готовые product-proof сценарии;
- обычно проверяют один конкретный contour end-to-end;
- подходят как основной быстрый этапный proof.

Когда использовать:
- если этап уже имеет свой `proof_*.sh`;
- если нужно быстро проверить реальное пользовательское поведение, а не только unit-level кусок;
- если stage gate уже ожидает этот contour.

### `cargo run -- verify ...`

Где лежат:
- Rust CLI `amai`

Что это:
- более канонический verification/eval слой;
- measured проверки, матрицы и benchmark-контуры.

Когда использовать:
- если этап привязан к `verify continuity`, `verify accuracy`, `verify load`, `verify mcp-matrix`, `verify memory-matrix`, `verify token-benchmark` и похожим поверхностям;
- если нужен не только smoke proof, но и machine-readable verdict.

### `cargo run -- observe ...`

Где лежат:
- Rust CLI `amai`

Что это:
- live observability и debug surface;
- помогает понять текущее состояние runtime и причины решений.

Когда использовать:
- если надо понять не только `сломано/не сломано`, а что именно сейчас происходит;
- если нужен debug snapshot, SLA-check или explainability-layer.

### `scripts/continuity_*.sh`

Где лежат:
- каталог `scripts/`

Что это:
- специальные continuity/reconcile/debug инструменты;
- позволяют поднять startup, restore, answer, handoff и startup-state отдельно от всего остального.

Когда использовать:
- если этап затрагивает continuity, restore, chat transition, ExecCtl или startup contract;
- если нужно воспроизвести continuity contour руками и увидеть честный payload.

### `scripts/client_budget_*.sh`

Где лежат:
- каталог `scripts/`

Что это:
- отдельный debug/control слой для KPI, reply gate, compact mode, same-thread pressure и root-cause анализа.

Когда использовать:
- если работа касается `Burn guard`, token cards, compact chat, reply gate или same-thread pressure.

### `scripts/status.sh`

Где лежит:
- каталог `scripts/`

Что это:
- самый короткий health-check stack/runtime состояния.

Когда использовать:
- почти всегда перед серьёзной проверкой;
- когда нужно быстро понять, жив ли стек и в каком он состоянии.

### `scripts/maintainability_gate.sh`

Где лежит:
- каталог `scripts/`

Что это:
- machine-readable binding внешнего maintainability/supportability/evolvability/anti-hardcoding стандарта к проекту `Amai`;
- быстрый fail-closed checklist для значимых изменений.

Когда использовать:
- перед stage-based реализацией;
- перед заметным refactor critical zone;
- если изменение трогает truth/policy/contracts/schema/recovery/observability;
- если есть риск нового hidden hardcode.

### `scripts/maintainability_stage_close_guard.sh`

Где лежит:
- каталог `scripts/`

Что это:
- machine-readable closure guard для checkbox значимого этапа;
- проверяет, что есть свежий maintainability gate trace;
- fail-closed, если после gate-run изменился `HEAD` или worktree fingerprint.

Когда использовать:
- прямо перед тем, как ставить checkbox значимого этапа;
- когда change set после последнего `maintainability_gate.sh` ещё менялся;
- когда нужно доказать, что checkbox ставится не по памяти агента, а по свежему gate-trace.

### `scripts/implementation_status_sync_guard.sh`

Где лежит:
- каталог `scripts/`

Что это:
- machine-readable sync guard для значимого обновления `docs/IMPLEMENTATION_STATUS.md`;
- проверяет, что текущий hash `docs/IMPLEMENTATION_STATUS.md` уже captured в свежем maintainability gate trace;
- fail-closed, если статус-документ менялся после gate-run или если после gate-run изменились `HEAD` и worktree fingerprint.

Когда использовать:
- после значимого обновления `docs/IMPLEMENTATION_STATUS.md`;
- перед тем как считать status snapshot честно обновлённым;
- когда нужно доказать, что status не менялся отдельно от свежего gate-trace.

### `scripts/agent_preflight.sh`

Где лежит:
- каталог `scripts/`

Что это:
- machine-readable входной gate для любого агента;
- собирает свежий JSON-срез:
  - какие документы обязательны;
  - какой этап сейчас активен;
  - что уже закрыто;
  - какой этап следующий;
  - какие ready-made механизмы уже подходят следующему этапу.

Когда использовать:
- до stage-based работы;
- когда агент не должен вычислять статус проекта по косвенным признакам;
- когда нужно fail-closed проверить, что onboarding corpus не разъехался.

## Как агент понимает, что брать для своего этапа

Простое правило выбора такое:

1. Сначала смотреть текущий этап в `IMPLEMENTATION_STATUS.md`.
2. Потом открыть этот этап в данном документе.
3. Если там уже перечислен готовый `proof_*.sh` или `verify ...`, брать его первым.
4. Если для этапа перечислены и `proof`, и `verify`:
   - `proof` использовать как быстрый product path;
   - `verify` использовать как более строгий measured verdict.
5. `observe ...` и debug scripts использовать не вместо proof, а чтобы понять причину проблемы.
6. `continuity_*` и `client_budget_*` брать тогда, когда этап касается именно этих контуров.

Итог:
- `proof` отвечает на вопрос `контур реально работает?`
- `verify` отвечает на вопрос `контур проходит измеряемую проверку?`
- `observe/debug/reconcile` отвечают на вопрос `почему он ведёт себя именно так?`

## Team consensus protocol для docs-vs-code audit

Если задача требует проверить, что документация глубоко соответствует реализации, один агент не имеет права закрывать finding только своим впечатлением.

Для каждого найденного недостатка нужен consensus record:
- `claim_owner`: фиксирует исходный doc claim, путь, строку/heading и точную формулировку статуса;
- `implementation_verifier`: указывает code/schema/runtime surface, который должен реализовывать claim;
- `proof_owner`: указывает proof/verify/dashboard/raw lane и свежесть результата;
- `consensus_verdict`: одно из `verified_working`, `internal_closed_proof_refresh_required`, `partial`, `not_materialized`, `failing`, `stale_doc_claim`;
- `required_doc_action`: `keep`, `downgrade`, `remove_checkbox`, `add_gap`, `move_to_roadmap`, `split_internal_vs_external_maturity`;
- `required_implementation_action`: exact next implementation/proof step, если claim не подтверждён.

Правило принятия:
- если verifier и proof_owner не могут показать реализацию и свежий proof, claim нельзя оставлять как `работает / green / доказано`;
- если code surface есть, но proof устарел или не покрывает negative path, status = `internal_closed_proof_refresh_required`;
- если proof показывает failing path, status = `failing`, checkbox снимается, а docs обязаны описать root-cause и recovery plan;
- если claim относится только к design/roadmap, он должен жить в roadmap как `planned / required`, а не в baseline/status как `materialized`;
- если claim покрыт внутренним harness, но не внешним benchmark registry, он должен явно разделять `internal-stage-closed` и `external-benchmark-maturity-not-proven`.

Этот protocol обязателен для:
- audit work по `IMPLEMENTATION_STATUS.md`;
- любого снятия или постановки stage checkbox;
- claims про `closed`, `green`, `materialized`, `real works`, `verified`, `production-visible`;
- claims, которые surfaced в README, MCP summaries, dashboard или startup/preflight machine-readable artifacts.

## Базовые механизмы для любого этапа

Это нужно почти всегда, независимо от стадии.

### Базовый health-check

- `./scripts/status.sh`
- `cargo run -- observe snapshot`
- `cargo run -- observe sla-check`

### Базовый continuity/debug

Если работа касается continuity, restore, ExecCtl, startup или chat-transition:
- `./scripts/continuity_startup.sh --repo-root "$(pwd)" --namespace continuity --json`
- `./scripts/continuity_startup_state.sh --repo-root "$(pwd)" --json`
- `./scripts/continuity_restore.sh`
- `./scripts/continuity_handoff.sh`

### Базовый budget/debug

Если работа касается KPI, chat pressure, compact mode, reply gate или token cards:
- `./scripts/client_budget_gate.sh`
- `./scripts/client_budget_root_cause.sh`
- `./scripts/client_budget_system_markers.sh`

### Базовый observability/debug

Если нужно понять, почему система решила именно так:
- `./scripts/proof_observability.sh`
- `./scripts/proof_context_decision_trace.sh`
- `./scripts/proof_working_state_decision_trace.sh`

## Этап 0. Общая модель memory fabric

Смысл этапа:
- согласовать документы;
- развести current-state и target-state;
- зафиксировать канонический порядок.

### Чем проверять

Это docs-first этап.

Для него нужны:
- cross-doc review;
- ручная проверка ссылок и терминов;
- `./scripts/repo_hygiene_guard.sh --json`
- continuity handoff после правок.

### Чем дебажить

- `git diff`
- ручная сверка `AGENTS / README / ARCHITECTURE / OPERATIONS / ROADMAP / STATUS`

### Когда этап можно закрыть

Только когда:
- документы перестали спорить друг с другом;
- появился единый onboarding path;
- current-state и target-state разведены явно.

## Этап 1. Scope и identity control plane

Смысл этапа:
- materialize-ить `workspace / project / project_link / scope_type / права / import flow`.

### Чем проверять

Главные proof:
- `./scripts/scope_identity_surface_guard.sh --json`
- `./scripts/proof_scope_identity_control_plane.sh`
- `./scripts/proof_project_registration_canonicalization.sh`
- `./scripts/proof_project_relocation_contour.sh`
- `./scripts/proof_hostile.sh`
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_accuracy.sh`
- `./scripts/proof_performance.sh`
- `./scripts/proof_cold_benchmark_self_contained.sh` (internal self-contained contour)
- optional legacy sibling-repository cold proof only if its repo root is configured and present
- canonical remote-repository-pool cold benchmark deferred until product readiness and explicit authorization
- `./scripts/proof_load.sh`
- `./scripts/proof_memory_task_matrix.sh` (internal Qdrant/retrieval regression)

External adapter/environment proofs are deferred until product readiness.

### Чем дебажить

- `./scripts/status.sh`
- `cargo run -- project ...`
- `cargo run -- namespace ...`
- `cargo run -- relation ...`
- `cargo run -- observe snapshot`
- `curl -sf <observe_base_url>/api/dashboard`

### Что особенно смотреть

- unrelated projects действительно изолированы;
- illegal import fail-closed;
- project relocation не ломает identity;
- права не дают тихого permissive fallback.
- accuracy/isolation contour не просел после изменений scope/visibility;
- retrieval performance contour не просел после изменений scope/visibility.
- cold micro contour и full end-to-end cold contour оба должны быть проверены; нельзя закрывать этап по одному из них.
- hot-load contour не просел после изменений scope/visibility и relation graph.
- если `proof_memory_task_matrix.sh` красный только по latency, а correctness остаётся `1.0 / 1.0`, этап всё равно нельзя закрывать: сначала нужен root-cause и восстановление speed baseline.
- если `proof_performance.sh` или другой stage-close benchmark шёл на урезанных `warmup/iterations`, этап всё равно нельзя закрывать: сначала нужен полный режим не ниже publish-требований dashboard/SLA.
- если benchmark contour уже публикуется на dashboard, stage-close без проверки соответствующей dashboard-card/snapshot запрещён.
- для cold-path это значит проверять три вещи вместе:
- для reproducibility / clean-machine story это значит проверять четыре вещи вместе:
  - `retrieval_benchmark_cold` через `./scripts/proof_performance.sh`;
  - repo-local self-contained cold contour через `./scripts/proof_cold_benchmark_self_contained.sh`;
  - optional legacy full-cold contour only if its sibling repository is available in the isolated contour;
  - remote-repository-pool canonical cold contour and dashboard promotion are deferred until product readiness and explicit owner authorization.
- если touched surface включает vector/Qdrant lane, нельзя пропускать внутренние retrieval accuracy/scope/isolation/performance proofs;
- external adapter, dataset download and `VectorDBBench / QdrantLocal` harvest are deferred until product readiness and do not block a pre-release stage.

## Этап 2. Typed memory envelope + provenance

Смысл этапа:
- сделать единый durable contract для memory objects;
- прикрутить source links, trust state и temporal truth.

### Чем проверять

Главные proof:
- `./scripts/typed_memory_envelope_guard.sh --json`
- `./scripts/proof_typed_memory_envelope_contract.sh`
- `./scripts/proof_context_decision_trace.sh`
- `./scripts/proof_working_state_decision_trace.sh`
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_observability.sh`

### Чем дебажить

- `./scripts/proof_stage2_setup.sh`
- `cargo run -- observe snapshot`
- `cargo run -- observe sla-check`
- explainability traces из decision/provenance paths

### Что особенно смотреть

- summary не становится truth без evidence;
- provenance поля не пустые;
- `memory_envelopes` view остаётся canonical typed contract, а не случайным projection drift;
- `retrieval_traces` materialize `candidate_summary / rerank_summary / evidence_sufficiency / final_decision`, а не остаются пустой schema-заготовкой;
- `decision_trace` честно показывает `evidence_ladder` и `cheapest_sufficient_layer`, а не только flat hit-list;
- read path materialize-ит literal pipeline stages `intent_classifier / scope_resolver / candidate_generation / rerank_legality_relevance / escalate_if_needed / abstain_if_insufficient`;
- provenance details materialize-ят explicit `write_pipeline`, а не только набор полей без operational trace;
- `verified_write_back` не materialize-ится без verified trust/evidence и явного escalation trail к raw/artifact/log/temporal source;
- `observed_at / recorded_at / valid_from / valid_to` не теряются;
- conflict path не превращается в silent overwrite.

## Этап 3. Commitment / task graph

Смысл этапа:
- перевести task-memory из tree-first остатка в честный graph-first operational layer.

### Чем проверять

Главные proof:
- `./scripts/proof_execctl_pending_return.sh`
- `./scripts/proof_execctl_restore_stress.sh`
- `./scripts/proof_execctl_resolved_task_ids.sh`
- `./scripts/proof_execctl_resolved_task_identity.sh`
- `./scripts/proof_commitment_task_graph_integrity.sh`
- `./scripts/proof_graph_first_startup_restore_projection.sh`
- `./scripts/proof_continuity_threadless_handoff_fail_closed.sh`
- companion continuity ownership/startup bundle:
  - `cargo test --quiet startup_refresh_does_not_rebind_without_live_thread_binding`
  - `cargo test --quiet startup_refresh_does_not_rebind_threadless_lease_to_foreign_thread`
  - `cargo test --quiet startup_refresh_reloads_live_source_event_after_scope_lock_wait`
  - `cargo test --quiet guard_maintenance_does_not_rebind_without_live_thread_binding`
  - `cargo test --quiet guard_maintenance_does_not_rebind_threadless_lease_to_foreign_thread`
  - `cargo test --quiet guard_maintenance_reloads_live_owner_after_scope_lock_wait`
  - `cargo test --quiet restore_context_thread_id_hint_accepts_fresh_lease_bound_restore`
  - `cargo test --quiet restore_context_thread_id_hint_rejects_unbound_restore_thread_id`
  - `./scripts/proof_startup_runtime_state_fail_closed.sh`
  - `./scripts/proof_continuity_reconcile_reconnect_hostile.sh`
  - `./scripts/proof_mcp_continuity_startup_stale_success_reconcile.sh`

### Чем дебажить

- `./scripts/continuity_startup.sh --repo-root "$(pwd)" --namespace continuity --json`
- `./scripts/continuity_startup_state.sh --repo-root "$(pwd)" --json`
- `cargo run -- observe snapshot`

### Что особенно смотреть

- pending return не теряется;
- resolved tasks не путаются по identity;
- graph edges не ломают resume obligations;
- lease/task truth не живёт только в одном restore-window.
- bounded graph-first startup/restore projection не имеет права подменять truth/control surface:
  - projection остаётся `truth_claim=false`;
  - при legacy `historical + hot` population или truncated SQL records preview
    (`sql_nodes_total > records_preview_count`) startup обязан уходить в
    `fallback_to_execctl_ledger`;
  - `validation.warnings.projection_preview_limited = true` само по себе не равно blocking-fallback:
    оно может означать только то, что compact preview по open/paused/closed/archive bucket был
    ужат, хотя полный SQL набор для control invariant уже дочитан и validated;
  - если validated path уже исключил deprecated/quarantined legacy debt из projection truth-lane,
    startup-facing `project_task_tree_summary` / `project_task_ledger_summary` должны честно
    surface-ить `excluded_legacy(...)`, чтобы оператор не искал этот объём только через raw
    validation JSON или ad hoc SQL;
  - live startup обязан surface-ить причину через `task_graph_projection_validation`, а не quietly
    продолжать как будто graph projection validated truth.
- threadless/shared lease не имеет права silently переходить к foreign thread:
  - foreign `continuity handoff` обязан fail-closed блокироваться;
  - foreign `continuity startup` не имеет права ребиндить такой lease;
  - background guard/read-only contour не имеет права quietly подменять `owner_thread_id`
    по stale restore hint.
- continuity ownership не имеет права зависеть от read-then-write окна:
  - `continuity handoff`, `continuity startup` и background guard обязаны сериализоваться одним
    advisory-lock contour по `(namespace_id, agent_scope)`;
  - stale restore не имеет права после ожидания этого lock contour перезаписывать уже сменившийся
    `source_event_id` или нового live owner;
  - current-session budget guard не имеет права брать raw `working_state_restore.thread_id` как
    trustable shortcut вне fresh lease-bound validation.
- task graph не плодит дубли по `task_key`;
- `resumed/reopened` materialize-ятся обратно в текущий `task_node`, а не остаются только в event-log;
- `memory_link_decision` не остаётся только explainability-table:
  - `continue / child / new` должны давать честный graph-effect на `task_node/task_event`;
  - `abstain / escalate / pending_link_proposal` не должны теряться между decision-table и task-graph;
  - `pending_link_proposal` через `memory_link_decision` обязан оставлять `evidence_request` с `pending_link_ttl_epoch_ms` и `additional_evidence_request`;
- `pending_link_proposal` при low-confidence routing должен оставлять `evidence_request` на task-graph слое, а не висеть только отдельной truth-записью;
- `open / closed / archived` читаются честно на current-state слое.
- For the active Graph-first Restore Authority extension (not a Stage 3 checkbox re-open):
  - ami.task_node_edges must enforce same workspace/project/namespace endpoints at the database layer;
  - ami.task_node_edge_events must be append-only and lifecycle changes must update edge state + append audit in one statement;
  - dependency edge kinds (depends_on, blocks, continues) must reject directed cycles at the database boundary, including concurrent writers;
  - bounded startup/restore projection must account for its synthetic root separately, preserve actual visible parent/pending-return edges, avoid dangling preview edges, and expose edge-preview truncation;
  - projection remains truth_claim=false and ExecCtl remains authoritative until an explicit promotion gate proves control-invariant parity, full edge/node coverage, hostile scope isolation, concurrency safety, and speed/accuracy non-regression;
  - the bounded CLI traversal surface (memory traverse-task-node-dependencies) must enforce exact-scope roots, explicit depth/node/edge budgets, no dangling returned edges, and truthful truncation/omitted-edge lower bounds;
  - evidence nodes for memory_item, memory_provenance, code_document and code_symbol must bind to the canonical source revision and exact workspace/project/namespace scope; source mutation must produce stale/missing/expired/quarantined state rather than silently retarget a reference;
  - task_evidence_edges must store the captured source revision, enforce composite task/evidence scope FKs, serialize concurrent source writes via row locks, reject stale links, expose stale links for inspection but omit them from current-only reads, and append lifecycle/stale-detection audit events idempotently;
  - adversarial evidence proof must mutate memory and indexed code revisions, reject cross-namespace references, prove append-only audit behavior, and hold a source update open while a competing link blocks and then fails closed after the new revision commits;
  - current required proofs: scripts/test_isolated.sh --bin amai task_node_edge -- --nocapture, scripts/test_isolated.sh --bin amai evidence_graph -- --nocapture, scripts/proof_isolated.sh ./scripts/proof_graph_first_startup_restore_projection.sh, full scripts/test_isolated.sh, cargo check --all-targets, cargo fmt --all --check, and git diff --check.

### Code indexing and revision-safe publication

This subsection tightens acceptance for the existing graph-first/evidence workline. It is not a second indexing roadmap, a second scheduler, or a new source-revision authority. PostgreSQL code documents plus `ami.evidence_nodes`, `ami.evidence_nodes_currentness`, and `ami.task_evidence_edges` remain canonical; Qdrant and edge caches remain derived projections. These are acceptance requirements, not claims that the current implementation already satisfies them.

- **One source revision per analysis.** The inventory/checkpoint must retain the expected canonical relative path, size and content hash for each source revision. Analysis and chunk generation must use bytes matching that identity. If the file changes, disappears, becomes a symlink escape, or leaves the admitted scope between inventory and publication, retry within a bounded policy or defer/quarantine that candidate; never publish analysis under a hash for different bytes. Full-reconcile deletion/cleanup is permitted only after a complete successful inventory and drained applicable queue/cursor.
- **Path containment and exact scope.** Explicit path lists, including `--paths-file`, must reject traversal and symlink escapes and must prove that both the canonical project root and each target resolve within the admitted root. Absolute paths are acceptable only when their canonical targets remain within that root. Apply exact workspace/project/namespace admission at indexing, persistence, vector lookup and hydration boundaries.
- **Chunk bounds and source spans.** Enforce hard per-chunk byte and model-token limits in Amai itself; backend batch hints alone are not a bound. Giant single-line files must not bypass the limits. Tests must cover Unicode, CRLF, empty files, invalid syntax, huge JSON and nested JSON, large supported-language files, and oversized lines. Start/end spans must refer to the original source bytes; where chunk text is normalized, the mapping to original spans must be explicit and tested rather than implying that normalized text offsets are source offsets.
- **Honest structural coverage.** For each eligible file, record the actual analysis mode and a reason-coded fallback/degradation state. Exceeding the tree-sitter size/time budget must not silently look like full structural indexing when structure/import/export/call/symbol data is absent. Report file-weighted and byte-weighted structure coverage and expose the bytes/files affected by fallback or unsupported syntax; a file-count ratio alone is not a sufficient coverage claim.
- **Bounded embedding work.** Keep model initialization out of repeated per-file hot paths where the worker lifecycle permits it. Bound embedding batches by explicit Amai-side chunk/byte/token budgets and apply backpressure between parsing, embedding and persistence. Record cold and warm model-init cost separately from embedding throughput and peak memory. Set throughput/RSS targets only after an authorized reproducible baseline; do not guess target numbers.
- **Scope-preserving semantic hydration.** Preserve the originating project/namespace/visibility scope for each Qdrant candidate through result flattening. SQL hydration must validate both the point ID and the exact admitted scope/source revision, not hydrate by UUID alone. Duplicate point IDs that resolve ambiguously across scopes must be surfaced or rejected fail-closed, never silently overwritten by last-write-wins map insertion. Include cross-project and cross-namespace negative controls.
- **Recoverable cross-store publication.** A failed candidate generation must not displace the last known-good searchable revision. Stage candidate vector/document state, persist canonical PostgreSQL rows and immutable evidence coherently, and switch the active revision only after all required postconditions are verified. Exercise interruption/failure at each write boundary, replay idempotency and cleanup failure. If compensation cannot be proven successful, preserve the prior active revision and write a durable diagnostic/incident instead of reporting a green index state.
- **Cache and cleanup consistency.** SQLite document rows, FTS rows and sidecar state must have one recoverable generation/commit contract. Cache identity and fallback lookup must include exact namespace/scope; a stale sidecar may not override newer canonical state. Do not evict cache state before authoritative PostgreSQL cleanup unless the prior cache generation can be restored on failure. Test stale-sidecar, duplicate-key and namespace-negative cases.
- **Safe semantic evolution / dependency upgrades.** An unchanged source SHA does not prove an unchanged index. The code-index snapshot, durable queue manifest/cursor, PostgreSQL generation ownership, Qdrant payload and semantic reader must bind to one deterministic pipeline fingerprint covering the curated semantic dependencies (parser engine + exact grammar set, extraction/chunking/normalization, tokenizer library + tokenizer artifacts, embedding model commit + ONNX/tokenizer file hashes + pooling/pre/postprocessing/max length, vector dimension/metric/payload contract and relevant schema/build identity). Do not hash all of Cargo.lock into every file identity: classify runtime-only vs semantic vs persisted/wire changes and include only the relevant exact dependency/vendor-source digests. For each dependency update inspect the exact upstream release/advisory and the exact locked/vendored source; semver/changelog/compile success alone are not compatibility proof.
- **Model artifact provenance.** No production reader may resolve a mutable main/latest or trust a model alias as an immutable identity. Pin repo ID + immutable commit/revision + SHA-256 of every ONNX, external-initializer, tokenizer/config/special-token file; verify before load and preserve content-addressed artifacts. The cache key/session and persisted index provenance must include artifact identity, not just model alias and thread count. Preserve the current Amai Resource Governor/CodeEmbedderSlot thread/provider/memory/cancellation contract when replacing FastEmbed's built-in loader; a user-defined loader that silently selects all visible CPUs is not compatible.
- **Generation-aware migrations.** Parser/grammar, chunker/tokenizer, embedding weights/preprocessing, vector dimension/metric and semantic payload changes require a new index generation. Existing code_documents(namespace_id, relative_path) uniqueness and destructive chunk replacement are single-generation assumptions; do not try to build a candidate generation by replacing the old rows in-place. Design additive generation/ownership/active-pointer storage and immutable physical Qdrant candidate collection (the current code collection has one unnamed vector), or a separately audited named-vector architecture. The PostgreSQL active-generation registry remains canonical truth. A Qdrant alias swap is atomic only within Qdrant, not a PostgreSQL+Qdrant distributed transaction; persist and replay a cross-store transition/fencing state.
- **Reader and rollback freshness.** Query model/tokenizer/preprocessing, vector collection/name, dimension/metric and payload generation must be selected from the same canonical active-generation record. Dimension checks alone do not catch two different 768-dimensional embedding spaces. Retain old generation/artifacts for rollback, but do not assume a retained old vector set stays current: while sources continue changing, dual-write it, replay durable source-change events after a watermark, or catch it up from a complete new source snapshot before rollback. Cutback requires proven freshness, parity and query/model compatibility; otherwise use a forward fix. Full candidate promotion must prove all registered scopes are represented; unavailable roots or retained legacy points cannot be silently omitted.
- **Safe-evolution acceptance matrix.** Before semantic update: backup/restore rehearsal, compatibility matrix for old/new app × schema × generation, worker drain/fencing, bounded resumable backfill plus source catch-up, exact PG↔Qdrant ownership parity, ACL/RLS, semantic golden set and retrieval quality, resource/queue/latency non-regression. Inject failures after schema expand, partial Qdrant write, PG commit, active-pointer switch, alias projection, catch-up and retirement; verify interruption/resume/idempotency and old/new reader/writer behavior. Unknown legacy provenance, artifact digest mismatch, incompatible model/query generation, incomplete scopes, out-of-budget pressure or stale rollback state fail closed.
- **Honest worker health.** Supervise the actual indexing worker/task handle, heartbeat age, durable cursor/generation movement and successful publication progress. A live parent heartbeat or process alone must not report a dead/stalled child as healthy. Recovery must resume the same durable source generation, remain idempotent, and verify PostgreSQL/Qdrant agreement plus a query canary before declaring the index healthy.
- **Proof boundary.** Add these cases to the existing isolated Rust retrieval/vector/evidence regression bundle when the corresponding test execution is authorized by the canonical proof policy. Do not create a parallel proof registry or claim acceptance from static source review alone; no stage or gate closes until the applicable full bundle and negative controls pass.


## Этап 3A. Ранний procedural seed contour

Смысл этапа:
- завести первые `candidate skill` и `shadow mode`, но не выпускать их как зрелую shared truth.

### Чем проверять

Уже materialized:
- `./scripts/proof_procedural_seed.sh`
- `./scripts/proof_procedural_shadow_review.sh`
- `./scripts/proof_restore_execution_card.sh`
- `./scripts/proof_shared_promotion_by_approval.sh`
- `./scripts/review_procedural_shadow_mode.sh`

Но:
- этап всё ещё нельзя честно закрыть без shadow-mode review и stage-close non-regression bundle.

Companion minimum:
- `./scripts/proof_observability.sh`
- evaluator/debug traces (`amai skill review --skill-card-id ...`)
- manual restore review (`amai continuity restore --project ... --namespace ... --json`)
- manual shadow-mode review (`./scripts/review_procedural_shadow_mode.sh amai continuity`)

### Чем дебажить

- traces по skill extraction;
- evaluator verdict logs;
- continuity handoff с явным evidence gap.

### Что особенно смотреть

- skill не промотится сразу в verified/shared;
- shadow mode ничего не ломает в live execution;
- плохой candidate skill не проходит как improvement.
- если procedural memory уже materialized, restore поднимает компактную `execution card`, а не сырую длинную заметку.

## Этап 4. Workspace restore pack

Смысл этапа:
- заменить слишком узкий task-centric restore на полноценный рабочий пакет.

### Чем проверять

Главные proof:
- `./scripts/proof_art_continuity_startup.sh`
- `./scripts/proof_art_continuity_restore.sh`
- `./scripts/proof_workspace_restore_pack_acceptance.sh`
- `./scripts/proof_workspace_restore_pack_hardening.sh`
- `./scripts/proof_token_continuity_restore_observed.sh`
- `cargo run --quiet -- verify continuity --project art --namespace continuity`

### Чем дебажить

- `./scripts/continuity_startup.sh --repo-root "$(pwd)" --namespace continuity --json`
- `./scripts/continuity_startup_state.sh --repo-root "$(pwd)" --json`
- `./scripts/continuity_restore.sh`

### Что особенно смотреть

- в restore есть не только задачи;
- `blocked/waiting` не остаются пустой декларацией:
  - должен быть отдельный acceptance-proof, где этот bucket непустой и честно surfaced;
- startup и restore не расходятся;
- следующий чат поднимает полезный рабочий пакет, а не пустой summary.
- если procedural memory materialized:
  - `workspace_restore_pack` обязан surface-ить именно `compact execution card`, а не сырой procedural архив.
- stale replay, poisoned evidence span и mismatched/missing source snapshot должны падать fail-closed, а malformed restore surface не должен silently превращаться в ложную рабочую картину.

## Этап 5. Semantic + temporal memory strengthening

Смысл этапа:
- усилить factual/temporal retrieval, exact lookup и historical truth.

### Чем проверять

Главные proof:
- `./scripts/proof_semantic_temporal_memory.sh`
- `./scripts/proof_semantic_temporal_manual_acceptance.sh`
- `./scripts/proof_accuracy.sh`
- `./scripts/proof_text_compare.sh`
- `./scripts/proof_text_compare_real_projects.sh`
- `cargo run --release -- verify accuracy ...`

### Чем дебажить

- `./scripts/proof_context_decision_trace.sh`
- `./scripts/proof_working_state_decision_trace.sh`
- retrieval debug через `observe snapshot`

### Что особенно смотреть

- temporal fail-closed не превращается в гадание;
- lexical/exact retrieval не вытесняется embeddings;
- related-project path не ломает project boundaries.
- `knowledge update` действительно supersede-ит старый current fact при смене факта, а не оставляет два current-state знания рядом;
- exact-time slice поднимает исторически валидный факт, а latest-state path не подмешивает его назад.
- generic factual NL query без искусственного lexical anchor всё ещё поднимает semantic fact и не тащит future-only формулировку назад в старый time-slice;
- `verify_context_pack` не переиспользует stale fast-cache после relation/access-policy change.
- `retracted` truth-state закрывает temporal window на write-path и перестаёт быть видимым и в latest path, и в future slice после момента retract.
- latest factual retrieval не отдаёт `conflicted/disputed` claim выше `current+verified` факта только потому, что conflicted card новее или текстово длиннее.

## Этап 6. Multi-agent shared/private memory

Смысл этапа:
- materialize-ить shared/private memory без утечек и без тихой путаницы между агентами.

### Чем проверять

Главные proof:
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_mcp_task_matrix.sh`
- `./scripts/proof_hostile.sh`
- `./scripts/proof_load.sh`
- `./scripts/proof_shared_private_memory_hardening.sh`
- `./scripts/proof_shared_private_memory_manual_acceptance.sh`
- `./scripts/proof_continuity_same_thread_same_scope_competing_handoff_fail_closed.sh`

### Чем дебажить

- `cargo run -- observe snapshot`
- `./scripts/status.sh`
- isolate/relation/project debug surfaces

### Что особенно смотреть

- shared memory не ломает private boundaries;
- unrelated scopes не читают друг друга;
- concurrent load не портит truth;
- multi-agent isolation сохраняется под stress.
- same-thread same-scope competing handoff не должен молча steal-ить active line; если это реальный main-line redirect, нужен explicit promotion contract, иначе нужен distinct `AMAI_AGENT_SCOPE`.
- `org_global` не живёт на implicit fallback: transfer policy обязателен, binding остаётся same-workspace only, а duplicate `shared_asset.code` в соседнем workspace не должен менять target binding contour.
- borrowed import path не может выдавать себя за local truth: до verified local copy он обязан оставаться `visibility_scope = imported` и `proposed/unverified`.

## Этап 7. Compare + benchmark plane

Смысл этапа:
- честно мерить `с Amai / без Amai` и materialize-ить benchmark surface.

### Чем проверять

Главные proof:
- `./scripts/proof_token_benchmark.sh`
- `./scripts/proof_token_benchmark_suite.sh`
- `./scripts/proof_token_live_turn_savings_matrix.sh`
- `./scripts/proof_token_art_live_turn_savings.sh`
- `./scripts/proof_benchmark_matrix.sh`
- `./scripts/proof_procedural_benchmark.sh`

### Чем дебажить

- `./scripts/client_budget_root_cause.sh`
- `./scripts/client_budget_system_markers.sh`
- `cargo run -- observe snapshot`

### Что особенно смотреть

- live lane не загрязняется proof/verify;
- exact pair действительно честный;
- benchmark и online не смешиваются;
- current-session и rolling-window не врут.
- procedural benchmark живёт как first-class compare contour, а не как текстовая ссылка на будущую идею;
- procedural benchmark не подменяет stage-local architectural proof:
  - он обязан собирать reuse/suppression/uplift/evaluator метрики поверх уже существующих truth-layer proofs;
- benchmark catalog явно surface-ит `Навыки и память действий` с отдельным entrypoint и explain surface.
- если `without Amai` procedural line ещё не materialized, compare-plane обязан fail-closed surface-ить partial benchmark-state и `not_materialized` line summary вместо guessed second line.
- после materialization `without_amai_but_measuring` надо отдельно проверить dual-line payload:
  - `benchmark_without_amai_series` non-empty;
  - `benchmark_line_summaries.without_amai_but_measuring.state = materialized`;
  - dashboard-card больше не висит в `waiting`.
- richer compare reporting теперь обязан поднимать persisted history отдельно от latest snapshot:
  - `procedural_benchmark_history.history_rows`;
  - `with_amai_pass_percent_series`;
  - `without_amai_pass_percent_series`.

## Этап 8. Procedural memory

Смысл этапа:
- довести skill memory до полноценного durable/evaluated/shared слоя.

### Чем проверять

Текущий честный статус:
- dedicated full-stage harness уже materialized на compare-plane как `./scripts/proof_procedural_benchmark.sh`;
- richer scored reporting и persisted benchmark history тоже уже materialized:
  - `observe snapshot` поднимает `procedural_benchmark_history`;
  - compare payload держит `dual_line_materialized`;
  - линия `without_amai_but_measuring` уже surfaced как честная benchmark-линия, а не pending placeholder.

Значит:
- этап нельзя честно закрыть без passing отдельного procedural benchmark/proof и companion evaluator/trust traces.

Минимум, который потребуется:
- отдельный procedural benchmark из compare-plane;
- evaluator/trust verification;
- shadow -> trial -> verified trace review.

### Чем дебажить

- skill extraction/eval traces;
- `./scripts/proof_observability.sh`
- compare/debug surfaces для skill reuse.

### Что особенно смотреть

- skill pool не становится append-only складом;
- плохие навыки уходят в quarantine/deprecated;
- shared procedural memory не растёт без trust gate.
- `project_shared` skill не имеет права попасть в `execution-card` только из-за `promote_verified`;
- до explicit evaluator/trust verdict `approve_shared_promotion` shared skill обязан оставаться в `pending_approval`;
- после approval надо перепроверять и `skill review`, и `skill execution-card`, чтобы увидеть переход `0 -> 1` на shared surface.

## Этап 9. Forgetting, consolidation, pruning

Смысл этапа:
- научить память не только копить, но и честно чистить, сворачивать и архивировать.

### Чем проверять

Главные текущие best-fit proof:
- `./scripts/proof_forgetting_consolidation.sh`

Companion non-regression:
- `./scripts/proof_observability.sh`

### Чем дебажить

- `cargo run -- memory explain-forgetting --memory-item-id ...`
- `cargo run -- memory run-job --job-kind ...`
- `/api/dashboard` и governance-card `Жизненный цикл памяти`
- observability snapshot;
- forgetting audit log / retention traces;
- raw `ami.memory_items` consolidation_status / retention_class / decay_policy.

### Что особенно смотреть

- pruning не убивает truth;
- archive path объясним;
- named forgetting jobs surfaced как first-class runtime contour, а не живут только в roadmap;
- `summarization_job` создаёт/обновляет provenance-связанные digest-карточки; source fingerprint включает содержимое и evidence, internal/confidential и свежие эпизоды исключены, до появления sensitivity-aware retrieval допускаются только `public`; isolated integration proof проверяет in-place edit, повторный запуск, смену версии, отзыв устаревшей сводки и неизменность source items;
- governance/dashboard surface показывает breakdown forgetting jobs, а не только aggregate audit count;
- stale current knowledge уходит в `pending_review`, а не продолжает жить как fresh;
- `raw_capture / operator_write / verified_write_back / durable / legal_hold / retain_forever` не попадают под auto-prune/archive;
- stale/live contamination не возвращается после cleanup.

## Этап 10. Governance, safety, evaluator loop

Смысл этапа:
- закрыть safety, poisoning, privacy, evaluator memory и final governance layer.

### Чем проверять

Главные proof:
- `./scripts/proof_hostile.sh`
- `./scripts/proof_memory_task_matrix.sh`
- `./scripts/proof_mcp_task_matrix.sh`
- `./scripts/proof_observability.sh`

- Queue 1 dashboard parity invariant:
  - после `proof_memory_task_matrix.sh` и `proof_mcp_task_matrix.sh` `proof_observability.sh` обязан fail-closed проверять dashboard карточки `Memory task matrix compare` и `MCP task matrix compare`;
  - обе карточки должны показывать measured compare, `candidate_ready_for_measured_approval` и `approved` measured approval;
  - `Memory task matrix compare` должен surface-ить measured `Score drift`;
  - `MCP task matrix compare` должен surface-ить `Score drift = not_applicable`, а не скрывать отсутствие score-поля;
- public `latest_mcp_task_matrix` compare lane должен быть scoped to `amai/live_mcpbench_local`, а raw chronological latest обязан оставаться отдельным `latest_mcp_task_matrix_raw_latest`;
- `proof_mcp_task_matrix.sh` обязан проверять hostile foreign row с тем же `matrix=live_mcpbench_local`: такой row не должен попадать в public compare lane;
- measured statistics methods must carry numeric `lower / upper / delta / value` fields where applicable, not just green status strings;
- dashboard cards must expose `source_identity`, and `proof_observability.sh` must compare that identity with raw `/api/snapshot` for `snapshot_key`, `payload_root`, matrix, scope, source event, captured time, payload SHA and baseline/candidate ids;
- stale dashboard/exporter state вида `baseline pair ещё не materialized` после matrix proof path считается blocking proof failure.

Fresh proof-refresh status 2026-04-24:
- `proof_hostile.sh` and `proof_memory_task_matrix.sh` passed;
- `proof_benchmark_contamination_preflight.sh` passed, including the strict-heavy fail-closed path;
- `proof_mcp_task_matrix.sh` passed after strict-heavy contamination preflight and explicit failed-run artifact handling;
- `proof_observability.sh` passed after dashboard `MCP task matrix compare` was revalidated from fresh matrix snapshots.

Regression contract behind the restored green Stage 10 claim:
- latency-sensitive benchmark proofs must detect or isolate heavy unrelated local-model runners instead of silently producing contaminated SLA verdicts;
- MCP task matrix failure must publish or preserve an explicit red-state artifact for observe/dashboard surfaces, not erase the compare lane into no-data;
- only a clean rerun of the full Stage 10 bundle may keep the public claim `governance/safety/evaluator loop fresh green`.

Scientific Queue 4/5 status-truth boundary:
- `proof_observability.sh` may prove the Queue 4/5 dashboard cards and raw snapshot contracts are present and fail-closed;
- this proof does not prove measured regression quality or durable measured capacity quality;
- Queue 4 accepted statuses in raw proof remain `measured | insufficient_sample | not_materialized`;
- Queue 5 accepted window statuses in raw proof remain `measured | insufficient_sample`;
- exact live values such as `history_points`, `sample_count`, `lambda`, `capacity_margin`, sample pool size and per-outcome class mix must be cited only from the raw artifact of the current run;
- documentation must keep `AMAI-AUDIT-SCI-Q45-001..003` separate from any future measured-quality claim.

Fresh refresh 2026-04-25:
- `./scripts/proof_observability.sh` passed and still validates Queue 4/5 read-only guardrails rather than measured scientific quality.

### Stage 10A: Skill-system production-grade hardening

Смысл:
- закрыть авторизационные дыры в UUID-мутациях карточек skill;
- заменить stub-evaluator на детерминированный rule-based evaluator;
- добавить семантический lane ранжирования skill-карт в `build_skill_execution_cards`.

Чем проверять:
- `./scripts/proof_skill_production_grade.sh` — основной proof-скрипт Stage 10A;
- `cargo check --tests` / `cargo test` — compile + unit/integration coverage;
- manual multi-level verification при доступном стеке: cross-project auth rejection, evaluator verdict drift, semantic ranking tie-break correctness;
- при затрагивании retrieval/vector lane — прогнать внутренние memory-task-matrix, accuracy, scope/isolation и performance proofs; external/Qdrant evaluation deferred until product readiness.

Критерии закрытия:
- `cargo check --tests` и `cargo test` без ошибок;
- `proof_skill_production_grade.sh` возвращает 0;
- scope-аудит cover 5 UUID-мутаций skill;
- evaluator verdict stable/deterministic на повторных запусках;
- semantic ranking не портит trust-state first-order и является soft tie-breaker;
- нет ложных promise при недоступном runtime (DB/Qdrant не подняты).

### Stage 10A proof closure: actual run
- `cargo test build_skill_execution_cards_ranks_by_semantic_query` passed on both `amai` and `amai-bootstrap` binaries;
- `cargo test skill` passed (32 + 29 tests);
- `./scripts/proof_skill_production_grade.sh` passed end-to-end against live stack.

Fresh refresh current work:
- Auto-open clean-surface launch scripts and proofs have been deleted from the repository (VS Code public bridge install/package/publish and all related `proof_vscode_*_bridge*` / `proof_vscode_code_chat_*` / `proof_continuity_frontdoor_*compact_chat*` proofs).
- Seamless transition is now defined as automatic continuity restore: every new/resumed chat surface must run `amai_continuity_startup` before any substantive reply. The required proof path is:
  - `./scripts/proof_onboarding.sh` validates that VS Code managed startup instruction (`.github/instructions/amai-continuity-startup.instructions.md`) and Hermes managed profile/SOUL.md are materialized and reference `amai_continuity_startup`;
  - `./scripts/proof_client_reconnect.sh` validates reconnect/fresh-chat fallback helpers for all supported clients;
  - `./scripts/proof_mcp_orphan_cleanup.sh` validates orphan MCP cleanup;
- No future claim about seamless transition may rely on `code --open-url`, `vscode://amai.amai-vscode-bridge/open-clean-chat`, or any other host-triggered clean-surface auto-launch without a project-level decision to reintroduce such a bridge.

Local stack autostart boundary:
- `proof_stack_autostart.sh` proves deterministic `amai-stack.service` unit rendering only;
- `proof_bootstrap_volume_dirs.sh` proves `run_stack_service.sh` / `bootstrap_stack.sh` prepares required volume and rendered config paths before compose startup;
- `proof_onboarding.sh` may prove the real onboarding path printed and activated the user service on a host with working `systemd --user`;
- these proofs do not prove unattended headless boot after reboot without user login;
- docs must keep `AMAI-AUDIT-AUTOSTART-001` separate from any future linger/system-service reboot guarantee;
- broad reboot claims require an explicit `loginctl enable-linger` opt-in or system-level service mode plus a dedicated proof.

Fresh refresh 2026-04-25:
- `./scripts/proof_stack_autostart.sh` passed for deterministic service rendering.
- `./scripts/proof_bootstrap_volume_dirs.sh` passed for pre-compose volume/config path preparation.
- `./scripts/proof_onboarding.sh` passed on the live host and confirmed the install output includes `Amai stack autostart ready: amai-stack.service`.
- The accepted claim remains `systemd --user` user-manager autostart. A future claim about boot without login must add a separate linger/system-service proof and cannot reuse these results as reboot evidence.

Compatibility memory bridge boundary:
- `proof_memory_bridge_search.sh` is the required proof for `memory search` compatibility output;
- it must rebuild `target/release/amai` and `target/release/memory` before checking output, otherwise stale release binaries can hide source changes;
- `memory search` must always print `Почему вошло` and `Почему часть не вошла`, including zero-hit, cache-hit and missing-decision-trace paths;
- `proof_memory_bridge_forget.sh` is the end-to-end proof for `memory forget`; it must create a card owned by the canonical CLI principal in `amai_test`, invoke the built compatibility bridge, and verify the audited `retracted/inactive` transition;
- `memory forget` must delegate to `amai memory forget-card`; neither bridge arguments nor environment overrides may select the principal;
- targeted `cargo test --bin memory` should cover command argument parsing and routing when bridge behavior changes;
- docs must keep `AMAI-AUDIT-BRIDGE-001` tied to release bridge behavior, not to a `cargo run` developer path.

Fresh refresh 2026-04-25:
- `./scripts/proof_memory_bridge_search.sh` passed after rebuilding release binaries.
- `cargo test --quiet --bin memory` passed with 11 tests.
- This proves the compatibility bridge output/explainability contract only; retrieval relevance quality remains governed by context-pack/retrieval proofs.
Fresh refresh 2026-10-22:
- `./scripts/proof_memory_bridge_forget.sh` passed against `amai_test` after rebuilding the release `amai` and `memory` binaries.
- The end-to-end proof deliberately set `AMAI_AGENT_CODE=amai-mcp-v1-hermes` while forgetting a CLI-owned card; the command still used the registry-bound `amai-cli-v1` identity, returned `retracted/inactive`, and materialized exactly one `cli_memory_forget` audit transition.
- `./scripts/test_isolated.sh` passed the full isolated suite (1,735 main tests, 244 bootstrap tests, and 14 compatibility bridge tests) before the bounded observe-snapshot retry was added; targeted role/team read/write and forget integration tests passed after active-role/team guards were added.
- `./scripts/proof_memory_bridge_forget.sh` passed against `amai_test` with the hostile `AMAI_AGENT_CODE` override; the registry-bound `amai-cli-v1` principal was used and exactly one audited `retracted/inactive` transition was materialized.
- The last successful `./scripts/proof_mcp_task_matrix.sh` run passed strict benchmark-contamination preflight and all 11 live matrix tasks. The latest rerun failed closed on one `postgres.deadlocks_delta` critical; an immediate follow-up snapshot was green. A bounded one-retry rule now accepts only that sole transient critical when the next snapshot is green, and otherwise remains fail-closed. This newest retry and proof-lock change is pending rerun.
- `./scripts/proof_observability.sh` passed before the latest proof-lock wrapper change. The current shared build is temporarily blocked by a concurrent mainline compile error: `src/postgres.rs:95` calls private `postgres_bootstrap_runtime::memory_item_freshness_schema_is_current` at `src/postgres/postgres_bootstrap_runtime.rs:272`. Do not edit those mainline-owned files from the CLI-forget workline; re-run the gates after the mainline owner fixes the compile error.
- The formal report gate remains blocked by the canonical startup state (`gate_semantics_consistent=false`, blocking `resume_required_return_task`, unpromoted redirect and missing active-lease source binding) and absent six-role decisions/signoff artifacts. The current remote shell has no host-bound `CODEX_THREAD_ID`; do not impersonate the prior thread or fabricate role consensus/signatures. Complete the report gate only after a thread-bound client safely promotes the explicit user redirect and the six role reviews are materialized.
- `proof_memory_bridge_forget.sh`, `proof_mcp_task_matrix.sh`, and `proof_observability.sh` now acquire the same `amai-test-isolated.lock` used by `test_isolated.sh`, preventing those proof windows from overlapping other agents' serialized `amai_test` fixtures, DDL and cleanup. The MCP matrix's synthetic continuity handoff also sets `AMAI_REPO_ROOT` to a valid temporary root with read-only marker symlinks, so proof-generated handoff files do not target the shared operator worktree.

Operational MCP launcher freshness boundary:
- `proof_mcp_launcher_freshness.sh` is the required proof for MCP stdio launcher changes;
- when `cargo` is available, `scripts/run_mcp_stdio.sh` and `scripts/run_mcp_stdio.ps1` must prefer `cargo run --release --quiet -- mcp serve` over `target/release/amai`;
- `target/release/amai` is allowed only as a no-cargo degrade path, not as the default onboarding path;
- shell startup diagnostics must not write to stdout before JSON-RPC, because stdout is the MCP protocol stream;
- docs must keep `AMAI-AUDIT-MCP-LAUNCHER-001` separate from any future cross-client live-host behavior claim.

Fresh refresh 2026-04-25:
- `./scripts/proof_mcp_launcher_freshness.sh` passed.
- It verified JSON-RPC initialize and repeated `amai_continuity_startup` through `scripts/run_mcp_stdio.sh` while a cargo shim proved the selected command was `cargo run --release --quiet -- mcp serve`.
- This proof does not validate every IDE/client host; it validates the shared stdio launcher path and the protocol-clean startup boundary.

MCP handshake/runtime contract boundary:
- `proof_mcp.sh` is the required proof for MCP tool/prompt/manifest/startup contract changes;
- `prompts/list` must expose exactly `amai-onboarding`, `amai-continuity-startup` and `amai-context-pack`;
- runtime startup artifact references must stay synchronized across `src/mcp.rs`, `.amai/onboarding/project-chat-startup-contract.json`, `.amai/onboarding/project-chat-startup-agent-contract.json`, managed startup instructions and docs;
- current runtime artifact version is `workspace-startup-runtime-state-v4`; stale `v3` wording is a documentation defect;
- startup must not require every registered target project to carry its own `config/token_budget_profiles.toml`; if the target project lacks that file, token-budget accounting must fall back to Amai's own config so `amai_continuity_startup` stays usable for normal external projects;
- MCP proof sessions must bind the spawned MCP server to an explicit generated `CODEX_THREAD_ID` and reuse that same id for `amai_observe_whole_cycle_turn`, otherwise proof token events can inherit an unrelated live-thread scope and fail the observed-scope contract;
- docs must keep `AMAI-AUDIT-MCP-CONTRACT-001` and `AMAI-AUDIT-MCP-CONTRACT-002` separate from launcher freshness and from live client behavior claims.

Fresh refresh 2026-04-25:
- `./scripts/proof_mcp.sh` passed with `proof_scope=full`, `critical=0`, `unknown=0`, `memory_matrix_tasks_failed=0`.
- The proof observed prompts `amai-context-pack`, `amai-continuity-startup`, `amai-onboarding`, 14 MCP tools and `83.69098712446352%` token savings.
- This is accepted as MCP handshake/runtime/proof-session evidence only; client UX and host launcher behavior stay in their own proof lanes.

Before-report workflow guard boundary:
- `proof_workflow_before_report.sh` is the required structural/execution-trace guard before any substantive report that claims the mandatory agent workflow was followed.
- `proof_specialist_signoff.sh` is the required signed tuple guard for `.amai/continuity/specialist-team-signoff.json`, `.amai/continuity/specialist-team-signoff-source.json` and `.amai/continuity/specialist-team-signoff-source.json.sig`.
- `materialize_specialist_signoff.sh` may write the signed tuple only after `amai verify workflow-trace` validates `agent-workflow-guard-v2`, stable workline identity, ordered stages, per-item team critique and team verification, final audit, proof bundle status and evidence binding.
- `proof_before_report.sh` must remain verify-only for the signoff tuple: it may refresh startup runtime state, but it must not silently re-materialize or rebind the signed signoff while proving readiness to report.
- `proof_before_report.sh` must also run the startup freshness/pin bundle: `proof_startup_redirect_freshness.sh` before and after the rest of the report gate, with startup-contract object SHA recomputation plus literal AGENTS pin match.
- `proof_before_report.sh` must also run the startup-runtime/reconnect hostile bundle: `proof_startup_runtime_state_fail_closed.sh`, `proof_continuity_reconcile_reconnect_hostile.sh`, and `proof_mcp_continuity_startup_stale_success_reconcile.sh`. A successful report gate must therefore prove not only static workflow shape, but also that stale runtime-state artifacts fail closed, local reconcile restores the startup state, reconnect assist is materialized only as diagnostic fallback, and a stale embedded MCP success is replaced by local startup payload plus same-session self-heal classification without operator action.
- `proof_before_report.sh` must also run the targeted Rust startup guards `cargo test --quiet startup_gate`, `cargo test --quiet continuity_startup_summary_fallback_gate`, and `cargo test --quiet inspect_startup_runtime_state_fails_closed_on_missing_execctl_active_lease_source_event_id`, so startup-gate semantics and missing lease-source-event drift cannot be skipped when the report bundle is used as the final readiness proof.
- `proof_before_report.sh` must also run the continuity ownership hostile bundle: targeted Rust guards for foreign-thread live-lease block, expired-lease restore block, no-live-thread-binding startup no-rebind, no-live-thread-binding guard no-rebind, threadless startup no-rebind, threadless guard no-rebind, lock-wait live-source/live-owner reload, validated current-session thread-hint reuse, plus `./scripts/proof_continuity_threadless_handoff_fail_closed.sh`. The report gate is not green if a foreign thread can still steal or silently rebind a shared/threadless continuity line through write, startup or guard paths, or if a stale restore can still survive through lock-wait or raw restore-thread reuse.
- `proof_before_report.sh` must also run `./scripts/proof_graph_first_startup_restore_projection.sh` inside the same verify-only bundle, because report readiness for this contour is not honest if graph-first startup projection regressions can still slip past the final gate.
- Startup runtime gate must keep `must_follow_startup_next_action=true` and `unrelated_work_allowed=false` even for `same_session_owner`; same-session ownership is not a bypass for the active-line return law.
- `verify workflow-trace` must reject self-attested proof strings: every `evidence_sha256` used by stage records, proof commands, specialists, role approvals and final bughunter pass must be a 64-hex non-placeholder hash backed by `evidence_manifest`, and that manifest must resolve each item to a regular non-symlink JSON file under `.amai/continuity/workflow-evidence/` whose bytes hash to the declared value, whose `artifact_version` is `workflow-evidence-v1`, whose `kind` matches the manifest item, and whose content matches the evidence-bearing record fields.
- Negative proof must keep forged-green paths red: placeholder hashes, syntactically valid but unbacked hashes, missing evidence files, manifest/file hash mismatch, directory evidence paths, symlink evidence paths, cross-kind evidence reuse, proof-command metadata mismatch and startup-gate unrelated-work escape are report blockers.
- This contour proves local workflow/report-gate integrity. It does not claim cryptographic non-repudiation against a compromised local signer or a compromised local workspace.

Fresh refresh 2026-06-02:
- `cargo run -- verify workflow-trace --fail-on-blocking-startup-gate` passed with `workflow_execution_trace_hash=4354a1b577984e6df10042a90b71fe73b625538bcf0a7b6a4a5ea3d4ab4bd828`, `evidence_manifest_hash=c4da92250ea0c6c4903eccdd6802a65e2379273a3d9cfbe650c06588bbe12316` and `consensus_fingerprint=85d1bbd47b32c045e5cc41eed6634b260e9a367657d49d851e90adccc3166ff6`.
- `./scripts/proof_workflow_before_report.sh` passed with hostile evidence-binding checks.
- `./scripts/proof_specialist_signoff.sh` passed after v2 signoff materialization.
- `proof_before_report.sh` now includes `proof_startup_redirect_freshness.sh` at both ends of the bundle, `cargo test --quiet startup_gate`, `cargo test --quiet continuity_startup_summary_fallback_gate`, `cargo test --quiet inspect_startup_runtime_state_fails_closed_on_missing_execctl_active_lease_source_event_id`, the full continuity ownership hostile bundle, `proof_startup_runtime_state_fail_closed.sh`, `proof_continuity_reconcile_reconnect_hostile.sh`, `proof_graph_first_startup_restore_projection.sh`, and `proof_mcp_continuity_startup_stale_success_reconcile.sh`, so startup-gate, startup pin freshness, missing lease-source-event drift, threadless/foreign ownership drift, lock-wait reload semantics, current-session thread-hint validation, graph-first startup projection, stale embedded MCP, runtime drift and reconnect hostile coverage are part of the report gate instead of optional side runs.
- `proof_mcp_continuity_startup_stale_success_reconcile.sh` now proves both the initial `project+repo_root` stale-success replacement and same-session follow-up calls (`repo_root` and `project`-only): after the first MCP success it injects a proof-only stale startup runtime artifact, requires `stale_embedded_mcp_session`, local startup payload replacement, `same_session_continuation_allowed=true`, `operator_action_required=false`, `mcp_reconnect_required=false`, and then requires later calls in the same embedded session to return without a second reconcile payload.

Дополнительно смотреть:
- token-contract proofs;
- privacy/safety specific traces;
- quarantine and override paths.

### Чем дебажить

- `cargo run -- observe snapshot`
- hostile and isolation traces;
- conflict/quarantine/audit surfaces

### Что особенно смотреть

- poisoning не проходит как нормальная эволюция памяти;
- privacy rules не ломаются shared/import paths;
- evaluator контур реально останавливает плохие “улучшения”.

## Probabilistic / statistical reinforcement changes

Это не отдельный stage-close shortcut.
Любой будущий Bayesian / calibration / drift / Markov / Poisson / regression contour обязан проходить поверх уже существующих gate laws.

Если работа идёт по [AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md](AMAI_SCIENTIFIC_MEMORY_ADOPTION_PLAN.md), implementer обязан:
- использовать `canonical execution order` из этого документа как обязательную очередь;
- не перепрыгивать через `Queue 0-5` без явного doc update;
- не менять exact `v1` methods/contracts/filenames молча;
- не расширять production scope beyond того, что этот execution-spec явно разрешает.

### Что обязательно проверить

- probabilistic surface не подменяет current truth-source;
- новая confidence-модель не переписывает verified truth только потому, что у неё красивое число;
- benchmark improvement не объявляется без явного baseline/candidate сравнения;
- significance и drift проверяются на raw-run данных, а не на красивом summary;
- lifecycle/forgetting math остаётся explainable и audit-safe;
- regression используется только как explain/forecast surface, а не как authoritative routing/truth layer;
- KAN-style context-pack utility explain остаётся read-only shadow projection
  поверх already allowed candidates, а не ranking/routing/truth layer;
- capacity/arrival model не превращается в runtime enforcement truth до observed validation.

### Какой proof path обязателен

- baseline vs candidate raw-result lane;
- measured calibration / benchmark honesty surface;
- drift report по score/latency/verdict distributions;
- explain trace для lifecycle transitions и forgetting decisions;
- companion non-regression bundle по затронутым соседним осям (`speed / accuracy / quality / truth`).

Если contour конкретно про `KAN-style context-pack utility explain` из
`Candidate Queue 4A`, дополнительно обязательны:
- этот gate additive and narrower than the existing truth/policy/retrieval
  gates; он не отменяет и не ослабляет обычные gates для schema, policy,
  routing, retrieval, scope, provenance или truth-sensitive changes;
- все поля ниже являются target contract for a not-yet-materialized surface,
  not evidence that the surface already exists;
- any future implementation that consumes these fields must mark the path as
  speculative/contract-based until `shadow_approved` exists and must not let the
  fields affect critical truth, policy, retrieval or write paths;
- future code must include an explicit compile-time or runtime guard that blocks
  serializers, logging helpers, dashboard helpers and other consumers from using
  these fields in live decision paths before `shadow_approved`;
- state machine:
  - `spec_only`;
  - `trace_only`;
  - `offline_replay`;
  - `shadow_observe`;
  - `dashboard_internal`;
  - `user_visible_opt_in`;
- no-authority flags в каждом payload:
  - `truth_authority = false`;
  - `routing_authority = false`;
  - `ranking_authority = false`;
  - `runtime_authority = false`;
  - `forgetting_authority = false`;
  - `promotion_authority = false`;
- allowed-candidate contract:
  - only candidates already admitted by project/namespace/scope filters;
  - no semantic/Qdrant-only scope expansion;
  - lexical/symbol-first law remains binding;
  - enabled-vs-disabled context-pack output and candidate order stay byte/JSON
    equivalent until a separate adoption approval exists;
- raw trace contract:
  - `context_pack_id`;
  - `correlation_id`;
  - `decision_trace_id`;
  - `project_code`;
  - `namespace_code`;
  - `retrieval_mode`;
  - `allowed_candidate_scope`;
  - `candidate_summary`;
  - `rerank_summary`;
  - `evidence_sufficiency`;
  - `final_decision`;
  - `model_visible_context_pack_payload_sha256`;
  - `candidate_order_sha256`;
  - `feature_schema_version`;
- output status contract:
  - accepted states are only `measured`, `insufficient_sample`, `ood`,
    `not_materialized` and `unknown`;
  - missing raw trace, stale schema, one-sided labels, OOD, Qdrant dependency
    failure, scope mismatch or raw/dashboard SHA drift must fail closed instead
    of producing best-guess explanations;
- dashboard/raw parity:
  - raw snapshot payload is source of truth for the projection;
  - dashboard card may only render raw/observe fields;
  - no dashboard-only computed truth;
  - raw payload SHA and dashboard payload SHA must be surfaced;
- baseline/challenger proof:
  - compare current explain summary, simple transparent baseline and KAN-style
    candidate on held-out traces;
  - include feature-family ablation;
  - include perturbation/stability checks for top contributors;
  - include CI/sample-size/drift metadata before any `measured` claim.

Proof bundle for `KAN-style context-pack utility explain`:
- targeted Rust contract tests for trace schema, feature extraction, status
  states and authority flags;
- enabled-vs-disabled context-pack equality test;
- adversarial empty/ambiguous trace tests;
- cross-project and namespace leak guard;
- Qdrant unavailable degradation test;
- redaction/secret hygiene check;
- baseline-vs-candidate raw-result lane with CI/sample-size/drift;
- `./scripts/proof_memory_task_matrix.sh`;
- `./scripts/proof_mcp_task_matrix.sh`;
- `./scripts/proof_observability.sh`;
- `cargo run -- observe snapshot`;
- `cargo run -- observe sla-check`.

If that contour touches retrieval/vector/context-pack runtime, add:
- `./scripts/proof_accuracy.sh`;
- `./scripts/proof_performance.sh`;
- `./scripts/proof_load.sh`;
- cold benchmark bundle;
- external/Qdrant evaluation is deferred until product readiness and is not a pre-release gate.

Passing this gate means `evidence-only internal shadow explanation is safe to
surface as read-only projection`.
It does not mean KAN is adopted as core ranking, routing, truth, lifecycle or
promotion authority.

Если contour конкретно про `Markov / hazard lifecycle`, дополнительно обязательны:
- canonical state-model contract:
  - какие exact lifecycle-состояния считаются наблюдаемыми;
  - из каких уже существующих полей они вычисляются;
- transition dataset contract:
  - какие таблицы/трейсы считаются источником переходов;
  - как считается dwell-time;
  - как разделяются cohorts по `retention_class / decay_policy / derivation_kind / freshness/utility/access bands`;
- operator-facing explain surface:
  - expected next state;
  - transition reason;
  - cohort risk summary;
  - expected residency / urgency;
- measured validation, что recommendation contour реально улучшает forgetting/revalidation discipline, а не просто строит красивую матрицу.

### Что запрещено

- выпускать Bayesian/Markov/Poisson contour только по теоретической красоте;
- выдавать regression/ranking score за truth verdict;
- поднимать новую confidence-проекцию выше governed policy/evidence path;
- объявлять significance/drift достаточной заменой product proof.

Для `Markov / hazard lifecycle` отдельно запрещено:
- строить одну усреднённую transition matrix на весь memory contour без cohort separation;
- давать модели право напрямую запускать destructive prune/archive action;
- использовать probabilistic lifecycle score как замену `truth_state / verification_state / policy decision`;
- выводить lifecycle-рекомендации без explain trace и before/after audit trail.

## Честное правило про evidence gap

Если у этапа ещё нет dedicated proof harness, агент не имеет права закрывать этап “по ощущениям”.

Тогда он обязан:
- явно назвать evidence gap;
- не ставить checkbox;
- добавить создание proof/benchmark в обязательную часть этого этапа.

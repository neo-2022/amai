# Amai Indexer — Performance, Quality & Benchmark Standard

Статус: **обязательный нормативный документ проекта**. Версия 1.0. Дата: 2026-11-08.

Канонический machine-readable профиль: config/indexer_world_class_targets.toml.
Исполнительный навык: .agents/skills/amai-indexer-world-class/SKILL.md.
Журнал этапов и доказательств: notes/INDEXER_WORLD_CLASS_EXECUTION_TRACKER.md.

## 1. Назначение и приоритет

Документ обязателен для архитектуры, задач, разработки, code review, тестов, proof scripts, benchmark reports, observability и release review. Цель — наивысший проверяемый мировой уровень, но не голословный «топ-1».

Числа ниже не означают, что Amai уже достиг этих значений. При конфликте сохраняется более строгий из утверждённых порогов, если workload и методика сопоставимы. Нельзя ослаблять существующий порог из-за более удобного теста. Несопоставимые контуры всегда остаются раздельными.

## 2. Статусы чисел — обязательная маркировка

Каждое численное значение в документации, конфиге, отчёте и ответе агента обязано иметь статус:

1. **EXTERNAL_REFERENCE** — опубликованный результат сторонней системы/benchmark; ориентир, не норматив Amai.
2. **APPROVED_PROJECT_FLOOR** — утверждённый владельцем обязательный минимум Amai.
3. **APPROVED_PROJECT_TARGET** — утверждённая целевая планка, ещё не доказанная.
4. **STRETCH_TARGET** — усиленная цель; не заменяет минимум и не становится release gate автоматически.
5. **MEASURED_RESULT** — фактический результат с source SHA/revision, артефактом, workload, dataset, hardware, конфигурацией и методикой.
6. **NOT_YET_BASELINED** — пригодного воспроизводимого baseline ещё нет.
7. **BLOCKED / NOT_COMPARABLE** — доказательства неполны или сравнение некорректно.

Внешнее значение нельзя копировать в achieved Amai. Target нельзя отображать как факт. Отсутствующее/устаревшее измерение не является PASS.

## 3. Правила сопоставимости

Сравнивать только сопоставимые классы систем и режимы: полноценную vector DB с полноценной vector DB; whole-product с whole-product; ANN core с ANN core. Для сравнения должны совпадать или быть явно нормализованы:

- dataset, размер корпуса, vector dimensions, distance metric, top-K, filters и ground truth;
- hardware, CPU/RAM/storage, OS/kernel, container limits и network topology;
- engine/version, index type/parameters, quantization, replication/consistency;
- concurrency, client model, offered load, pool/in-flight limits, duration, warmup;
- cache state и cold/warm definition;
- recall/precision floor и методика качества;
- latency clock: open-loop/closed-loop, queueing inclusion, percentile estimator;
- failure, retry, resource и correctness constraints.

Если критичный параметр отличается и не нормализован, ставить **NOT_COMPARABLE**. Нельзя сводить разные датасеты и режимы в один рейтинг. Узкая ANN-библиотека может быть отдельным core-ceiling ориентиром, но не эквивалентом полноценной базы данных или полного Amai.

## 4. Нормативы Amai

Целевые значения представлены в machine-readable registry. Исключение по принципу единого источника истины: утверждённый vector retrieval floor остаётся в существующем каноническом профиле config/amai_vector_retrieval_targets.toml; новый registry ссылается на него, не дублируя его числовые поля. Это цели, а не текущие фактические результаты.

### 4.1 Retrieval cold — end-to-end cache miss

**Существующий runtime baseline** из config/observability.toml:
- p50 ≤ 2 ms; p95 ≤ 12 ms; p99 ≤ 13 ms; max ≤ 15 ms;
- зрелая выборка 10,000; live-readiness sample 100.

**Усиленная qualification target**:
- mean ≤ 3 ms;
- p50 ≤ 2 ms; p95 ≤ 4 ms; p99 ≤ 6 ms; p99.9 ≤ 10 ms; max ≤ 15 ms;
- exact ANN Recall@10 = 1.000;
- минимум 100,000 запросов; ноль ошибок/таймаутов.

Qualification target не переписывает runtime alert thresholds. До полного run статус APPROVED_PROJECT_TARGET_NOT_YET_PROVEN. Cold означает отсутствие result-cache shortcut; отдельно фиксировать process/index/cache/model state.

Существующий строгий профиль config/cold_benchmark_proof.toml: p50/p95/p99/max = 2/5/10/15 ms; min sample 1,000; min repositories 75; min query slices 200; precision/recall/target-hit ≥0.997. Он сохраняется как отдельный qualification contour. Новая цель p95=4/p99=6 и 100k samples строже, но manifest/runner нельзя менять автоматически: сначала подтвердить одинаковые определения latency и ground truth.

### 4.2 Retrieval hot — cache hit

Существующий runtime target:
- p50 ≤ 1 ms; p95 ≤ 1 ms; p99 ≤ 2 ms; max ≤ 5 ms;
- 100,000 samples; live-readiness 20; warmup ≥3; iterations ≥20.

Все эти пороги сохраняются. Дополнительно публиковать p99.9 ≤4 ms в расширенном квалификационном отчёте, если объём выборки и estimator это поддерживают. Не заменять runtime p95=1 ms более слабым dashboard display threshold. Hot и cold всегда раздельны.

### 4.3 Vector retrieval throughput и качество

**APPROVED_PROJECT_FLOOR / обязательный минимум**:
- achieved successful throughput ≥1,300 RPS;
- mean end-to-end latency <3 ms; p95 <4 ms; p99 <6 ms;
- Recall@10 ≥1.000 относительно exact top-10 ground truth;
- все цели одновременно в одном run; ≥100,000 запросов.

Профиль уже утверждён владельцем и находится в единственном каноническом файле config/amai_vector_retrieval_targets.toml. config/indexer_world_class_targets.toml только ссылается на него; не создавать вторую копию числовых полей и не понижать значения.

**STRETCH_TARGET**:
- ≥1,500 achieved successful RPS;
- отдельный 32-client contour: ≥6,000 QPS;
- при 32 clients p95 ≤8 ms, p99 ≤10 ms;
- Recall@10 обязательно измерять в том же режиме.

6,000 QPS — отдельный многоклиентский режим, не эквивалент 1,300 RPS. 1,500 RPS — stretch, не новый floor. Нельзя объявлять достижение без Amai qualification run.

### 4.4 Synthetic hot-load microbenchmark

Существующий config/observability.toml [load]:
- 1,200,000 QPS;
- p50 ≤0.012 ms; p95 ≤0.015 ms; p99 ≤0.020 ms; max ≤0.5 ms;
- 16 workers; sample count 10,000; zero target errors.

Сохранить как отдельный synthetic in-process/microbenchmark contour. Qualification sample target — ≥100,000, если поддерживается harness. Фиксировать offered/achieved throughput, workers, concurrency, CPU/RSS. Нельзя выдавать это за vector retrieval RPS, user-facing SLA или throughput индексации.

### 4.5 Filtered retrieval

| Filter selectivity | Recall@10 | p95 | p99 |
|---|---:|---:|---:|
| 10% | ≥0.995 | ≤10 ms | ≤20 ms |
| 5% | ≥0.995 | ≤15 ms | ≤25 ms |
| 1% | ≥0.995 | ≤25 ms | ≤40 ms |
| 0.1% | ≥0.995 | ≤50 ms | ≤75 ms |

Для каждого уровня exact ground truth пересчитывается только среди документов, удовлетворяющих фильтру. Указывать абсолютное число совпадений и selectivity. Не смешивать Recall@10 с accuracy/precision, если upstream benchmark использует другое определение. Latency — внутренние цели Amai, не универсальный мировой стандарт.

### 4.6 Hybrid / semantic / symbol retrieval

Цели:
- Recall@10 ≥0.99;
- Precision@10 ≥0.95;
- MRR@10 ≥0.95;
- NDCG@10 ≥0.92;
- HitRate@10 ≥0.99;
- exact symbol lookup ≥0.999;
- cross-project и cross-namespace leakage = 0.

ANN exact Recall и human/semantic relevance — разные метрики. Semantic quality требует фиксированного независимого gold set, relevance judgments и versioned scorer. Отчёт раздельно по exact, symbol, lexical, semantic, hybrid и query classes. Улучшение одного lane не оправдывает ухудшение другого.

### 4.7 Индексация и full pipeline

До разрешённого воспроизводимого baseline throughput/time-to-index имеют статус **NOT_YET_BASELINED**. Сначала измерить source discovery → read/hash → parse/chunk → embedding → PostgreSQL persist → Qdrant publish → query visibility.

Целевые ориентиры после baseline:
- bulk publication 1,000,000 precomputed points ≤4 minutes;
- incremental publish ≥500 points/second;
- supported file/chunk coverage = 100%;
- unregistered processing errors = 0;
- missed deletes/renames = 0;
- duplicate active revisions, stale active points, orphan ownership = 0.

1M/4min и 500 points/s — проектные ориентиры, не опубликованный мировой рекорд. Полный source-to-searchable pipeline измерять отдельно; нельзя выводить его скорость из bulk DB insert rate. На baseline установить p50/p95/p99/max по file-size/repository/concurrency classes.

### 4.8 Updates, deletes и churn

Цели:
- incremental changed-point publish ≥500 points/s;
- throughput degradation after churn ≤5%;
- p95 degradation ≤5%;
- recall regression = 0;
- stale active points = 0;
- duplicate active revisions = 0;
- wrong owners = 0;
- unprocessed acknowledged deletes after completed reconciliation = 0.

Churn включает update/delete/reinsert, rename/move, partial failure и replay. Сравнение только с тем же baseline, dataset и concurrency.

### 4.9 Time-to-visible и очередь

После baseline установить SLO; начальные проектные цели:
- time-to-visible p50 ≤1 s; p95 ≤5 s; p99 ≤15 s;
- ordinary incremental update max ≤60 s;
- queue age p95 ≤10 s; p99 ≤30 s.

Time-to-visible начинается при обнаружении source change и заканчивается только после подтверждённой доступности новой revision через canonical PostgreSQL + Qdrant retrieval. Queue age/catch-up lag показывать по каждому project/namespace и агрегированно; fairness обязателен. Один Qdrant ACK или outbox insert не означает visibility.

**Первый локальный manual API baseline (2026-11-13, не maturity):** isolated PostgreSQL 16 + Qdrant 1.17.0, 100 последовательных изменений одного 48-byte Rust source file, warm `jina_base_code`, concurrency 1. Время от source write+fsync до проверки текущего PostgreSQL SHA/point-ID set и Qdrant semantic self-query: p50 955.800 ms, p95 1007.964 ms, p99 1262.865 ms, max 2644.041 ms. Артефакт `target/qdrant-point-id-proof/20261113T074753334883325/latency-samples/source-to-searchable-visible/` (raw CSV + summary JSON); source-tree SHA-256 `581e658b55bb3bd33472286f2fa00d15ffc669b5f2b8c6189b6770a4bf838edd`. Это manual one-file API canary: stored current-generation vector используется как self-query, поэтому результат подтверждает searchable visibility, но не natural-language relevance. Измерение исключает automatic observer queue, cross-project fairness, cold model, concurrent load и production capacity; `queue_age_measured=false`, `latency_maturity=false`. Его нельзя сравнивать как полноценный observer-to-searchable SLO или считать достаточным закрытием indexing performance lane.

### 4.10 Recovery и consistency

Начальные цели для isolated fault scenarios:
- worker restart recovery p95 ≤30 s;
- temporary PostgreSQL outage recovery p95 ≤60 s;
- temporary Qdrant outage recovery p95 ≤60 s;
- PostgreSQL/Qdrant reconciliation p95 ≤120 s;
- RPO=0 для acknowledged durable changes;
- lost acknowledged changes = 0;
- duplicate active IDs, wrong owners, unresolved orphan pointers after successful reconciliation = 0;
- fault matrix pass rate = 100%.

Recovery заканчивается не при старте процесса, а после независимой проверки согласованного searchable state. Эти targets становятся release gates только после fault harness, baseline и явного включения в stage/release gates.

### 4.11 Изоляция и безопасность

Абсолютные инварианты без процентного допуска:
- cross-project leakage = 0;
- cross-namespace leakage в strict mode = 0;
- foreign point IDs = 0;
- duplicate global IDs = 0;
- wrong owner = 0;
- unauthorized access = 0;
- undetected privilege drift = 0;
- destructive unverified repair = 0.

Любое нарушение — FAIL независимо от latency/throughput.

### 4.12 Ресурсы и масштабирование

Не назначать универсальные проценты RAM/CPU/disk до профилирования workload и hardware. Для каждого run фиксировать:
- peak/RSS p50/p95/p99, OOM/restart;
- CPU time/utilization;
- disk bytes read/write, temporary bytes, free space;
- open file descriptors, thread/task counts;
- queue depth/age, backpressure, DB pool wait;
- cost per 1k files/chunks/vectors;
- fairness across projects/namespaces;
- 24h soak для долговременной проверки, если допускает изолированный стенд.

**MCP/observe embedding concurrency and queueing:** semantic retrieval, skill ranking and memory-card operations call the common `embed.rs` façade. Each OS process gets its own static native-work gate (currently one active FastEmbed operation per process), cache and model session. The observe consolidation sweep calls `index_pending_cards(..., 100)`; `card_text()` caps each input at 2,000 characters. MCP embeds a single new card or one search query. All synchronous FastEmbed/ONNX calls must run on `spawn_blocking`; the permit must belong to the blocking closure so caller cancellation cannot release it while native work continues. Acquire the permit before cloning/allocating an owned batch input. Benchmark manifests must record each participating process, per-process gate limit, offered and active embedding calls, time waiting for each gate, blocking-pool wait where observable, native inference duration and end-to-end embedding duration. Existing `query_embed_ms` includes gate wait plus blocking-worker scheduling and native inference; do not describe it as pure ONNX compute time. Measure cold model initialization, cold first inference, warm batches, cache hits, mixed short/long shapes, and contention from simultaneous retrieval + skill-ranking + observe memory-sweep + MCP memory requests separately. A one-session saving inside a process is not a host-wide session or memory reservation: report per-process and aggregate RSS, p50/p95/p99, queue age and throughput. The process-local semaphore is not an atomic lease in maintenance `DynamicMemoryBudget`; host-wide memory telemetry observes other processes only on a subsequent Resource Governor sample.

**Service-scope distinction:** maintenance indexer ONNX threads are projected from its live `IndexResourceBudget.cpu_budget_cores`; MCP/observe ONNX threads currently use the operator-bounded `AMI_EMBEDDING_INTRA_THREADS` (default 2) and each process has its own one-active-call gate. Do not consume the maintenance `resource-governor-policy.json` CPU budget as an additional MCP/observe allocation: it is already the indexer's share, and the persisted file is dashboard presentation rather than an atomic service lease. Benchmarks must report each process configuration and aggregate load separately. Coordinated host-wide Amai service allocations require a single shared per-service lease/budget authority before any process claims a global entitlement.

**Manual indexer scope:** direct `amai index project` and `external_benchmark` both use `indexer::index_project()` with a default `CodeEmbedderSlot` and no maintenance `IndexResourceBudget`. The shared workload lock prevents overlapping maintenance/CLI/benchmark index jobs, but does not transfer maintenance's dynamic CPU, memory or I/O policy. The common direct API loads and validates `config/resource_governor.toml` before work and its direct `CodeEmbedderSlot` repeats that validation at each file, Edge Cache repair, inference, stale-cleanup page/document and final metadata-update boundary: missing/invalid policy or `enforcement_enabled=true` is a hard refusal at the next boundary; `enforcement_enabled=false` permits only an explicitly warned unmanaged operator/benchmark path. An already admitted file/publication transaction is allowed to complete so cross-store consistency is not interrupted; this is not instantaneous cancellation or atomic policy-file locking. This is a fail-closed bypass guard, not proof of adaptive control. Benchmark reports must keep the route labelled unmanaged and must not attribute maintenance governor protection to it. Before direct entrypoints can run with enforcement enabled, route them through the governed worker or provide the same authoritative sampler/decision/admission contract; the dashboard policy JSON is not a substitute.

**Qdrant orphan-cleanup worker:** the supervised maintenance replay worker consumes the same shared `IndexResourceBudget` as code indexing. In observe-only mode it retains the current retry/fairness schedule; with enforcement enabled it starts no new bounded marker batch while the snapshot is stale or heavy-task admission is closed. One admitted pass may finish up to 16 markers (maximum 60 seconds) to avoid interrupting an in-flight marker/PG/Qdrant consistency operation; failures retain durable markers for replay. This gate is not a memory-byte lease. Benchmark reports for cleanup under enforced mode must record admission pause duration, queue age/oldest marker age, completed/deferred markers, pass duration and Qdrant update-queue pressure; do not treat this bounded cleanup worker as a separately budgeted CPU entitlement.

**Source-read admission:** every code-index source read and Edge Cache repair read that is covered by a `CodeIndexMemoryPermit` must reserve `CODE_INDEX_MEMORY_MULTIPLIER × observed_source_bytes + 64 KiB` (the fixed read buffer) from the actual opened file descriptor before allocating/expanding the owned read buffer. If the descriptor grows during streaming, the permit must grow before the corresponding `Vec` extension. Snapshot/inventory size is only an initial estimate and cannot authorize a larger read. If growth cannot be admitted, fail that file/repair read; do not proceed with unreserved bytes or silently downgrade to lexical fallback without the source. The same permit remains held through AST/fallback analysis, exact vector reservation and publication. Tests must cover stale initial metadata, growth during streaming and fail-closed denial before buffer expansion.

Concurrency matrix: 2, 32, 128, 512, 1024+ virtual clients/operations, где допускает стенд. Отдельно указывать virtual clients, active operations, worker threads, DB pool, Qdrant in-flight limit. Число созданных задач не выдавать за число реально активных операций.

### 4.13 Infrastructure probes

Действующий runtime baseline config/observability.toml сохраняется до отдельного change:
- PostgreSQL query probe p95 target/alert/critical: 50/100/250 ms;
- Qdrant search probe: 100/250/500 ms;
- NATS publish: 10/25/100 ms;
- PostgreSQL connection usage: 80/90/95%;
- Qdrant optimize queue: 10/100/500;
- Qdrant update queue: 0/100/1000;
- NATS consumer lag: 1,000/10,000/50,000;
- NATS JetStream disk usage: 80/90/95%.

Candidate targets для последующей проверки:
- PostgreSQL representative query p95: 10/20/50 ms;
- Qdrant representative search p95: 5/10/20 ms;
- NATS publish p95: 5/10/25 ms;
- PostgreSQL connection usage: 70/85/95%;
- Qdrant optimize queue: 10/50/100;
- Qdrant update queue: 0/50/200;
- NATS consumer lag: 500/5,000/10,000;
- NATS disk usage: 70/85/95%.

Candidate нельзя переносить в runtime config, пока не доказано, что probe измеряет representative operation. Для каждой метрики описать query, unit, sampling, window и saturation semantics.

## 5. Внешние опубликованные ориентиры

Это калибровка, не норматив Amai и не доказательство Amai.

### 5.1 Qdrant official benchmark — DBpedia OpenAI 1M

Опубликованные результаты:
- Qdrant: p50 3.54 ms, p95 4.95 ms, p99 8.62 ms, 1,238 RPS, **precision 0.99**;
- Weaviate: 4.99/7.16/11.33 ms, 1,142 RPS, precision 0.97;
- Elasticsearch: 22.10/72.53/135.68 ms, 717 RPS, precision 0.98;
- Redis: 140.65/160.85/167.35 ms, 625 RPS, precision 0.97;
- Milvus: 393.31/441.32/576.65 ms, 219 RPS, precision 0.99.

Source: https://qdrant.tech/benchmarks/ (updated January/June 2024; DBpedia OpenAI 1M, 1,536 dimensions, cosine). Qdrant methodology describes same-machine relative comparison and public reproducible benchmark. The table metric is labeled **Precision**, not Recall@10; do not relabel it as recall. The benchmark's own FAQ warns that the authors know Qdrant best and may have missed optimal configurations for competitors. This is a general vector DB reference, not a direct Amai comparison.

### 5.2 Percona 2026 vector database benchmark

Source: https://www.percona.com/blog/benchmarking-vector-search-in-six-database-engines/ (published 2026-10-29). Setup: около 990k vectors, 1536 dimensions, HNSW, один host; присутствуют churn и filtered workloads.
- bulk to queryable: Valkey 4.3 min / 30,170 rows/s; PostgreSQL/pgvector 40.9 min / 613 rows/s; Percona Search 1.9 min / 69,018 rows/s (technical preview, не production target); MariaDB 11.8 3.6h / 75.9 rows/s; MariaDB 12.3 5.4h / 50.7 rows/s; AliSQL 6.7h / 41 rows/s.
- 32 clients: Valkey 5,683 QPS, p99 10.2 ms; PostgreSQL 4,798 QPS, p99 10.8 ms.
- Recall≥0.99 single-client: Valkey 264 QPS; PostgreSQL 210; MariaDB 12.3 277; AliSQL 126; MariaDB 11.8 46.

Caveat: concurrency run used fixed ef_search=100 and did not equalize recall at that setting; authors note client/driver limitations. 32-client throughput — reference, not apples-to-apples quality-equivalent target. Filtered results depend on selectivity and filtered ground truth.

### 5.3 pgvector 2026 benchmark

Source: https://pgvector.app/benchmarks/ (updated 2026-10-27). PostgreSQL 18.6 + pgvector 0.8.7, 4 vCPU/15 GB RAM; DBpedia OpenAI vectors, 100k/500k rows, 1,000 holdout queries, exact top-100 ground truth, 50 warmup queries, one query in flight. At 100k rows the HNSW table reports: ef_search 40 — Recall@10 .948, p50 2.8 ms; ef_search 100 — .982, p50 5.4 ms; ef_search 200 — .990, p50 8.9 ms. At 500k default ef_search 40, Recall@10 .931, median 4.1 ms. Shows recall/latency tradeoff, not direct Amai comparison. The site explicitly cautions that absolute values come from one 4-vCPU VM, warm caches and one client.

### 5.4 Другие ориентиры

- Qdrant 1.16 ACORN benchmark: https://qdrant.tech/blog/qdrant-1.16.x/ — 5M vectors, 96 dimensions, approximately 4% selectivity, reported accuracy 97.20%, latency 13.86 ms; without ACORN accuracy 53.34% at 1.25 ms. Metric is named accuracy in the source; do not relabel as Recall@10.
- AIMultiple comparison: https://aimultiple.com/open-source-vector-databases — MedRAG-50k NDCG@10 values around 0.803–0.817; its hybrid table reports Qdrant around 0.893. Keep the dataset/metric context attached and do not rank these values as one identical experiment.
- Zoekt и специализированные ANN libraries — узкие algorithmic ceiling references, не эквивалент полноценной vector DB или full Amai indexer.

## 6. Обязательное покрытие benchmark suite

Каждый контур — отдельный измеряемый lane; отсутствие — gap, не implicit pass:

1. retrieval cold/cache miss;
2. retrieval hot/cache hit;
3. vector core throughput + exact ANN recall;
4. synthetic hot-load microbenchmark;
5. filtered retrieval 10/5/1/0.1%;
6. exact/symbol/lexical/semantic/hybrid quality;
7. full indexing pipeline + bulk publication;
8. incremental update/delete/rename/move;
9. churn/reinsert;
10. time-to-visible + queue age/catch-up;
11. recovery/fault matrix/reconciliation;
12. isolation/security negative tests;
13. resource scaling + 24h soak;
14. infrastructure probes/saturation;
15. external whole-system and specialized-core comparative lanes, explicitly separate.

Каждый lane объявляет owner, workload, dataset, metric definition, source of truth, target status, thresholds, sample minimum, command, artifact path, measured revision и exclusions.

## 7. Адаптивное управление ресурсами индексатора

**Статус:** утверждённое проектное требование к реализации; на 2026-11-08 runtime-регулятор НЕ реализован. Текущие systemd quotas и batch_files — статические ограничения, не adaptive governor.

### 7.1 Режимы управления

Реализация должна поддерживать два явно выбираемых режима:

- **manual:** владелец задаёт максимальные бюджеты индексатора отдельно для CPU, системной RAM, VRAM каждого GPU (если используется), I/O и при необходимости инфраструктурных контуров. Индексатор никогда не превышает заданные пределы; свободные ресурсы сверх лимита остаются другим процессам.
- **adaptive:** регулятор периодически оценивает загрузку host, устройств, cgroup/container и инфраструктуры, вычисляет доступный индексатору бюджет с учётом пользовательских верхних/нижних границ и защищённого резерва, затем плавно изменяет фактические лимиты и внутренний параллелизм.

Режим и лимиты должны быть доступны в пользовательской конфигурации Amai; изменение настроек должно валидироваться, иметь наблюдаемый effective state и не требовать ручного редактирования systemd drop-in. Ручные caps остаются верхней границей и в adaptive режиме.

### 7.2 Аппаратная и платформенная независимость

**Обязательный архитектурный инвариант:** Resource Governor не привязан к конкретному компьютеру, модели CPU, объёму RAM, производителю GPU, типу диска, VPS-провайдеру или конфигурации текущего владельца. Один и тот же код и формат конфигурации должны переноситься между поддерживаемыми Linux-хостами Ubuntu без переписывания алгоритма под каждую машину. Любые числа аппаратной ёмкости, количества ядер, VRAM, устройств и лимитов обнаруживаются во время выполнения; запрещены зашитые характеристики текущего компьютера и предположения о наличии конкретного GPU.

**Интеграция с существующей графической панелью Amai обязательна:** панель уже получает `MachineSummary` через `collect_machine_summary()` и отображает CPU, RAM, диски и accelerator cards (включая VRAM/utilization, если provider умеет их отдать). Resource Governor должен использовать тот же общий слой providers/normalized resource snapshot, а не создавать параллельный набор несовместимых измерителей и не читать значения обратно из HTML/UI. Панель становится операторским представлением этого же источника данных: показывает измерения, effective budget, ручные ограничения, adaptive reserve, фактические лимиты Amai, текущий режим, throttle reason, telemetry freshness/confidence и состояние `observe-only/degraded`.

При этом текущий dashboard machine summary кешируется до 60 секунд и предназначен для отображения инвентаризации/сводки; это слишком медленно для аварийного управления RAM/VRAM. Нельзя подключать governor к существующему dashboard cache как к control feed. Нужно разделить общий provider слой и два потребителя с разной частотой: быстрый governor watcher/control loop и более редкий dashboard refresh. Оба получают единый timestamped normalized snapshot с указанием freshness, но governor сам определяет критическую частоту polling и fast path; UI polling никогда не является условием защиты.

**Архитектура — общий policy core + сменные capability providers/adapters:**
- `ResourceProvider`: нормализованные наблюдения CPU, RAM, pressure, I/O, cgroup/container limits и host capacity.
- `AcceleratorProvider`: необязательные per-device GPU/accelerator сведения. Наличие GPU не обязательно для работы governor; отсутствие GPU — нормальный поддерживаемый сценарий.
- `ControlBackend`: безопасное применение собственных лимитов Amai через доступный механизм (предпочтительно dedicated cgroup v2/systemd scope; альтернативы только при явной поддержке и тестах). Policy core не должен зависеть от NVML, ROCm, systemd или конкретного драйвера.
- `CapabilityReport`: перечисляет обнаруженные возможности, источник метрики, единицы, freshness, достоверность и доступные control operations. UI и controller обязаны различать `unsupported`, `unavailable`, `permission_denied`, `stale` и реальный ноль.

**Обнаружение среды при запуске:** CPU topology/online CPUs/cpuset/quota; физическая и доступная RAM; cgroup v1/v2 и вложенные ограничения; systemd availability/permissions; mount/device mapping для I/O; accelerator vendors/devices/drivers/APIs; container/VM ограничения. Effective capacity — минимум применимых host, cpuset, ancestor cgroup, container и service hard caps, а не номинальная мощность железа. Внутри контейнера нельзя принимать лимиты контейнера за всю физическую машину или пытаться управлять host cgroups без полномочий.

**Матрица переносимости:**
- CPU/RAM governor — базовая функция на всех поддерживаемых Linux/Ubuntu системах, включая CPU-only машины.
- GPU telemetry — capability-based: NVIDIA/NVML, AMD/ROCm, Intel/oneAPI или другой provider только при наличии поддерживаемого API/драйвера; отсутствие provider не ломает CPU/RAM/I/O governor.
- GPU-specific admission/offload разрешается только для устройств с достоверной telemetry и поддержанным execution backend. Для неподдерживаемых GPU режим offload отключён/ограничен безопасным профилем, CPU path остаётся доступен.
- cgroup v2 — предпочтительный backend. cgroup v1, systemd-less Linux и ограниченные контейнеры — отдельные compatibility profiles; если нужного безопасного control API нет, governor работает в observe-only или conservative mode, а не заявляет, что динамические лимиты применены.
- Диски/NVMe/SATA/виртуальные блочные устройства обнаруживаются динамически; нельзя зашивать `/dev/nvme0n1` или предполагать один физический диск.
- Архитектуры CPU и дистрибутивы поддерживаются согласно реально собранным и протестированным targets; не объявлять «любой Linux» до CI/qualification на заявленной матрице. Ubuntu — первичная платформа квалификации, а не единственная допустимая аппаратная конфигурация.

Любой provider обязан иметь контрактные тесты на отсутствие устройства, отсутствие драйвера/утилиты, изменившийся формат вывода, permission denied, stale samples, hot-plug/removal, несколько GPU и неоднородные GPU. Отсутствие capability не должно приводить к ложным нулям, panic или небезопасному повышению бюджета.

### 7.3 Ресурсные контуры и измерения

**Обязательное расширение после перекрёстного review:** регулятор host-wide, не process-local. Он обязан реагировать на суммарное изменение свободных ресурсов от любого процесса/службы (модель, браузер, IDE, игра, VM, контейнер, видеомонтаж, системная служба и т. д.); классификация PID не требуется для защитной реакции. Attribution нужна для диагностики, но управляющий сигнал — доступная ёмкость и pressure всей системы.

- Системная RAM: учитывать MemAvailable, swap-in/out, major faults, host memory PSI, cgroup memory.current/high/max и memory.events; критично отслеживать резкое падение доступной памяти и рост reclaim/swap/PSI, а не только среднюю загрузку. MemoryMax остаётся жёстким потолком, который adaptive не повышает.
- GPU/VRAM: отдельный контур по каждому устройству и стабильному UUID/PCI identity; измерять total/used/free VRAM, utilization, allocation pressure и скорость выделения. NVIDIA — NVML предпочтительно, nvidia-smi fallback; AMD — ROCm API/SMI. Текущая инвентаризация hardware_telemetry.rs умеет показывать used/total VRAM, но не является частым control loop и не доказывает per-process attribution. Если достоверной VRAM telemetry нет, GPU embedding не предполагает свободную VRAM: conservative cap или проверенный CPU fallback.
- Integrated GPU/unified memory может использовать ту же физическую RAM. Shared GPU memory и host RAM нельзя считать двумя независимыми ёмкостями или суммировать дважды; применяется наиболее ограничивающий бюджет.
- Любой резкий скачок MemAvailable/VRAM free, swap/PSI/reclaim или GPU allocation pressure должен запускать быстрый путь: немедленно запретить admission новых тяжёлых задач, затем изменить batch/concurrency на ближайшей безопасной границе. Длинное сглаженное окно не должно задерживать защитную реакцию.
- Рекомендуемые начальные candidate response targets для isolated qualification: обнаружить критический скачок и запретить новые тяжёлые задания ≤1 s при доступной telemetry; применить уменьшенный budget на ближайшей batch boundary ≤5 s. Это ещё не доказанные показатели и не release gate. Для риска OOM быстрее polling нужен admission guard до выделения памяти.
- Резерв 10% дополняется минимальным абсолютным headroom для RAM и VRAM: на малом GPU одного процента недостаточно. Для unified memory один общий headroom, без двойного учёта.
- CPU, RAM, VRAM, I/O и infrastructure saturation вычисляются независимо; итоговая admission/concurrency ограничивается самым узким контуром. Быстрое сжатие, медленное восстановление, hysteresis и fail-safe обязательны.

- **CPU:** учитывать нормализованную загрузку host относительно доступных CPU, потребление/квоту cgroup, CPU PSI, runnable pressure и CPU usage самого индексатора. Учитывать CPUQuota/cpu.max и CPUWeight; не трактовать CPUWeight как жёстный лимит.
- **Системная RAM:** учитывать MemAvailable, commit/overcommit при доступности, swap-in/out activity, major faults, host memory PSI, cgroup memory.current/high/max, memory.events и RSS индексатора. Отслеживать резкое падение MemAvailable и рост reclaim/swap/PSI даже при нормальной средней нагрузке. MemoryMax остаётся жёстким потолком; adaptive не может сам его повышать. При pressure уменьшать конкурентность, embedding batch и working-set budget, прекращать admission новых тяжёлых документов; начатые атомарные публикации безопасно завершать.
- **GPU/VRAM — отдельный обязательный контур:** мониторить каждый GPU/accelerator по стабильному device identity (UUID/PCI bus ID, где доступно), total/used/free VRAM, utilization, allocation pressure и скорость изменения выделений. NVIDIA: NVML предпочтительно, nvidia-smi fallback; AMD: ROCm SMI/API; другие платформы — поддерживаемый provider. Существующая инвентаризация hardware_telemetry.rs уже умеет показывать summary used/total VRAM, но не является частым polling/control loop и не доказывает per-process attribution. Если достоверная VRAM telemetry недоступна, GPU-dependent embedding не должен считать память свободной: conservative cap или проверенный CPU fallback, если разрешён.
- **Shared/iGPU memory:** учитывать, что integrated GPU/unified-memory устройства расходуют ту же физическую RAM. Не суммировать shared GPU memory и host RAM как независимые ёмкости; исключать двойной учёт. Для unified memory применять наиболее ограничивающий RAM/accelerator budget.
- **I/O:** учитывать per-device throughput/latency/queue и host+cgroup IO PSI, где доступны достоверные счётчики. io.weight — относительный приоритет, не абсолютная пропускная способность. io.max допускается только при надёжной идентификации backing device и отдельной проверке побочных эффектов.
- **Системные сервисы:** следить за задержками и saturation PostgreSQL, Qdrant, NATS и очередей. Если инфраструктура насыщена, уменьшать индексаторный бюджет, даже когда CPU host свободен.

Недоступные или недостоверные метрики не интерпретировать как нулевую нагрузку. Для критически важного измерения — fail-safe к минимальному безопасному бюджету/пауze новых задач, с явным статусом degraded и причиной.

**Model/session initialization is a separate admission phase:** model file size is not a proxy for ONNX session peak. Before constructing a native model/session, reserve a measured cold-load working set in the same weighted memory ledger used by files, AST, vectors and inference batches. Keep the temporary permit across cancellation while the native worker remains in flight. Release it only after a later valid host/cgroup resource sample can include the newly resident RSS; compare the underlying resource sample's capture time and resource-only validity deadline, not merely the later policy-publication timestamp or combined infrastructure-admission deadline. A permanent model permit would double-count resident memory after telemetry catches up; releasing immediately after `try_new()` creates a gap before the next sample. Cold first inference may also allocate a one-time workspace and must be reserved separately from steady-state batch coefficients. If the model/session has no qualified profile, use a conservative model-specific reserve or fail closed; never assume the ONNX artifact byte size is sufficient.

For the pinned Jina/FastEmbed 5.13.0/two-thread worktree profile, the current conservative inference estimate uses a 96 MiB one-chunk cold-first-inference reserve; after that first call it uses a 32 MiB per-call workspace base plus at least 96 bytes per padded `batch_size × max_model_tokens²` work unit. This shape-growth base is necessary because a later long sequence can allocate tens of MiB even when the first batch contained only short sequences. These are measured-profile-specific compiled calibration values, not universal defaults; a model/runtime/thread change resets calibration and must be requalified.

The pinned Jina profile has been measured at every supported ONNX intra-op thread count 1–8. Other code-embedder model names (currently multilingual E5 small/base) have no qualified cold-load/first-inference profile in this worktree. They may run in observe-only mode, but model load and each native inference call hold an explicit unknown-model reservation in the shared ledger so a transition to enforcement blocks new admission until a later valid RAM sample after the operation. An already-enforced run must fail closed before loading or inferring with an unprofiled model. Do not silently reuse Jina constants or replace the unknown state with a guessed model-size multiplier.

Within the MCP process, semantic retrieval queries and skill ranking must share the single `src/embed.rs` code-model session/cache; do not create a second `TextEmbedding` cache for the same configured model. Memory-card embeddings may share that session when the configured E5 model names match, while retaining their required `query:` / `passage:` prefixes. Maintenance and MCP remain separate processes: the maintenance in-process permit ledger does not atomically reserve MCP model memory; host-wide RAM telemetry observes it on the next sample. Treat this as a documented process boundary, not a system-wide shared semaphore.

The FastEmbed name-to-model mapping is canonical in `src/embed.rs::code_embedding_model()` and `memory_embedding_model()`; the indexer and MCP paths must reuse these functions rather than duplicating supported model-name switches.

### 7.4 Защищённый резерв и алгоритм

Параметр reserve_percent должен быть настраиваемым; первоначальное рекомендуемое значение — **10%**. Это резерв свободной ёмкости host сверх уже наблюдаемой нагрузки, а не вычитание 10 процентных пунктов из текущей загрузки и не обещание, что 10% физической RAM всегда свободны.

Для каждого ресурса вычислять:
1. физическую/эффективную ёмкость и статический cgroup hard cap;
2. текущую нагрузку остальных процессов и индексатора;
3. безопасный остаток после вычета reserve_percent;
4. пользовательский manual cap/minimum и инфраструктурные ограничения;
5. новый target budget, ограниченный hard cap.

Адаптация должна иметь сглаживание, hysteresis, минимальное время удержания, ограничение скорости изменения и отдельные пороги быстрого снижения/восстановления. При резком memory/IO pressure — быстрое снижение; восстановление — постепенно, чтобы избежать oscillation и starvation. CPU, RAM и I/O рассчитываются независимо; итоговая admission/concurrency ограничивается самым узким ресурсным контуром.

### 7.5 Как применять бюджет без нарушения целостности

Регулятор не должен убивать процесс, прерывать транзакцию, бросать in-flight embedding batch или менять cursor во время публикации. Новые лимиты применяются на безопасных границах: перед следующим файлом, inference batch, Qdrant/PG publication batch или очередной maintenance pass.

Должны динамически регулироваться:
- CPUQuota и относительный CPUWeight dedicated service cgroup;
- число одновременно обрабатываемых файлов/документов и inference workers;
- embedding batch size/byte budget и pacing между batches;
- per-pass file budget и пауза между проходами;
- I/O priority/weight и, только при доказанной безопасности, configured throughput cap.

Фиксированные file-count limits остаются защитным максимумом, но не единственным бюджетом: обязательно учитывать bytes, chunks, vectors и estimated/observed working-set memory. Существующий sequential worker можно оставить как baseline; нельзя вводить конкурентность только ради использования свободного CPU без отдельного proof корректности, fairness и memory bounds.

### 7.6 Fairness, fail-safe и observability

- Не допускать starvation проектов/namespace; сохранять ротацию и durable cursor.
- Если пользователь задаёт manual mode, adaptive controller не может превысить его cap.
- При недоступности метрик, ошибке применения cgroup/systemd лимита или несовпадении effective и requested budget — fail-safe, журналирование и явный degraded state; не делать вид, что лимит применён.
- Отображать mode, configured caps, effective budgets, reserve, measured host/cgroup usage, pressure, reason for throttling, controller decision, last update и control errors.
- Логировать историю решений с timestamp и измерениями, чтобы доказать отсутствие oscillation и необоснованного throttling.

### 7.7 Перекрёстное совещание по ролям и принятые решения

Это архитектурное review выполнено одним внешним исполнителем, который последовательно выступил в независимых экспертных ролях. Это не выдаётся за голосование реальных отдельных сотрудников или независимый внешний аудит. Каждая роль оспаривала предположения других ролей; итоговые решения ниже обязательны для реализации.

| Роль | Возражение/вопрос к другим ролям | Решение после перекрёстного обсуждения |
|---|---|---|
| Архитектор систем | Регулятор только по PID индексатора пропустит скачок от чужого процесса. | Управление host-wide по свободной ёмкости и pressure; attribution только для объяснения. |
| Linux/cgroups/SRE | CPUWeight и io.weight не являются hard caps; изменение cgroup лимитов может не сработать или примениться не к тому процессу. | Проверять requested vs effective values; CPUQuota/memory.max — hard bounds, веса — относительные приоритеты; ошибка применения переводит controller в degraded/fail-safe. |
| GPU/ML runtime | Загрузка модели может мгновенно занять VRAM; опрос раз в несколько секунд может прийти после OOM. Integrated/unified memory может делить RAM и VRAM. | Отдельная per-device VRAM telemetry и pre-allocation admission guard; быстрый watcher + безопасная граница batch; unified memory учитывается один раз как общий pool. |
| Performance/queueing | Слишком быстрый feedback по шумным метрикам создаст oscillation и снизит throughput; только длинное сглаживание опоздает при скачке. | Два контура: быстрый аварийный detector и медленный сглаженный optimizer; fast decrease, slow increase, hysteresis, rate limits. |
| Data consistency/indexer | Нельзя останавливать процесс посреди PG/Qdrant publish или сбрасывать cursor ради освобождения RAM. | Throttle admission и следующую batch boundary; in-flight atomic publication и durable cursor завершаются по существующему протоколу. |
| Security/isolation | Пользовательские проценты не должны позволять обойти hard memory ceiling или управлять чужими cgroups. | Config validation, least privilege, allowlisted service cgroup, hard caps неизменны; никакого произвольного PID control. |
| UX/operator | Один общий «процент нагрузки» непонятен: 30% CPU не говорит, сколько RAM/VRAM осталось. | Отдельные ручные caps CPU/RAM/VRAM/I/O, отдельный reserve, режим и причины throttling; показывать effective budget и pressure. |
| QA/independent acceptance | Демонстрация на CPU не доказывает поведение на VRAM, внезапной RAM allocation, missing telemetry или service failure. | Отдельная fault matrix: sudden RAM/VRAM allocation, arbitrary competing process, telemetry loss, OOM/PSI, cgroup apply failure, unified memory, fairness and recovery. |

**Согласованный принцип:** индексатор уступает ресурсы всему компьютеру. Внезапная потребность другого приложения имеет приоритет над скоростью индексации. Регулятор не пытается управлять чужими приложениями или завершать их; он управляет только собственным budget и admission. Ни одна роль не поддержала немедленное динамическое повышение hard MemoryMax/VRAM allocation cap: это небезопасно без device-specific admission proof.

### 7.8 Квалификация

Межролевое согласование интеграции с существующей графической панелью, перекрёстные возражения, принятые решения, фазовая карта реализации и acceptance matrix закреплены в `docs/RESOURCE_GOVERNOR_DASHBOARD_INTEGRATION_DESIGN.md`. Этот документ является обязательным архитектурным дополнением к разделам 7.1–7.8; при конфликте не ослаблять более строгие требования безопасности/целостности.

Перед включением по умолчанию доказать в изолированном окружении:
- ручные CPU/RAM/I/O caps действительно соблюдаются;
- adaptive mode расширяется при снижении нагрузки и сжимается при росте;
- reserve сохраняется в пределах погрешности измерений;
- быстрый memory/IO pressure вызывает безопасную реакцию;
- нет oscillation, starvation и голодания других проектов;
- cursor, PG/Qdrant atomic publication, idempotency, retry и recovery не нарушаются при изменении лимитов;
- throughput, latency, recall, coverage, correctness и peak RSS измеряются одновременно;
- тесты на недоступные/поддельные метрики, cgroup v1/v2 mismatch, quota update failure и service restart завершаются fail-safe.

Пока эти proofs не пройдены, feature остаётся opt-in/NOT_IMPLEMENTED; существующие статические cgroup hard caps сохраняются. Нельзя объявлять adaptive resource management готовым по наличию конфигурационного поля или одного успешного CPU теста.

## 8. Обязательный workflow агента-разработчика

Для любой задачи, затрагивающей indexer, retrieval, Qdrant, PostgreSQL indexing, chunking, queue, recovery, performance, benchmark или observability, агент обязан:

1. Прочитать этот документ и config/indexer_world_class_targets.toml.
2. Прочитать Skill и Tracker.
3. До изменения кода перечислить затронутые контуры и применимые нормативы.
4. Сохранять все более строгие существующие пороги. При конфликте config и code constants указать точные источники и не выбирать молча.
5. Обновить тесты/proofs/manifests, которые обеспечивают изменяемое требование. Текстовое описание не заменяет machine-readable gate, если он нужен.
6. До оптимизации получить baseline; сравнивать только одинаковые workload/hardware/config/quality.
7. Использовать только изолированные test harnesses. Не нагружать production PostgreSQL/Qdrant и не запускать тяжёлые тесты во время maintenance/indexing/release lock.
8. Публиковать результаты с revision/source SHA, artifacts, samples, workload, hardware, concurrency, cache state, offered/achieved throughput, percentile methodology и errors.
9. Выполнять correctness, completeness, isolation, recovery и resource non-regression proofs.
10. Обновлять Tracker и implementation docs после существенного результата. Нет доказательств — NOT_YET_BASELINED/BLOCKED, не PASS.
11. До acceptance провести восемь перспектив аудита по Skill, исправить замечания и повторить затронутые proofs.
12. Не заявлять world top-1 без воспроизводимого head-to-head по правилам раздела 3.

**Стоп-условия:** любой leakage, wrong owner, duplicate global ID, lost acknowledged update или false healthy — FAIL. Неполная выборка/качество/workload — INCONCLUSIVE. Регрессия или неизмеренный затронутый контур — stage acceptance BLOCKED. Активная maintenance/indexing/release lock или contamination risk — тяжёлые тесты запрещены. Конфликт source of truth, hardcoded/config threshold или stale evidence должен быть зарегистрирован, а более строгий guard сохранён.

## 8. Известное расхождение config/code

На 2026-11-08 config/observability.toml и src/observe/observe_sla_metrics.rs::profile_thresholds_json задают разные cold/hot таблицы:

- config runtime cold: p50 2, p95 12, p99 13, max 15 ms;
- source-generated cold_live_table: p50 2, p95 4, p99 6, max 10 ms;
- config runtime hot: p50 1, p95 1, p99 2, max 5 ms;
- source-generated hot_live_table: p50 1, p95 2, p99 3, max 5 ms.

Возможно, это runtime alerts и отдельная aspirational display table, но семантика не смоделирована явно. Не считать таблицы взаимозаменяемыми и не переписывать молча. Follow-up engineering: ввести единый typed/configured source of truth с явными именами runtime SLO, live readiness, qualification target и stretch target; синхронизировать dashboard/API/tests. До исправления discrepancy открыто; более строгий установленный guard сохраняется для одного и того же контура.

## 9. Change control

Изменение этого стандарта или machine-readable config должно указывать класс статуса (floor/target/stretch/reference/measured), rationale и source/owner approval, сохранять предыдущие значения в history, перечислять затронутые code/manifests/dashboard/tests. Target нельзя превращать в release gate без явной реализации и gate wiring. Нельзя понижать строгий threshold без явного решения владельца и доказательства изменения workload definition.

## 10. Safe evolution индексатора и зависимостей

Обновляемость является частью correctness индексатора. Исходный файл может не измениться, а результат индексации — измениться из-за новой версии Amai, parser grammar, chunker, tokenizer, embedding-модели, ONNX Runtime, схемы payload или Qdrant. Поэтому SHA-256 исходного файла сам по себе недостаточен для определения актуальности индекса.

### 10.1 Канонический fingerprint индексирующего pipeline

До допуска параллельных поколений индексатор должен иметь machine-readable, детерминированный и сохраняемый pipeline_fingerprint. Его состав как минимум охватывает семантические входы:

- source-selection policy и её версия/digest;
- language detection, parser engine и точные версии grammar для каждого языка;
- AST projection, extraction rules, normalization и chunking алгоритмы/параметры;
- tokenizer library и digest полного tokenizer artifact set (vocabulary, merges/config/special tokens);
- embedding model: immutable upstream repository commit/revision, SHA-256 каждого ONNX/auxiliary model file, pooling, normalization, query/document prefixes, truncation/max sequence length и выходная размерность;
- vector contract: dimension, distance metric, payload schema, metadata schema и правила формирования point IDs;
- версии/контракты PostgreSQL persisted schema, Qdrant collection/index parameters и Edge Cache SQLite schema, если соответствующая версия меняет чтение/запись или восстановление;
- exact dependency/build identity, влияющая на semantic output или persisted/wire contract: FastEmbed, tokenizers, Tree-sitter и grammar crates, ONNX Runtime/native providers, qdrant-client, Rust toolchain и feature set.

Не-semantic runtime tuning (CPU quota, threads, batch size), если он доказанно не изменяет результат, фиксируется отдельно как execution profile и сам по себе не требует полной переиндексации.

Fingerprint вычисляется из канонической сериализации; порядок map/list, defaults и normalized values должны быть детерминированы. Alias/label модели не заменяет digest её содержимого. Нельзя ссылаться на mutable main, плавающий tag или автоматически загружаемый latest без сохранённого immutable revision и artifact hashes.

### 10.2 Persisted provenance и обнаружение устаревших документов

Каждое активное поколение документа/чанков должно сохранять как минимум:

- source revision: canonical path + source SHA-256 + byte count;
- pipeline fingerprint;
- index generation ID и generation schema;
- vector contract/model artifact digest;
- timestamp/status последней полной проверки поколения.

Тот же fingerprint закрепляется в full-reconciliation snapshot, queue manifest/cursor, Qdrant payload и recovery/cleanup evidence. При любом mismatch worker обязан отличить source-only change от pipeline-only change и определить affected scope. Если source SHA прежний, но pipeline fingerprint другой, документ считается stale и попадает в bounded reindex queue. Изменение parser/chunker/tokenizer/model не должно оставлять старые chunks/vectors «актуальными» только потому, что файл не менялся.

Unknown/missing legacy fingerprint трактуется как legacy/unknown, а не как доказанное совпадение. До завершения backfill/reindex старое поколение сохраняется и явно маркируется; destructive cleanup по одному лишь отсутствию новой версии запрещён.

### 10.3 Версии моделей и внешних артефактов

Cargo.lock pin-ит Rust crates, но не обязательно фиксирует содержимое внешней модели. Для каждого model artifact требуются repo ID + immutable revision/commit + SHA-256 model files + tokenizer files + declared dimension + preprocessing/postprocessing contract. Download должен быть проверен по ожидаемым digest до первой загрузки в runtime. Уже проверенный artifact хранится в контролируемом content-addressed/local cache; запуск не должен незаметно подменять его новой версией из upstream.

Для обновления FastEmbed, tokenizer, Tree-sitter grammar, ONNX Runtime/native provider или Qdrant/PostgreSQL client/server выполняется отдельный upstream/security review. Изменение semver, changelog или успешная компиляция не доказывают сохранение semantic output и persisted-data compatibility. Semantic-impact change increments pipeline fingerprint; non-semantic change может оставить его прежним только при наличии доказательства и записи в compatibility manifest.

В текущем Amai это подтверждено локальным аудитом: active code model alias = jina_base_code, current cached upstream revision = 516f4baf13dec4ddddda8631e019b5737c8bc250, но FastEmbed 5.13.0 получает модель через built-in model_code и hf-hub default revision main; Amai пока не фиксирует этот commit и не проверяет expected file hashes. Из кэшированного ONNX и tokenizer набора вычислены текущие SHA-256, но это только forensic baseline, не enforced pin. Дополнительный implementation trap: в FastEmbed 5.13.0 UserDefinedEmbeddingModel initialization использует available_parallelism() и не принимает обычный explicit intra-op thread setting; нельзя переходить на него без сохранения Resource Governor / CodeEmbedderSlot thread policy. Полная inventory и exact hashes: notes/INDEXER_SAFE_EVOLUTION_ARCHITECTURE_AUDIT_20261113.md §2.3.

Current built-in cache may resolve a different upstream main revision on a clean installation while an existing local cache continues with its stored ref. Therefore equal model aliases across hosts are not sufficient model identity. An artifact registry must pin both immutable repository commit and each ONNX/tokenizer/config file digest, then load exactly these bytes.

### 10.4 Новое поколение и безопасная переиндексация

Переиндексация с новым semantic fingerprint не должна перезаписывать действующие vectors/metadata на месте. Она должна быть generation-aware:

1. Зафиксировать old active generation, fingerprint, physical Qdrant collection, schema/config versions и recovery point; проверить backup/restore и свободный ресурсный бюджет.
2. Применить только backward-compatible expand migration PostgreSQL/metadata contracts. Старые readers/writers продолжают работать с прежним активным поколением.
3. Создать изолированное candidate generation и vector collection/contract. Point-ID/ownership identity обязан различать old и new generations (включать generation identity либо использовать эквивалентную физически изолированную схему). Нельзя пытаться вставить новый embedding под старый InsertOnly point ID и нельзя смешивать разные embedding spaces/dimensions в одном поисковом контуре.

Current Qdrant code collection is configured with one unnamed dense vector (VectorParamsBuilder, no named vector selector). Qdrant supports two valid migration shapes: add a separate named vector and backfill it on the same points, or build a separate physical collection and atomically switch its alias. The latter is the preferred initial candidate for the current unnamed-vector contract unless a separate review proves named vectors materially simpler/faster. Qdrant alias operations are atomic only inside Qdrant; they do not atomically commit with PostgreSQL. Prefer immutable generation physical collection identity in PostgreSQL and explicit durable cross-store transition state. Do not treat a successful Qdrant alias swap as a PG+Qdrant transaction.
4. Выполнять bounded, resumable, idempotent backfill с durable checkpoint, rate limits и Resource Governor admission. Повторный запуск после остановки не дублирует владельцев и не пропускает документы.
5. Проверить coverage и parity: source SHA, parser/chunk counts, vector dimensions/finite values, unique ownership, PG↔Qdrant point-ID set, payload/schema version, ACL/RLS, stale/orphan counts и независимый semantic golden set/Recall. Empty/partial generation не может стать active.
6. Переключать readers через один проверяемый canonical active-generation pointer/contract. Query embedding model и indexed vectors обязаны иметь один fingerprint. Нельзя выполнять запрос новой моделью к старому поколению или смешивать результаты несовместимых поколений в одном ranking без явно квалифицированного compatibility adapter.
7. Сохранить old generation и прежние model artifacts на весь rollback window. Старое поколение удаляется только отдельным audited cleanup после доказанного отсутствия readers, завершения rollback window и проверенного backup/restore. Если миграция данных не обратима, должен быть заранее определён forward-fix/restore, а не обещан фиктивный binary rollback.

Сохранённые старые vectors сами по себе не означают, что старое поколение пригодно для rollback: после cutover текущие файлы могут обновляться, и old generation становится stale. Во время rollback window необходимо либо dual-write/update старого и нового поколений, либо иметь durable source-change log/watermark с доказанным replay, либо перед возвратом выполнить bounded full catch-up old generation из текущего source inventory. Cutback запрещён до доказательства freshness, parity и query/model compatibility. Если catch-up невозможно гарантировать, заранее определить forward-fix вместо обещания мгновенного rollback.

Cross-store publication старого/нового поколения (PostgreSQL, Qdrant physical collection/alias, Edge Cache) должна иметь durable transition state и replay/recovery semantics. Нельзя полагаться на последовательность независимых RPC без единого commit/active-generation contract. PostgreSQL остаётся canonical authority; Qdrant и Edge Cache — versioned projections.

**Amai evidence-graph interaction:** ami.code_documents and ami.code_symbols participate in canonical evidence capture/audit triggers in sql/000_bootstrap.sql. Inserting a candidate code_documents row or candidate symbol during backfill can create canonical evidence nodes; updating/deleting current rows can mark prior evidence stale/audited. Candidate-generation storage must be isolated from these canonical mutation triggers. Keep stable source/document identity (and its canonical evidence reference) separate from versioned parser/chunk/symbol/vector representations. Define an explicit promotion-time evidence projection/update with its own idempotency and transaction semantics; never temporarily disable the existing evidence triggers or let discarded candidates become canonical evidence. Retrieval/document/symbol/chunk SQL readers, status counts, dashboard/observe and least-privilege grants must all be active-generation-aware.

### 10.5 Compatibility matrix и rollout

Для каждого существенного update записывается matrix: old app + old schema; new app + old schema; new app + expanded schema; old reader + expanded schema; candidate reader + old active generation; candidate reader + new generation. Неподдерживаемые сочетания явно fail-closed. До переключения проверяются worker drain/shared workload lock, mixed-version behavior, migration idempotency, rollback order, config defaults, service protocols и API/tool contracts.

Rollout: pin artifact → preflight → backup/restore rehearsal → expand → canary candidate generation → bounded backfill → replay/catch up source changes after snapshot → verify full registered-scope coverage → verify → drain/fence old writers/readers as required → switch active generation → observe → contract/remove legacy only after rollback window and rollback-freshness obligation are resolved. Stop conditions включают рост errors/queue age, missing/duplicate vectors, несовпадение fingerprints/dimensions, ACL regression, out-of-budget pressure, incomplete backfill, unavailable/omitted registered roots, source drift after the candidate watermark and semantic-quality regression. При stop старое active generation остаётся доступным, но его freshness после cutover must be explicitly maintained or re-established before rollback.

### 10.6 Обязательная update proof matrix

До признания update безопасным automated proof обязан проверять interruption/resume/idempotency и failure injection как минимум:

- после schema expand, во время backfill и после его завершения;
- после части Qdrant inserts, при Qdrant unavailable/no quorum, при потерянном PG commit acknowledgement;
- до и после active-generation switch, при рестарте между switch и cleanup;
- rollback/forward-fix с новыми записями, когда старый бинарник уже не может читать новый schema;
- model artifact digest mismatch, missing tokenizer/model files, parser grammar drift, dimension/payload mismatch;
- mixed old/new readers и query-вектор с несовместимым поколением;
- Edge Cache invalidation/rebuild, restore из backup, resource pressure и bounded recovery.

Proof manifest фиксирует exact old/new source/build/schema/config/model/tokenizer digests, DB/Qdrant versions, corpus/fixture, commands, checkpoints, failure cases и результаты. Performance/semantic сравнение проводится на одинаковом corpus и golden queries, отдельно для parser coverage, chunk fidelity, Recall/precision, p50/p95/p99, throughput, queue age, RSS/CPU и recovery duration.

### 10.7 Текущий аудит — известные gaps (2026-11-13)

В inspected worktree обнаружены ограничения, которые нельзя скрывать за общим safe-evolution standard:

- CodeIndexSnapshot хранит source revisions и path_policy_sha256, но не общий semantic pipeline fingerprint; queue manifest/cursor также не доказывают model/parser/chunker identity.
- В ami.code_documents.metadata есть JSON metadata, но в просмотренном пути сохранения не обнаружен обязательный immutable pipeline/model artifact fingerprint. Отдельные document rows поэтому не дают доказуемого ответа, каким именно parser/model artifact создано текущее поколение.
- CodeEmbedderSlot различает model alias и intra-op threads для process cache, но это не persisted identity индекса.
- Текущий FastEmbed model path принимает имя supported model/repository; в просмотренном vendor/fastembed-5.13.0 path pull_from_hf(model_code, ...) не передаёт явный immutable revision/commit или ожидаемые digest model/tokenizer files. Cargo.lock не pin-ит сами скачиваемые model weights.
- Текущий point-ID ownership/InsertOnly proof защищает от перезаписи существующего ID; это полезный safety invariant, но future side-by-side model/parser generations требуют generation-aware IDs/ownership and active-generation routing. Нельзя просто обновить модель и переотправить тот же ID.
- CodeIndexQueueManifest reuse также не включает semantic pipeline identity; unchanged source SHA + unchanged path policy позволяет повторно использовать queue snapshot после parser/model/config semantics change.
- Current retrieval checks query vector length only (768 here), not the embedding-space fingerprint. A different 768-dimensional model can pass the dimension guard and silently rank against incompatible stored vectors.
- Current code Qdrant collection is an unnamed single-vector collection. Qdrant supports named-vector migration too, but current application query/write calls do not select a vector name.
- Current document path has UNIQUE(namespace_id, relative_path) and replace_document_index destructively replaces symbols/chunks. It is a single-generation assumption and cannot carry old and candidate document/chunk state side-by-side in those same rows during blue/green backfill.
- Current local Jina cache forensic baseline: repo commit 516f4baf13dec4ddddda8631e019b5737c8bc250; ONNX SHA-256 63363fc178428b74620c6f3780cbc7191883fa5c7f84c0945c45eb5c4256733b; tokenizer SHA-256 b01c78a902aa4facb2f47f95449f48e2f7bbfea5d2472ee2f6ce92323c6f86e5; remaining config/tokenizer digests are recorded in notes/INDEXER_SAFE_EVOLUTION_ARCHITECTURE_AUDIT_20261113.md. These observed hashes are not checked by runtime.
- Naively switching to FastEmbed 5.13.0's UserDefinedEmbeddingModel for revision pinning would currently select available_parallelism() for ONNX intra-op threads rather than Amai's explicit per-budget thread count. Loader implementation must preserve CPU/RAM/GPU policy and cancellation semantics.
- A retained rollback generation becomes stale after current sources change unless dual-written, replayed from a durable change log/watermark or caught up from a new full source snapshot before rollback. This is an explicit open design decision, not an assumed property of retaining vectors.

Это OPEN ARCHITECTURE/IMPLEMENTATION GAP, не текущий PASS. До реализации pipeline fingerprint, pinned model artifacts, generation-aware publication/read path, resumable migration and mixed-version proof нельзя считать безопасное semantic upgrade/reindex поддержанным. Текущие point-ID/lifecycle proofs не закрывают эту задачу; их scope остаётся прежним.

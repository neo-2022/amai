# Amai Resource Governor — согласование интеграции с графической панелью

**Статус:** архитектурное решение APPROVED FOR PHASED IMPLEMENTATION; Phase 0 read-only telemetry/dashboard slice IMPLEMENTED AND LOCALLY VERIFIED; Phase 1 host CPU counters + NVIDIA NVML per-device provider IMPLEMENTED IN SOURCE AND LIVE-TESTED; 1-second sampler and policy-state persistence IMPLEMENTED IN SOURCE BUT NOT YET ADOPTED BY THE RUNNING RELEASE; Phase 2 deterministic CPU/RAM/per-device-VRAM budget policy IMPLEMENTED AND LOCALLY TESTED IN OBSERVE-ONLY MODE, with infrastructure saturation probes still missing; CUDA EP unavailable and FastEmbed CUDA session not configured; ROCm provider and Phase 3 control backend NOT IMPLEMENTED; runtime enforcement NOT ENABLED.

**Область:** общий источник телеметрии, Resource Governor, индексатор кода и существующая графическая панель Amai.

**Граница полномочий:** этот документ фиксирует независимое экспертное рассмотрение внешнего исполнителя по прямому поручению владельца проекта. Оно не является протоколом голосования внутренних аккаунтов/агентов Amai и не меняет их роли, задачи или ownership.

## 1. Цель и продуктовый контракт

Объединить наблюдение и управление ресурсами через общий hardware-independent provider contract. Панель и Resource Governor должны потреблять одни и те же нормализованные измерения, но иметь независимые циклы обновления. Панель отображает фактическое состояние и объясняет решения; она не является control plane и не должна быть открыта для работы защиты.

Регулятор — best-effort потребитель ресурсов хоста. Любая другая программа или служба, влияющая на доступные CPU, RAM, GPU memory, I/O или насыщение инфраструктуры Amai, учитывается при расчёте бюджета. Регулятор не управляет чужими процессами и не завершает их. Это host-observation boundary, а не атомарная admission coordination между сервисами: `DynamicMemoryBudget` и pending native-work permits индексатора локальны процессу maintenance worker; MCP/stack embeddings видны через host `MemAvailable` на следующем sample, но не резервируются этим in-process ledger. Если pressure tests покажут необходимость координации между собственными Amai services, требуется отдельный единый lease broker/source of truth, а не второй независимый governor.

**Service-budget ownership:** the published `resource-governor-policy.json` is the maintenance/indexer worker's decision and is currently consumed by the dashboard as read-only presentation. Its `cpu_budget_cores` must not be reused by MCP or observe as a second service entitlement: that would allocate the same indexer-scoped CPU share multiple times. MCP and observe each have their own process-local embedding cache/semaphore (one active call per process), and can therefore execute one native embedding operation simultaneously across processes. The observe consolidation sweep can embed up to 100 cards per batch (each text capped at 2,000 characters); MCP embeds a newly created card or one search query. These local gates do not share E5 model sessions or memory reservations, and do not qualify E5 cold-load/batch memory. Host telemetry observes their combined pressure on later samples and allows maintenance to reduce its own subsequent work; it does not dynamically throttle MCP or observe. Any future coordinated allocation across maintenance, observe and MCP must be designed as one shared atomic per-service budget/lease authority with fairness and freshness semantics, not by reading the dashboard policy file or adding a second local governor.

**File-read admission:** the maintenance indexer's per-file memory permit must cover the actual opened source descriptor, not only the earlier inventory size. The governed reader reserves `4 × observed_source_bytes + 64 KiB` (including its fixed read buffer) and grows the same permit before extending its owned byte buffer; Edge Cache repair uses the same rule because its snapshot hash/size check happens after reading. The permit then remains live through analysis, vector reservation and publication. A denied source growth aborts that file/repair read rather than continuing with unreserved bytes. This is an in-process admission guarantee only; it does not coordinate separate indexer processes.

**Manual CLI / direct API scope:** `amai index project` enters `indexer::index_project()`, which uses `CodeEmbedderSlot::default()` and does not attach the maintenance worker's `IndexResourceBudget`. The same direct API is also called by `external_benchmark`. The shared `automatic-code-index-refresh.lock` prevents overlapping maintenance/CLI/benchmark indexer jobs, but it does not transfer the maintenance process's dynamic CPU/memory/I/O admission or Jina cold-load enforcement. To prevent a silent future bypass, the common direct API loads and validates `config/resource_governor.toml` before acquiring the workload lock or starting index work. The direct `CodeEmbedderSlot` then re-reads and validates the same canonical policy at each file, Edge Cache repair, inference, stale-cleanup page/document and final metadata-update boundary. Missing/invalid policy fails closed; `enforcement_enabled=true` rejects the next unmanaged work boundary; `enforcement_enabled=false` permits the path only as an explicit operator/benchmark route and emits a warning that no maintenance budget is attached. A unit regression flips the canonical policy from observe-only to enforced while a slot is alive and verifies that its next admission boundary rejects work. A file/publication or single-document cleanup transaction already admitted when the policy changes is allowed to finish its current consistency-critical unit; the next file/repair/inference/cleanup boundary is rejected. This is not instantaneous cancellation or an atomic transaction with policy-file replacement. No benchmark exception or environment-variable override is provided because the same direct API can still consume host, PostgreSQL and Qdrant resources. This guard is not dynamic Resource Governor integration: before direct entrypoints can run under enforcement as a managed workload, they must be routed through the governed worker or receive the same authoritative sampler/decision/admission contract. `resource-governor-policy.json` remains dashboard presentation, not a lease, and no second local governor is permitted as a shortcut.

**Qdrant orphan-cleanup replay:** the supervised maintenance replay worker receives the same `Arc<RwLock<IndexResourceBudget>>` published by the one Resource Governor sampler; it does not load dashboard JSON or create a second policy. In observe-only mode (`enforced=false`) its existing marker retry/fairness schedule is unchanged. When enforcement is active, a stale snapshot, poisoned budget lock or closed `heavy_task_admission_open` pauses admission of a new replay pass and polls again after one second. The currently admitted bounded pass is allowed to finish its consistency-critical marker operations (at most 16 selected markers and a 60-second pass timeout); durable markers remain queued on failure. This is an admission gate, not a byte reservation or a separately allocated CPU share. The production loop wraps its lazy pass future in the same `run_qdrant_cleanup_pass_if_admitted()` helper exercised by tests: a closed/stale/poisoned enforced snapshot drops the future before it can connect to PostgreSQL, while an already admitted bounded pass is allowed to drain. The deterministic regression test closes the gate during an in-flight pass, verifies the admitted pass completes, verifies no subsequent pass is polled while closed, and repeats 128 close/open transitions. This is not a real-service pressure soak and does not qualify the governor's sensor accuracy or host-wide cross-process atomicity. The worker still uses the existing queue-cursor lock and per-document PostgreSQL advisory lock, so replay remains independent of the full code-index refresh pass without racing same-document publication.

Обязательные режимы: `manual` и `adaptive`. Ручные caps — верхние границы adaptive режима. Начальный adaptive reserve — 10%, пользователь может изменить его; абсолютные минимальные запасы RAM и VRAM являются необязательными операторскими floors (по умолчанию отключены), чтобы не переносить workstation-sized значения на малый VPS. CPU, system RAM, VRAM каждого GPU, I/O и PostgreSQL/Qdrant/NATS saturation рассматриваются раздельно.

## 2. Состояние существующей реализации (аудит до изменений)

- `src/hardware_telemetry.rs` содержит `MachineSummary` и `AcceleratorSummary`; текущая сводка CPU/RAM/дисков/GPU кэшируется до 60 секунд (`MACHINE_SUMMARY_CACHE_TTL_MS`).
- Dashboard inventory по-прежнему использует `nvidia-smi` и кэш до 60 секунд. Дополнительно `src/resource_governor.rs` теперь имеет отдельный прямой NVML adapter через `libnvidia-ml.so.1`: стабильный device UUID, имя, total/used/free VRAM и GPU/memory utilization по каждому устройству. Он не использует dashboard cache и не трактует ошибочные/отсутствующие поля как ноль. Live test на текущем хосте прочитал NVIDIA GeForce RTX 4070 Ti SUPER и все per-device поля. Это подтверждает работоспособность provider на данном хосте, но ещё не полную qualification/hotplug/fault matrix.
- ROCm provider сейчас не обеспечивает доказанную per-device VRAM картину: текущий код извлекает агрегированные/первые найденные поля и оставляет total/used VRAM пустыми.
- `src/dashboard/dashboard_payload.rs` вызывает `collect_machine_summary()`; `src/dashboard/dashboard_runtime_support.rs` формирует CPU, RAM, disk и accelerator cards; `src/dashboard/dashboard_template.html` отображает `machine_cards`.
- Dashboard и maintenance worker — отдельные процессы/services. Поэтому cgroup snapshot, собранный внутри dashboard, относится к cgroup самого dashboard process и не может называться лимитом indexer service. Для целевого governor service effective cgroup limits должны собираться самим worker/controller или читаться из явно идентифицированного target cgroup с проверкой принадлежности и permissions.
- MCP/stack и maintenance worker также являются отдельными процессами. Внутри MCP semantic retrieval и skill ranking используют один `src/embed.rs::EMBEDDER_CACHE`, чтобы не держать два ONNX session/thread pools для одного `code_embed_model`; `embed_memory_texts()` повторно использует эту сессию, если `memory_embed_model` — тот же E5, сохраняя `query:`/`passage:` prefixes. Разные модели сохраняют отдельные сессии. Все MCP FastEmbed native load/inference вызовы выполняются через `tokio::task::spawn_blocking` за одним process-local semaphore permit; permit переносится в blocking closure и остаётся занят при отмене вызывающей async future, пока native worker реально не завершится. Permit приобретается до копирования batch input, поэтому ожидающие вызовы не создают дополнительные owned copies больших batch-ов. Кеш сессии идентифицируется парой `(model_name, intra_threads)` и пересоздаётся при изменении любого компонента. Это локальная защита executor/cache, а не Resource Governor memory lease: она ограничивает только параллелизм native embedding в конкретном MCP process и не создаёт cross-service atomic reservation. Maintenance host telemetry видит суммарный host pressure на следующем sample, но его process-local permits не являются cross-service lock.
- MCP uses `embedding_intra_threads()` (operator environment cap/default), while maintenance `CodeEmbedderSlot` projects the currently published indexer CPU budget through `embedding_intra_threads_for_budget()`. This is an intentional ownership boundary: do not feed maintenance's indexer-scoped CPU budget into MCP as a second entitlement. The policy JSON is dashboard presentation, not a service-to-service lease API. A future shared Amai multi-service CPU/memory allocation requires one atomic broker/policy source with explicit per-service shares and leases.
- Dashboard inventory полезен для UI, но его 60-секундный cache не является аварийным control feed. Прямой NVML provider отделён от inventory. В source добавлен 1-second sampler в maintenance worker, сохраняющий общий нормализованный snapshot в `state/maintenance/resource-governor-telemetry.json`; он ещё не работает в текущем production/active release, потому что бинарник не обновлялся. До измерения polling overhead и fault/hotplug matrix NVML остаётся read-only telemetry, не разрешённым control input.
- Maintenance code-index worker — отдельный thread с bounded pass и durable cursor. В `src/maintenance.rs` cursor сохраняется после индексирования batch; cross-store publish/commit нельзя прерывать. Существующий `batch_files` — фиксированный лимит числа файлов, а не динамический resource budget. Новый 1-second sampler пока только пишет telemetry; он ещё не меняет file/inference budget и не управляет service cgroup.
- `amai-maintenance.service` имеет статические systemd properties (`CPUQuota`, `CPUWeight`, `Nice`, I/O scheduling); текущая конфигурация не является adaptive governor. Нельзя считать `CPUWeight` или `io.weight` абсолютным лимитом.

## 3. Межролевое рассмотрение

Рассмотрены восемь независимых экспертных перспектив. Это аналитические роли одного внешнего исполнителя, не отдельные реальные участники.

### 3.1 Системный архитектор

**Вывод:** один versioned normalized resource snapshot и общий набор provider contracts; два независимых потребителя — governor и dashboard. UI не является источником данных для governor.

**Решение:** выделить `ResourceProvider`, optional `AcceleratorProvider`, `ControlBackend`, `CapabilityReport` и timestamped `ResourceSnapshot`. Разделить inventory telemetry и fast pressure telemetry по freshness/latency contract, но не дублировать несовместимые семантики измерений.

### 3.2 Linux / cgroups / SRE

**Риск:** host totals без cgroup/ancestor limits могут завысить доступную мощность; container namespace и права могут ограничить наблюдение/управление. PSI и `MemAvailable` дают более полезные сигналы давления, чем один процент занятой RAM.

**Решение:** измерять host и process cgroup отдельно; effective capacity вычислять по наиболее строгим host/cpuset/ancestor/container/service caps. cgroup v2 — первый полноценный backend; cgroup v1, systemd-less и restricted container — отдельные capability profiles. Если безопасное управление невозможно, `observe-only`/`degraded`, не ложный PASS.

### 3.3 GPU / ML runtime

**Риск:** наличие GPU в inventory не доказывает наличие свежего free-VRAM telemetry. Интегрированная GPU может делить system RAM; нельзя считать её память независимым пулом. Текущий ROCm path не доказывает per-device usage.

**Решение:** идентифицировать каждое устройство стабильным UUID/PCI identity; собирать total/used/free, utilization и provider timestamp. NVML предпочтителен для NVIDIA, ROCm API/provider — для AMD; CLI fallback допускается только после latency/semantics qualification. Для shared/unified memory учитывать единый физический pressure budget без двойного счёта. Неизвестная VRAM не равна нулевой загрузке.

### 3.4 Производительность / очереди

**Риск:** 60-секундный dashboard cache пропускает резкие скачки; слишком частый subprocess polling может сам стать нагрузкой. Среднее сглаживание запаздывает при emergency pressure.

**Решение:** fast detector с отдельным измеренным polling path и pre-allocation admission guard; быстрый спад бюджета, медленное восстановление, hysteresis/rate limits. Dashboard refresh независим. Кандидатные цели ≤1 s для обнаружения/закрытия admission и ≤5 s до применения на безопасной границе остаются целями до изолированного измерения.

### 3.5 Индексатор / целостность данных

**Риск:** остановка в середине PostgreSQL/Qdrant publication, cursor advance или reconciliation может оставить несогласованное состояние.

**Решение:** регулировать admission новых тяжёлых задач, concurrency, embedding batch и pacing; применять новые лимиты только на подтверждённых safe boundaries. In-flight cross-store transaction/publication не прерывать. Durable cursor обновлять только по существующим правилам. Приостановка не должна терять acknowledged changes или нарушать project fairness.

### 3.6 Безопасность / изоляция

**Риск:** управляющий процесс не должен получать возможность менять произвольные cgroups/чужие процессы; stale или spoofed metrics могут привести к опасному увеличению бюджета.

**Решение:** ControlBackend ограничен собственным Amai service subtree и только разрешёнными knobs. Не писать в чужие cgroups, не убивать процессы. Fail closed на stale/invalid telemetry, permission denied и failed apply. Отдельно показывать configured vs effective vs applied limits. Любое изменение cgroup требует capability check и audit record.

### 3.7 Оператор / UX

**Риск:** одно число «нагрузка» не объясняет, почему индексатор замедлился; UI может показывать желаемый лимит вместо реально применённого.

**Решение:** панель отображает режим, ручные caps, reserve, host pressure, effective budget, реально applied limits, throttle reason, telemetry freshness/provider, capability/degraded/observe-only state. Различает `configured`, `computed`, `applied` и `unknown`. Не показывает `adaptive` как активный, пока runtime enforcement не подтверждён.

### 3.8 QA / независимая приёмка

**Риск:** unit parsing tests не доказывают реакцию на реальное давление, безопасность cgroup writes или восстановление.

**Решение:** отдельная матрица контрактов providers, stale/missing/permission-denied/hotplug/heterogeneous GPU tests; cgroup v1/v2/container/VM/systemd-less profiles; isolated pressure injection и fault/recovery proofs. Default enablement запрещён до полного qualification и stage-specific non-regression.

## 4. Перекрёстная проверка и разрешение противоречий

1. **Dashboard reuse vs fast control:** переиспользовать provider/data contract, но не 60-секундный dashboard cache. Решение: единый нормализованный источник с разными потребителями и cadence.
2. **Fast polling vs host overhead:** не запускать неограниченные CLI subprocesses; provider должен иметь измеряемую стоимость, freshness, timeout и bounded sampling. NVML/ROCm native APIs предпочтительнее; CLI fallback квалифицировать.
3. **Host pressure vs service limits:** решение о бюджете учитывает и глобальное давление, и effective cgroup ancestor limits; host свободная RAM не отменяет локальный `memory.max`.
4. **Emergency stop vs consistency:** emergency закрывает admission немедленно, но не отменяет in-flight publication. Новые лимиты применяются на safe boundary.
5. **Missing GPU telemetry vs CPU-only portability:** CPU/RAM governor работает без GPU; при GPU-heavy embedding и недоступной VRAM telemetry применяется conservative policy либо GPU offload не допускается. Missing telemetry не трактуется как 0% usage.
6. **Desired vs actual limits:** UI показывает раздельно вычисленный бюджет и подтверждённое backend применение. Ошибка применения переводит состояние в degraded/observe-only и не маскируется.

## 5. Целевая архитектура

```text
Host / kernel / cgroups / PSI / GPU providers / infra probes
                         |
                         v
             ResourceProvider adapters
                         |
                         v
       Timestamped normalized ResourceSnapshot
                    /            \
                   /              \
          Fast Governor loop     Dashboard refresh
                  |                    |
          Policy + hysteresis     Operator presentation
                  |                    |
          Admission / caps        configured/computed/applied
                  |
          Amai-only ControlBackend
                  |
          Safe indexer boundaries
```

Нормализованный snapshot обязан включать schema/version, monotonic + wall timestamp, provider identity, age/freshness, capability status и validity каждого поля. Нельзя превращать `None`, parse error или permission denied в ноль.

## 6. Этапы реализации

### Phase 0 — read-only common telemetry contract

- Ввести versioned normalized snapshot, provider identity, monotonic + wall timestamps, per-field unknown semantics, pressure/PSI, cgroup capability и provider status.
- Linux host provider читает `MemAvailable`, total RAM, swap, PSI `some`/`full` и cgroup v2 current/max/quota/ancestor constraints без изменения системы. Для лимитов различаются finite, unlimited, partial hierarchy visibility и unknown; ancestor RAM headroom показывается только если у каждого конечного ancestor cap доступен `memory.current`.
- Добавить parser/contract tests на synthetic procfs/mountinfo/cgroup inputs, missing files, malformed values, unlimited caps и permission errors.
- Передать свежий snapshot в dashboard как отдельную карточку с явной пометкой `observe-only / enforcement not enabled`.
- В карточке совместно показывать уже имеющиеся CPU/GPU inventory values, но явно маркировать GPU inventory cache (до 60 секунд) как UI-only; не использовать его как fast VRAM control feed.
- В dashboard подписывать cgroup как текущий dashboard process; не выдавать его значения за cgroup индексатора. Будущий worker должен публиковать собственный target-service capability/effective-budget state.
- Существующие CPU/GPU inventory cards остаются; текущие ограничения NVIDIA/ROCm документируются и не маркируются как qualified fast telemetry.

### Phase 1 — shared fast providers

- CPU/RAM/PSI/cgroup v2 normalized semantics и cumulative host CPU counters implemented.
- NVIDIA NVML per-device provider implemented and live-tested: UUID, model, VRAM total/used/free and utilization. Missing/invalid values remain unknown. Direct NVML library is retained for process lifetime after one initialization; no repeated `nvidia-smi` subprocess is used by the fast provider.
- 1-second sampler is implemented in source and writes `state/maintenance/resource-governor-telemetry.json`; current active daemon is still the prior binary, so live adoption is pending guarded release.
- Remaining Phase 1: measure sampler overhead and response/freshness; test NVML unavailable/init failure/device removal/hotplug/multiple GPUs; implement ROCm per-device provider; qualify unified/shared memory semantics; add GPU runtime capability and safe CPU fallback. Existing ORT static runtime currently reports `CUDAExecutionProvider` unavailable, so Amai code embeddings remain CPU-only despite detected GPU inventory. GPU execution must not be claimed until an actual CUDA inference proof confirms provider placement and VRAM use.

### Phase 2 — policy engine, initially observe-only

- Implemented in source: adaptive/manual modes; manual CPU percentage and absolute-core caps; adaptive CPU/RAM/per-device-VRAM budgets; configurable percentage reserve plus optional operator-defined absolute RAM/VRAM floors (portable defaults disable the absolute floors); cgroup quota/cpuset-aware CPU headroom; PSI-based emergency throttling; configurable bounded recovery increase (the current 2%-per-sample value is a candidate requiring pressure/recovery qualification); stale/unknown telemetry fails closed; decisions include reasons and `configured/computed/applied` boundary.
- The 1-second maintenance sampler writes both `resource-governor-telemetry.json` and `resource-governor-policy.json`; dashboard reads the worker's decision file independently and labels all budgets as computed-only/observe-only.
- GPU VRAM budget is computed from NVML, but GPU embedding admission remains closed until both CUDA EP is available and FastEmbed session registration is implemented and inference is proven. Current linked ORT reports CUDA EP unavailable.
- Infrastructure saturation gate is deliberately fail-closed: fast PostgreSQL/Qdrant/NATS pressure probes are not yet connected, so `heavy_task_admission_open` remains false even when local CPU/RAM budgets are non-zero. I/O PSI is separately exposed as an admission gate.
- PSI thresholds and 2% recovery step are initial configurable qualification candidates, not production-qualified constants. Deterministic replay tests cover stale samples, counter rollback, strict ancestor CPU quotas, caps, pressure bursts, fail-closed missing infrastructure and bounded recovery.
- Remaining Phase 2: add fresh infrastructure probes, qualify threshold/recovery values by replay and live pressure measurements, test NVML failure/hotplug/multi-GPU and measure 1-second sampler overhead. No budget is applied to the indexer yet.

### Phase 3 — safe enforcement backend

- cgroup v2 backend с ограничением собственным Amai subtree; cgroup v1/other environments остаются observe-only до отдельной квалификации.
- Apply only allowlisted limits; configured/computed/applied values и audit trail.
- Maintenance/indexer admission hooks на безопасных границах; in-flight publication не прерывается.

### Phase 4 — qualification and enablement decision

- Isolated pressure/fault matrix; response latency, recovery, overhead, correctness, no data loss, fairness, dashboard/API consistency.
- Ubuntu hardware qualification first; затем cgroup v1, VM/container/systemd-less and heterogeneous GPU matrix.
- Default enablement только после прохождения всех gates; до этого governor остаётся observe-only и не меняет production limits.

## 7. Acceptance matrix

| Контур | Обязательное доказательство | Запрещённая подмена |
|---|---|---|
| Host RAM/PSI | parser + live Linux read-only sample + freshness | процент RAM вместо pressure |
| cgroup | v2 hierarchy/ancestor effective limit tests | только leaf limit |
| CPU | host usage + cpuset/quota effective capacity | CPUWeight как hard cap |
| GPU | per-device identity, total/used/free, freshness, hotplug | inventory presence как VRAM telemetry |
| unified memory | shared budget semantics, no double count | сумма shared VRAM + RAM |
| fast loop | measured detection/admission/apply latency and overhead | dashboard polling cadence |
| consistency | cursor and PG/Qdrant publication preserved under throttle | killing/restarting in-flight worker |
| control backend | own-subtree permission and apply verification | writing arbitrary cgroups |
| dashboard | configured/computed/applied/freshness/reason visible | desired limit shown as applied |
| portability | capability matrix, unsupported-provider degraded state | claim of universal Linux support without qualification |

## 8. Initial implementation boundary

Разрешённая первая реализация — только read-only normalized host snapshot и dashboard presentation. Не разрешены на этой фазе: cgroup writes, изменение systemd unit, изменение `batch_files`, управление concurrency/embedding, включение adaptive mode, production service restart, DB/Qdrant mutation, heavy benchmark или переключение release.

Все integration/fault tests с DB/services — только через `scripts/test_isolated.sh`; ограниченные локальные indexer unit tests — через `scripts/test_local_indexer_unit.sh`. Пока production maintenance catch-up активен, тяжёлые tests/benchmarks не запускаются.

## 9. Статус

- Архитектурное согласование: APPROVED FOR PHASED IMPLEMENTATION.
- Read-only host telemetry/dashboard slice: IMPLEMENTED AND LOCALLY VERIFIED (versioned Linux host CPU/RAM/PSI/cgroup v2 snapshot, ancestor-aware memory headroom, explicit observe-only dashboard card with GPU inventory/cache caveat; `cargo check --all-targets --offline --locked` PASS; provider tests 10/10 PASS; dashboard observe-only card test 1/1 PASS; release/production deployment not claimed).
- NVIDIA fast GPU telemetry: IMPLEMENTED IN SOURCE AND LIVE-TESTED; full fault/hotplug/multi-device qualification remains open; ROCm provider NOT IMPLEMENTED.
- Phase 2 policy engine: IMPLEMENTED IN SOURCE AND LOCALLY TESTED, OBSERVE-ONLY / PARTIAL because infrastructure saturation probes and live daemon adoption are outstanding.
- GPU embedding execution: NOT ENABLED; CUDA EP unavailable in current linked ORT and FastEmbed CUDA session registration is not implemented.
- Phase 3 enforcement/control backend: NOT IMPLEMENTED / NOT ENABLED.
- Production resource limits: UNCHANGED.

## Phase 2 pre-implementation cross-role audit — 2026-11-08

Before adding the policy calculation, the external executor reviewed the current provider, sampler, indexer boundary, runtime and dashboard from eight independent engineering perspectives. These are analytical perspectives of one external executor, not separate internal team members.

| Perspective | Pre-change challenge | Required implementation constraint |
|---|---|---|
| System architecture | Avoid turning dashboard polling into the control loop or conflating detected hardware with usable execution providers. | Keep policy pure and deterministic; consume the fast worker snapshot; publish computed decisions separately; enforcement remains hard-disabled. |
| Linux / OS resources | Host spare CPU can exceed service cgroup quota; host RAM and ancestor cgroup headroom are separate constraints. | Derive CPU from host counter deltas and cgroup usage deltas; use the strictest proven capacity; unknown/stale metrics never increase budget. |
| GPU / ML runtime | NVML proves device telemetry, not that ONNX CUDA inference is available. | Compute per-device VRAM budget separately from execution-provider capability; close GPU admission unless CUDA EP is available; retain CPU fallback. |
| SRE / recovery | One bad sample must not cause oscillation; memory/VRAM pressure needs immediate decrease and recovery must be gradual. | Fast decrease, bounded slow increase, freshness limit, hysteresis, and explicit reasons/status; no service restart or process kill. |
| Indexer / storage consistency | Resource pressure must not interrupt a Qdrant/PG publication or advance a durable cursor prematurely. | Phase 2 only computes budgets; future enforcement must apply admission/concurrency changes at existing safe batch boundaries. |
| Security | A policy must not silently gain authority over other processes or cgroups. | No cgroup writes, process control, shell calls, or credential/service changes in this phase. Future backend is restricted to Amai's own subtree. |
| Adversarial QA | Counter reset, missing/partial NVML, hotplug, stale sample, malformed config, and burst/recovery transitions can otherwise create false capacity. | Pure replay tests for invalid deltas, missing signals, caps, critical pressure, stale samples, device removal and monotonic recovery. |
| Performance / maintainability | One-second telemetry must stay bounded and not spawn repeated CLI processes; operators need configured/computed/applied separation. | Reuse direct NVML/procfs providers, small TOML config, atomic decision output; clearly label computed-only and not applied. |

Pre-change finding (2026-11-08): the actual linked runtime reported CUDA Execution Provider unavailable even though the Cargo ort/cuda feature was enabled. That historical probe found no CUDA runtime/cuDNN libraries in the dynamic linker cache.

**Read-only re-audit 2026-11-13:** the host now has an RTX 4070 Ti SUPER (16,376 MiB), NVIDIA driver 615.71.09 / UMD 13.4 and CUDA Toolkit 12.4.131. Installed runtime libraries include libcudart 12.4.127, cuBLAS and cuBLASLt 12.4.5.8; no cuDNN library/package was found. The linked static `libonnxruntime.a` (SHA-256 `eb838a36d8415e86f36d1868328e785fb46a38548935c41a3ae4185d7331440d`) still reports CUDA EP unavailable; no `libonnxruntime_providers_cuda.so` exists in the searched runtime paths. Exact ORT upstream release/build provenance is not recorded next to this archive. Source reinspection confirms current FastEmbed session constructors do not pass `with_execution_providers`, and `src/resource_governor_policy.rs` hard-codes `gpu_runtime_configured=false`; no Amai compute process was present in the sampled `nvidia-smi` process list. The current embedding route remains CPU-only.

The current ONNX Runtime GPU compatibility matrix requires CUDA 12.8+ plus cuDNN 9 for ORT 1.27–1.30 CUDA-12 builds, or CUDA 13.0+ plus cuDNN 9 for CUDA-13 builds; the current host toolkit/cuDNN inventory does not meet either complete matrix. FastEmbed 7.7 exposes a separate Candle/CUDA model route (Qwen3/Nomic), but it is not configured in Amai. Keep GPU admission closed; qualify a pinned separate candidate runtime and real inference placement before treating the GPU as usable indexer capacity. No source, driver, package or runtime mutation was performed during this re-audit. Reference: https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html.

## Phase 1/2 fast telemetry and policy implementation

The provider parses aggregate Linux `/proc/stat` CPU counters and online CPU count; the policy derives host CPU load from valid consecutive deltas. Cgroup v2 now retains each finite ancestor CPU quota together with that level's own `cpu.stat usage_usec`; the policy computes remaining capacity against every constrained level, including shared ancestor quota consumed by sibling services, then also respects effective cpuset. This avoids the unsafe shortcut of subtracting only leaf usage from an ancestor quota.

The maintenance worker source contains an independent 1-second sampler. It persists the normalized host/PSI/cgroup/NVML snapshot and a separate policy decision. The policy reads the TOML config each sample, fails closed on stale/unknown CPU/RAM/PSI/cgroup data, computes CPU/RAM/per-device VRAM budgets, applies immediate reductions and bounded 2%-per-sample recovery, and publishes explicit reasons. Manual CPU percent and absolute-core caps are supported; optional RAM/GPU caps remain upper bounds. The dashboard reads only the persisted worker decision, never feeds its own 60-second cache into the governor.

**Current limitations:** the active maintenance daemon is still the prior release and does not run the sampler/policy. Infrastructure saturation probes for PostgreSQL/Qdrant/NATS are not yet connected; therefore the infrastructure gate and heavy-task admission remain closed in computed policy. I/O PSI can close I/O-heavy admission. CUDA EP reports unavailable and FastEmbed session registration for CUDA is not implemented; NVML VRAM budget is informational and GPU inference admission remains closed. No cgroup writes, indexer throttling, systemd changes or service restart have been performed. Sampler overhead and fault/hotplug matrix remain unmeasured.

## 10. Phase 0 implementation review checkpoint — 2026-11-08

The initial code slice was reviewed again from the eight perspectives above. This is a code-level checkpoint, not a claim of final acceptance.

| Perspective | Finding | Evidence / remaining boundary |
|---|---|---|
| Architecture | PASS for Phase 0 scope | `ResourceProvider` contract and versioned snapshot; dashboard consumes a fresh read-only sample and does not feed governor control. |
| Data / Linux semantics | PASS for covered fields | `MemAvailable`, PSI `some`/`full`, cgroup v2 leaf + ancestor limits; finite/unlimited/partial/unknown states; ancestor headroom is withheld when a required sample is missing. |
| Adversarial QA | PASS for parser cases covered | Malformed mountinfo rows are skipped; most-specific matching mount root is selected; invalid values and absent fields remain unknown; synthetic ancestor tree proves conservative headroom. |
| Security | PASS for Phase 0 boundary | Production code only reads procfs/cgroup files; no cgroup writes, process control, shell subprocesses or service mutations. Test fixtures write only under a unique temporary directory and remove it. |
| SRE / operations | PASS for non-interference design | Dashboard cgroup is labelled as dashboard process cgroup; no maintenance service limit is inferred; active maintenance worker was not restarted or reconfigured. |
| Performance | REVIEW | Procfs/PSI and cgroup hierarchy reads are bounded and small, but per-refresh sampling overhead has not yet been measured. No fast watcher or emergency response path exists. |
| Maintainability | PASS for slice | Provider and state types are explicit; parser tests are isolated; design and machine-readable target registry are linked. |
| Independent acceptance | PASS for local Phase 0 code/build/test scope | `cargo check --all-targets --offline --locked` PASS; provider tests 10/10 PASS; dashboard observe-only card test 1/1 PASS; release-idle/shutdown/auth-cutover contract proofs PASS. Production dashboard deployment is not claimed. |

Cross-challenge resolution: data semantics and fail-closed unknown states take precedence over a visually complete dashboard; the UI may show inventory values for operator context, but only qualified fast providers may later feed control. The current GPU inventory cache is explicitly not a governor input. The live Linux sample may expose host RAM/PSI and cgroup usage while cgroup memory/CPU limits remain UNKNOWN; this is the intended safe outcome when the environment does not expose those limit files. Post-implementation review also tightened provider completeness: host CPU counters now participate in the host provider's availability state, and cgroup capability is `Available` only when current memory, CPU usage and complete memory/CPU limit traversal are all proven; otherwise it remains `Partial`.

## 12. Post-implementation cross-role audit — 2026-11-08

This audit covers the Phase 0 provider/card implementation and its focused corrective changes. The eight rows are independent review perspectives performed by the external executor, not claims of eight human participants.

| Perspective | Post-implementation challenge | Result |
|---|---|---|
| Architecture | Does the dashboard consume a read-only normalized snapshot, with no feedback path from UI cache into the future fast control loop? | PASS — no control/enforcement path exists; the card is explicitly observe-only. |
| Linux/data semantics | Are host CPU counters, MemAvailable, PSI and cgroup hierarchy represented without conflating unknown, unlimited, partial and zero? | PASS — CPU participates in host provider availability; cgroup is `Available` only when current memory, CPU usage and complete memory/CPU limit traversal are proven, otherwise `Partial`. |
| Adversarial QA | Are malformed mountinfo, incomplete ancestor files, invalid CPU deltas and unknown pressure prevented from becoming fabricated capacity? | PASS — provider tests 10/10; dashboard card test 1/1; unknown values remain unknown. |
| Security | Can this slice change cgroups, kill/restart processes, invoke shell commands or mutate production limits? | PASS — read-only procfs/cgroup adapter only; no enforcement or process control. |
| SRE/operations | Can dashboard refresh or its cache delay emergency admission closure or mislabel dashboard cgroup as indexer cgroup? | PASS within Phase 0 — no emergency loop yet; card labels current dashboard process cgroup and does not infer indexer limits. |
| Performance | Is the cost of collecting all host/cgroup/PSI samples measured at the intended fast cadence? | REVIEW — no periodic fast sampler exists, so no sampling-overhead or response-latency claim is made. |
| Maintainability/evolution | Are schema/provider state explicit, hardware assumptions avoided, tests isolated, and config/docs synchronized? | PASS — versioned provider contract, capability states, canonical TOML target registry, design/Skill/tracker links and targeted formatting checks. |
| Independent acceptance | Does local evidence prove production deployment or adaptive enforcement? | PASS for local Phase 0 source/build/test only; production deployment, fast watcher, GPU provider, policy and enforcement remain NOT IMPLEMENTED. |

Verification evidence: `cargo check --all-targets --offline --locked` PASS; `resource_governor::tests` 10/10 PASS; `resource_governor_dashboard_card_is_explicitly_observe_only` 1/1 PASS; targeted rustfmt and `git diff --check` PASS. Repository-wide formatting remains non-clean because of unrelated/concurrent files; no broad formatter run was applied. The live indexer maintenance worker remains untouched. Phase 0 is locally verified, not production deployed. Phase 1 remains incomplete until the independent fast sampler, CPU/RAM pressure watcher, measured overhead, per-device GPU providers and qualification matrix are implemented and audited.

## Phase 2 post-implementation cross-role audit — 2026-11-08

Проверка после реализации выполнена повторно по восьми независимым аналитическим перспективам внешнего исполнителя. Это не отдельные реальные участники команды и не передача ownership.

| Perspective | Post-change challenge | Result |
|---|---|---|
| Architecture | Are fast worker telemetry, pure policy, persisted decision and dashboard presentation separated? | PASS — policy consumes worker snapshots; dashboard reads persisted decision; enforcement is hard-coded observe-only and dashboard cache is not a control input. |
| Linux / OS semantics | Does CPU capacity account for host load, service cgroup usage, every finite ancestor quota, sibling consumption and cpuset? | PASS for implemented cgroup-v2 contract — each finite quota level carries its own usage delta; missing/reset counters withhold CPU budget. Host RAM and finite ancestor memory headroom are both bounded; partial/unknown cgroup memory withholds RAM budget. |
| GPU / ML runtime | Can NVML free VRAM be mistaken for usable GPU inference? | PASS — per-device VRAM budget is computed separately; admission requires CUDA EP and explicit FastEmbed session integration. Both are unavailable/not configured here, so GPU inference admission stays closed and CPU remains the current backend. |
| SRE / recovery | Do stale samples or pressure spikes create optimistic capacity or oscillation? | PASS for deterministic policy logic — stale/clock-reversed samples close admission; memory PSI closes heavy admission, CPU PSI halves CPU budget, I/O PSI closes I/O admission; decreases are immediate and increases are capped at 2% of capacity per sample. Live 1-second adoption/response timing remains BLOCKED by guarded release. |
| Indexer / storage consistency | Does policy interrupt embedding or PG/Qdrant publication? | PASS for this phase — policy is observe-only and does not alter cursor, batch, publication or transactions. Safe-boundary enforcement remains Phase 3 and is not implemented. |
| Security | Did implementation gain authority to modify systemd/cgroups or foreign processes? | PASS — no cgroup writes, process control, shell subprocesses, service restarts, credential changes or production limit mutations. |
| Adversarial QA | Are caps, missing metrics, stale time, quota sharing, pressure bursts and recovery covered? | PASS for pure/local tests — 9 policy tests plus provider and dashboard coverage; ancestor quota usage, unknown cgroup, stale sample, CPU/RAM pressure, I/O pressure, manual percent/cores caps and bounded recovery covered. NVML init failure/hotplug/multi-GPU fault fixtures remain OPEN. |
| Performance / maintainability / acceptance | Is the sampler cost measured and is the whole resource contract complete? | PARTIAL — targeted rustfmt, `git diff --check`, `cargo check` and 22 resource-governor/dashboard tests pass. Clippy and final docs/status guards remain pending at this checkpoint. Sampler overhead, infrastructure probes, ROCm, CUDA inference, live daemon adoption and safe enforcement are not proven. |

Cross-review correction made during the audit: a finite quota can belong to an ancestor shared by sibling services. Subtracting only the maintenance leaf's CPU usage from that ancestor quota would overstate spare capacity. The snapshot was extended to preserve per-ancestor quota + usage pairs; the policy now takes the minimum remaining capacity across all finite levels and the effective cpuset. This correction is covered by a regression test.

Acceptance: Phase 2 policy source is implemented and locally tested, but the overall Resource Governor remains PARTIAL / OBSERVE-ONLY. Infrastructure saturation is intentionally fail-closed because PostgreSQL/Qdrant/NATS fast probes are not yet connected; consequently the computed heavy-task admission stays closed. The active daemon still uses the previous release, so no live behavior is claimed. No production services or limits were changed.

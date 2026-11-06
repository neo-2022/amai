# H1 — Сводный анализ ресурсных ограничений и доказательных пробелов token-event pipeline

Дата: 2026-11-05  
Задача: AMAI-20261023-bfdfb68c (P0, L3)  
Исполнитель: постоянный аккаунт H1 assistant_93484fb647a86136a5c9c93a0822f050  
Тип документа: additive synthesis; только ранее принятые отчёты и секции матрицы  
Статус: DOCUMENTARY SYNTHESIS — не является runtime proof, тестовым доказательством или разрешением на реализацию

## 1. Результат

**Сводный вывод:** принятые материалы подтверждают инкрементальную выдачу строк PostgreSQL visitor-ом, но не подтверждают ограниченную память полного token-event pipeline. На уровне непосредственного consumer полный набор успешно разобранных событий материализуется в принадлежащий вызывающей функции Vec<TokenBudgetEvent>. Отдельные cache-механизмы могут удерживать сильные Arc, нормализованные представления, current-session объекты и результаты параллельных запросов; per-entry порог 256 MiB не является общим бюджетом процесса. Дисковый cache уменьшает дополнительную сериализованную копию байтов, но восстановление всё равно создаёт полный разобранный Vec. Метаданные могут сканироваться полностью даже при ограниченном recent payload.

Это не доказывает, что именно данный путь вызвал исторический RSS-пик или задержку Observe. Для такой причинной связи нет принятого измерения полной рабочей нагрузки, размеров всех одновременно живых объектов, конкуренции запросов, буферов драйвера/сервера и RSS/cgroup peak.

Текущая доказательная граница:

1. **FACT:** PostgreSQL helper использует query_raw/try_next и передаёт отдельные записи visitor-у без собственного history-sized Vec в проверенном теле.
2. **FACT:** прямой token-budget consumer складывает каждый успешно разобранный Some(event) в свой полный Vec<TokenBudgetEvent>; конечного локального row/byte cap в проверенном теле нет.
3. **FACT:** legacy list wrapper собирает отдельный Vec<ObservabilitySnapshotRecord>, но это другой API-путь. Нельзя считать его Vec одновременно resident с Vec<TokenBudgetEvent> из прямого consumer.
4. **FACT:** текущий helper audit показывает смешанные стратегии disk I/O, strong/Weak Arc ownership, streaming serialization и whole-file metadata reads.
5. **DERIVED:** система имеет несколько потенциальных источников роста и overlap; один локальный порог cache admission и streaming на DB-границе не обеспечивают end-to-end bound.
6. **UNKNOWN:** полный набор активных runtime callers/cache imports, реальные byte/row distributions, aggregate concurrency, driver/server buffering, durable source generation, полная внешняя writer coverage, production RSS и причинность исторического пика.

Ни один из этих пунктов не снимает P0 и не меняет общие gate-статусы.

## 2. Принятые входы и точность происхождения

В синтез включены только документы/результаты, уже прошедшие соответствующую документальную проверку. Отсутствующие идентификаторы или детали не реконструируются догадками.

| Область | Принятый артефакт / идентификатор | Проверка архитектора | Что принимается в синтез | Граница |
|---|---|---|---|---|
| Repository-local writer inventory | H1 report ID 5492b932-b62a-4346-bf45-2628b8ca6a39 | DOCUMENT PASS 04cec503-8f87-4ce4-8984-3394c26e2964 | Независимо сопоставлены 19 файлов, fingerprint и ключевые write/update/delete families | Внешние/operator/deployed writers, live DB state и полный deployed coverage UNKNOWN |
| Дополнение writer inventory по MCP | Принятое дополнение src/mcp.rs; architect review result 6012045e-bfe6-4ecd-b19d-854ed35018ea | DOCUMENT PASS | Первоначальное исключение src/mcp.rs закрыто отдельной принятой однофайловой проверкой | Каноническая локальная запись не содержит пригодных для повторного цитирования полного пути/hash и подробного тела отчёта; дополнительные MCP-specific факты здесь не выводятся |
| Cache runtime / ownership | H1 report ID 3c6dc7b5-ec0c-46a1-8036-17929556dd84 | DOCUMENT PASS WITH EXPLICIT EVIDENCE LIMIT cc6b4f4b-0ed7-444e-bb76-6c64c70919f9 | 256 MiB — per-object retention heuristic, не process cap; coexistence, Weak registry limits, caller ownership и RSS остаются UNKNOWN | Это не measured memory test и не aggregate budget |
| Cache test provenance correction | Addendum ID 95bf4b93-32f5-4d8e-a9df-7ec456a10ee3 | Принятие metadata-only correction c6f2956b-92a6-4f43-b478-15597f191e06 | Точные test-read offsets остаются UNKNOWN, не реконструированы | Никакого test-proof или gate credit |
| Cache helper bodies | notes/H1_DASHBOARD_EVENT_CACHES_HELPER_AUDIT_20261105.md — 188 lines / 13,346 bytes / SHA-256 5e482d5bc3446acba81110cf406d60a808b2fa6d42946c0d906ca4ef51ccb4c1 | DOCUMENT PASS e9eb188b-e545-4bb5-82fc-b40080325d97 | Проверены только helper bodies src/token_budget/dashboard_event_caches.rs :104–:183, :184–:267, :268–:358 | Импорты в runtime-файле не проверялись; exact helper-to-runtime import membership UNKNOWN |
| PostgreSQL generic visitor body | notes/H1_POSTGRES_TOKEN_EVENT_VISITOR_BODY_AUDIT_20261103.md — 208 / 14,041 / SHA-256 d06dc1e6a28ba1472337d97de959b203ff477dfb38798f74921733a3fac7655d | DOCUMENT PASS 70a42af6-8601-48f6-95fd-76fa6af70016 | Точное тело visit_observability_snapshots_by_kinds :755–:811 | Не доказывает отсутствие внутренних буферов драйвера, сети или PostgreSQL |
| Direct token-budget caller | notes/H1_TOKEN_BUDGET_RAW_EVENTS_VISITOR_CALLER_AUDIT_20261103.md — 166 / 11,466 / SHA-256 15cf4eeebcafd87a3395e2eb3ac517e4885c7ddac87e1133ca98e205d438a31f | DOCUMENT PASS 376b1ad7-ec90-4e11-9f6d-94af7d4078cb | Точное тело load_raw_events_with_row_count :286–:331 | Parser body и конкретные caller-selected kind values не установлены этим audit |
| PostgreSQL payload/read-side composite | notes/H1_POSTGRES_TOKEN_EVENT_PAYLOAD_READER_AUDIT_20261103.md — 634 / 42,456 / SHA-256 df8c93345ed5dc2d41094aea328eae3baef3c39b8660597ed79b9af53e6458b9 | DOCUMENT PASS 37ecfa5b-e16a-444d-9054-0bdaadb6ba4d | Принятая раздельная картина wrapper/visitor/loader и reader paths | Тестовые/production/driver memory claims не добавляются |
| Legacy list wrapper revalidation | notes/H1_POSTGRES_TOKEN_EVENT_PAYLOAD_READER_REVALIDATION_20261103.md — 128 / 9,031 / SHA-256 2fe7300ff4e9240e7ccc664c98b668dff9474a72c5bcf7baae13fd521c5a8ef8 | DOCUMENT PASS a5ca16e3-bef5-4504-8345-ec1e32a25a10 | Отдельный list_observability_snapshots_by_kinds Vec<ObservabilitySnapshotRecord> | Это отдельный API-путь, не дополнительный Vec прямого token-budget consumer |
| Каноническая proof/design matrix | notes/BOUNDED_TOKEN_EVENT_MEMORY_PROOF_MATRIX_20261029.md, принятые §§10.18–10.20, 10.41–10.43, 10.64–10.66 | Используются как ранее принятая архитектурная база | Coexistence boundaries, cache ownership, aggregate budget criteria и трёхпутевая reader distinction | Эта сводка ссылается на секции, но не переписывает и не заменяет матрицу |

### 2.1 Source identity, уже зафиксированная в принятых отчётах

| Source | Lines / bytes | SHA-256 | Git status при принятом чтении |
|---|---:|---|---|
| src/token_budget/dashboard_event_caches.rs | 529 / 21,184 | 0bb355b3e5d6ee6bb756a6d3dd984de5be7c5fa4581e67adac92ace066443ca2 | M |
| src/postgres/postgres_observability.rs | 2,453 / 89,464 | a032caaffae2ce0aec5e6f8eacc17417cde102d23a5af86698ed9c1db208e286 | MM |
| src/token_budget/token_budget_runtime_support.rs | 3,725 / 130,238 | 3ccac11b6e965ee643ce6cf5c56c44ad01905f9e6d9dcebc737cf738db72a104 | M |

Эти fingerprint приведены как provenance уже принятых чтений, а не как новое измерение checkout в рамках данного синтеза.

## 3. Сводная карта потоков данных и ресурсных границ

| Путь | FACT — принятое поведение | Известный предел | Владение / представление | UNKNOWN |
|---|---|---|---|---|
| Запись token events | Локальные writer families записывают token_budget_event в ami.observability_snapshots; инвентаризация охватила 19 файлов и отдельное дополнение src/mcp.rs | Никакой repository-wide row/byte budget или source cursor inventory не принят | DB rows/payload; local invalidation sidecar — отдельный cache marker | Внешние writers, deployed schema/rows, полный operator coverage, транзакционная commit-order generation |
| Metadata summary / fingerprint | Metadata rows обрабатываются итеративно; client-side summary хранит per-kind accumulators; matrix §10.18 определяет O(K) summary memory и O(N) DB/CPU traversal | Нет finite row cap на полный metadata scan | Малые per-kind counters/hash state; DB/index traversal сохраняется | Физический query plan, server memory/spill, индексная селективность, реальная N и длительность |
| Полный payload reader | Visitor получает строки через query_raw/try_next; полный payload query не имеет полезного конечного row cap | Для полного пути нет ограниченного размера истории | Visitor helper не создаёт историю в собственном Vec; конкретный caller создаёт Vec<TokenBudgetEvent> | Payload bytes, N в production, driver/network buffers, full path concurrency |
| Прямой token-budget consumer | Каждая успешная Some(TokenBudgetEvent) добавляется в events Vec; результат — (events, row_count) | Нет локального count cap, byte cap, truncate или spill в проверенном теле; limit=None downstream превращается в i64::MAX | Полный принадлежащий caller-у Vec<TokenBudgetEvent> | Parser allocations, allocator capacity/fragmentation, bytes/event, caller overlap, RSS |
| Recent/current-session payload | Recent query ограничивает payload rows глобальным recent_limit для token_budget_event + token_benchmark; current-session payload attempt ограничен константой 512 | 512 — только bounded attempt, не доказанная полнота current session и не cap на metadata scan | Recent parsed Vec + производный recent Vec/selection; при неполной explicit-session completeness возможен full-history fallback | Конкретный peak overlap/allocator reuse, реальные event payload sizes, частота fallback |
| Legacy list API | Отдельный list wrapper складывает callback records в Vec<ObservabilitySnapshotRecord> | SQL LIMIT всё ещё может быть i64::MAX при None | Собственная коллекция wrapper API | Его production caller frequencies и совместное использование с другими API |
| Weak registries / load cells | Weak-ключи/значения очищаются opportunistically при последующих registry calls; cache slots raw/current-session/live-turn — single slot | Нет hard key-count cap/background compaction; мёртвые Weak metadata могут лежать до следующего обращения | Weak registry не pin-ит полную историю; активный request держит свои strong Arc | Реальная максимальная cardinality, длительность владельцев, конкурентные разные signatures/scopes |
| In-memory raw/current-session caches | Read-only режим может удерживать strong Arc одного raw/current-session cache entry при estimated decoded heap <=256 MiB; writable path в основном Weak | 256 MiB — оценка одного объекта/retention admission, не суммарный process cap | Strong Arc владельцы могут пережить замену slot; Arc clone разделяет allocation, но продлевает lifetime | Сколько разных объектов удерживают callers одновременно и какие imports реально активны в runtime |
| Persistent raw/current-session cache | Большие payload caches читаются BufReader + from_reader; записи — BufWriter + to_writer + flush через atomic_file::replace_with_writer | Полная parsed Vec всё равно создаётся на load; нет доказательства, что сам payload ограничен по размеру | Полная persisted raw/session event Vec, затем Arc | Atomic replacement fsync/dir durability, crash consistency, cross-process fencing, failure recovery |
| Invalidation и live-turn metadata cache | Marker loads используют fs::read/from_slice; writes используют to_vec/fs::write; version/root checks видимы в helper bodies | Это компактный marker, а не payload limit или source commit cursor | Отдельные small JSON markers и live-turn IDs | Гарантии атомарности/долговечности прямого fs::write, конкурентные записи, полная writer coverage |
| Observe/report result layers | Ранее принятая matrix описывает report/snapshot/HTTP deep copies и независимые refresh/live paths | One-permit refresh не эквивалентен глобальной admission для всех callers | Отдельные report/Observe Value trees и response copies могут переживать свой request/cache slot | Фактическая concurrency, все active routes/imports, полные simultaneous object graphs |

## 4. Раздельные working-set случаи — без ложного объединения API

### 4.1 RowStream не означает bounded full result

Visitor helper обрабатывает PostgreSQL rows по одному и не создаёт собственный history-sized payload Vec. Но непосредственный token-budget caller создаёт собственный events Vec и сохраняет в нём каждую Some(event), возвращая весь набор вызывающему коду. Поэтому утверждение «DB rows streamed» истинно для helper API, а утверждение «полная память bounded» из него не следует.

При limit=None helper заменяет значение на i64::MAX, а SQL LIMIT остаётся. Это технически finite integer, но не полезный эксплуатационный row budget. Нельзя считать этот путь capped только из-за наличия LIMIT в SQL.

### 4.2 Не смешивать два разных caller-owned Vec

Legacy list_observability_snapshots_by_kinds возвращает Vec<ObservabilitySnapshotRecord>. Direct load_raw_events_with_row_count возвращает Vec<TokenBudgetEvent>. Это два отдельных API-пути. Принятые материалы не доказывают, что обе полные коллекции одновременно существуют в одном вызове. В сводном memory model они должны учитываться как альтернативные пути, если отдельный caller graph не докажет иное.

### 4.3 Raw Arc и normalized history

Ранее принятая cache/runtime matrix описывает per-object strong-Arc retention до оценочного порога 256 MiB и Weak-only поведение в writable mode. При read-only strong raw Arc ownership может препятствовать in-place unwrap/reuse и требовать отдельного normalized/survivor Vec. Это отдельная allocation, в отличие от Arc clone, который разделяет тот же allocation, но продлевает его жизнь. Реальная точная одновременно resident комбинация зависит от caller ownership и runtime import/call graph; новый helper audit этот import graph не читал и не подтверждает.

### 4.4 Recent attempt и full-history fallback

Recent/current-session путь может собрать ограниченный набор до 512 payload events, а затем производные события/selection. Если explicit-session completeness predicate отвергает усечённый глобальный tail, выполняется full-history fallback. Принятая matrix отмечает, что recent raw Vec и derived recent Vec остаются в lexical scope и перед fallback нет явного drop. Это источник потенциального overlap в source lifetime model, но не измерение того, какие страницы allocator действительно удерживает и насколько это влияет на RSS.

### 4.5 Одновременные requests/builders

Weak registries и single-slot cache не доказывают, что существует только один активный полный event/report builder. Active callers могут держать strong Arc независимо от cache slot; разные API/CLI/Observe routes и refresh paths должны учитываться в aggregate concurrency model. Принятая matrix §10.41 отдельно требует budget reservation, удерживаемую за владельцем allocation до последнего strong owner, и отдельный active-work budget для deep copies/builders.

## 5. Persistence, invalidation и source-generation boundary

### 5.1 DB source и invalidation epoch — разные вещи

**FACT:** repository-local inventory описывает DB source ami.observability_snapshots с token_budget_event kind; отдельная принятая проверка не нашла в bounded repository inventory ami.token_events relation или source cursor/LSN.

**FACT:** token-event invalidation JSON является локальным cache watermark/epoch, а не authoritative DB commit cursor. Известный bump для token-ledger path указан в связи с repair rewrite. Это не доказывает, что каждый внешний, operator, direct SQL, trigger или deployed writer двигает его.

**DERIVED:** cache invalidation epoch может участвовать в cache freshness policy, но не может быть приравнен к полноте writer inventory или к commit-ordered source generation.

### 5.2 Fingerprint / timestamp не заменяют commit-ordered generation

Принятый источник generation/cursor audit в ARCHITECT_INBOX сообщает: UUID, event ID/key, captured/created timestamps, content signature, replay_count/last_seen и file invalidation сами по себе не создают durable monotonic commit-ordered generation. Одновременные или независимые keyset page reads под READ COMMITTED не гарантируют один общий statement snapshot; REPEATABLE READ или иной source-generation protocol ранее обозначен только как будущий кандидат, не текущий факт.

Content fingerprint полезен как content identity/cache signature при своих assumptions; он не является строго возрастающей последовательностью commit order. Равное содержимое может дать равный fingerprint после разных commit histories. Cache signature не должна называться source cursor.

### 5.3 Persistent cache и durability

**FACT:** большие token-event/current-session payload writer bodies используют streaming JSON writer через BufWriter и atomic_file::replace_with_writer; малые marker/live-turn paths используют прямые fs::write после to_vec.

**UNKNOWN:** точные гарантии atomic_file::replace_with_writer — file fsync, parent-directory fsync, crash windows, rename behavior на используемой FS, cross-process locking/fencing и recovery при concurrent writers. Название helper и его callsite не заменяют проверку implementation contract. Для direct fs::write marker paths durability/atomicity также не установлена.

## 6. FACT / DERIVED / UNKNOWN — consolidated evidence ledger

| Topic | FACT — directly accepted | DERIVED — bounded inference | UNKNOWN — not established |
|---|---|---|---|
| Writer coverage | 19-file local inventory independently fingerprinted; separate src/mcp.rs supplement DOCUMENT PASS | Local source inventory is broader than initial 19-file slice | External/operator/deployed writers and actual DB catalog/state |
| Source generation | No repository-local monotonic commit-ordered cursor/LSN accepted | Timestamp/count/content signature/local epoch cannot alone prove no missed writer/change | Complete monotonic generation or contiguous commit-prefix across all writers |
| DB metadata scan | query_raw/try_next visitor pattern; per-kind client accumulator O(K) in accepted matrix | Client summary can be small while DB and CPU work remain O(N) | Real server work, buffers, spills, query plan, actual counts |
| Full payload path | Helper streams callbacks; direct consumer accumulates full Vec<TokenBudgetEvent> | No end-to-end bound without caller-owned object and concurrency budgets | Actual payload cardinality/bytes/RSS, driver buffering, peak co-residency |
| Recent path | Payload portion limited; 512 current-session attempt; completeness check can fall back | Bounded recent attempt cannot substitute for full-history semantics | Actual frequency and byte weight of fallback; measured peak overlap |
| Legacy list path | Separate Vec<ObservabilitySnapshotRecord> | Adds a distinct materialization point only on its own path | Whether/how often production callers use this API |
| In-memory caches | Weak registries, single slots, 256 MiB one-entry strong-retention heuristic in accepted matrix | Slot count and Weak metadata do not constrain all active strong owners | Exact imports/callers, max simultaneous owners, allocator retention |
| Disk caches | Large payload streaming read/write; marker whole-file JSON reads/writes | Avoids one extra complete serialized bytes Vec on the large path | Durability/fsync/recovery/cross-process semantics and actual serialized file sizes |
| Tests | Metadata addendum explicitly leaves test read offsets UNKNOWN; no proof credit | Test descriptions cannot establish executed behavior | Exact test bodies/ranges where missing, exact execution logs, isolated DB or stress results |
| Runtime/memory | No new measurement in this synthesis | Existing historical observations motivate investigation only | Production RSS/peak attribution and causal link to observed refresh |

## 7. P0 proof-gap register

The labels C1–C5 below are **local labels introduced by this synthesis** to organize evidence. They are not canonical task clause IDs and must not be used to claim that a named upstream clause was closed.

### C1 — Complete writer/source-generation contract

**Already established:** bounded repository writer inventory of 19 files plus accepted src/mcp.rs supplement; DB relation/kind identity; absence of a repository-local source cursor/LSN in searched scope; invalidation marker is local cache epoch, not DB generation.

**Still required:**
- Authoritative inventory of external/operator/deployed writers, triggers, scheduled jobs, manual SQL and all direct payload updates/deletes.
- A source-of-truth generation that advances transactionally with every relevant insert, payload update, delete, repair and retention mutation.
- Commit-order/contiguous-prefix semantics if a consumer paginates; a generated value that can be allocated before commit is insufficient unless gaps/out-of-order visibility are reconciled.
- A stable database/tenant/role/RLS visibility identity for cache and flight keys.
- Isolated negative controls for writer omission, out-of-order commit, same-count update/delete+insert, payload-only update, delete and replay.

**Acceptance gap:** no accepted evidence shows that every producer participates in one durable generation protocol. Until that exists, page-to-page scans cannot silently be treated as one exact source revision.

### C2 — Exact full-history, summary and current-session coherence

**Already established:** exact query helper behavior, per-kind summary/fingerprint concept, full caller Vec, recent payload window, same-statement reader alignment, invalidation/signature checks described in the accepted source matrix.

**Still required:**
- A coherent source snapshot/generation shared by metadata summary and any payload pages.
- Fail-closed compare-before-publish and compare-before-return against the captured generation/epoch.
- Retry behavior that cannot rejoin stale completed summary/load work.
- Full equivalence for lifetime, rolling-window, follow-up reconciliation, shadow suppression, current-session explicit-ID and legacy gap-based semantics.
- Explicit disposal of discarded recent vectors before full fallback where the branch no longer uses them.
- Proof that cache hit, cache miss, restart/reload and invalidation races return identical semantic results for the same immutable source revision.

**Acceptance gap:** an arbitrary last-N cap is not acceptable. The accepted design must bound memory without losing history-dependent lifetime/rolling/current-session correctness.

### C3 — Aggregate active and retained working-set bound

**Already established:** one per-object 256 MiB strong-retention heuristic; full parsed event Vec; potential normalized Vec; recent attempt and derived vectors; Weak/single-slot ownership model; persistent cache full rehydration; prior matrix’s distinct active-work and retained-cache budgets.

**Still required:**
- A byte-aware accounting model for Event Vec capacity, nested Strings/JSON, normalized copies, session/recent projections, reports, snapshots, HTTP response serialization and transient JSON.
- Reservations tied to actual allocation owners; Arc clones share charge; deep copies acquire a separate reservation; release only at last strong owner drop.
- Shared admission across all relevant concurrent report/refresh/API/CLI builders, rather than relying only on one Observe refresh semaphore.
- Oversize behavior that is explicit: backpressure, safe spill, or fail-closed error. Never hidden truncation or a stale cached result.
- Representative isolated high-cardinality/high-payload and concurrent-build evidence comparing estimated bytes with RSS/cgroup peak and headroom.

**Acceptance gap:** no aggregate budget, maximum concurrency, hard per-history byte bound or measured RSS/cgroup high-water has been accepted.

### C4 — Persistence, invalidation and crash/concurrency semantics

**Already established:** large payload cache uses atomic replacement abstraction; marker and live-turn files use direct fs::write; local epoch participates in cache freshness; helper source notes list the unknown durability contract.

**Still required:**
- Source audit and explicit contract for atomic_file::replace_with_writer, including write/flush/fsync/rename/parent directory semantics and failure states.
- Atomic durable invalidation updates with monotonic semantics under concurrent writers, crash and restart.
- Cross-process ownership/fencing if more than one service/process can share these cache files.
- Recovery and fail-closed behavior for missing, truncated, old-version, partially replaced or stale epoch markers.
- Fault-injection evidence for interruption before write, during serialization, after flush, after rename, and concurrent invalidation/cache publication.

**Acceptance gap:** method names and successful serialization callsites do not prove crash durability or coherency across processes.

### C5 — Test provenance, isolated proof and performance evidence

**Already established:** cache metadata correction explicitly says exact per-test read offsets are UNKNOWN and does not grant proof credit. Helper/writer/reader DOCUMENT PASS results are documentary review only. No tests were executed as part of this synthesis.

**Still required:**
- Reconstruct missing test provenance only through a newly authorized exact audit; do not retrofit invented offsets into the existing metadata correction.
- Run the specifically authorized isolated tests/fixtures once source and gate approvals permit, recording exact commands, database/container isolation, test names/results and output fingerprints.
- Positive and negative full-history parity tests for lifetime, rolling, session, follow-up reconciliation, shadow and exact ordering/tie behavior.
- Race/failure tests for writer commit order, payload-only update/delete, invalidation during summary/payload read, cache replacement while old Arc owners persist, cross-process writers, restart/corruption and cancellation.
- High-payload, high-row-count, multi-concurrent-builder tests with allocation/capacity telemetry and process RSS/cgroup peak.
- Cache miss vs hit, report generation latency, refresh duration, timeout/stale-health correlation under a controlled isolated load.
- Prove no lossy fallback and verify measured headroom at the configured concurrency and deployment memory limits.

**Acceptance gap:** DOCUMENT PASS and source-level design are not test PASS, benchmark PASS, runtime PASS or release acceptance.

## 8. Resource-budget decision constraints

These constraints preserve previously accepted matrix §10.41–§10.43; this note does not approve an implementation:

1. A retained-cache budget and an active-work budget are distinct. An object in a cache may remain alive through request Arcs after cache-slot replacement.
2. An Arc clone shares the same allocation but extends its lifetime. A deep Vec/Value clone is a new allocation and must be charged separately.
3. A reservation acquired only after the full Vec has already been parsed cannot prevent the materialization peak.
4. Every full builder participating in a shared working set must use the same admission coordinator; one refresh semaphore is not global concurrency control.
5. A cache admission failure may reject strong retention, but cannot silently truncate correctness-critical full-history work.
6. A hard RSS ceiling requires measured application-level accounting, bounded concurrency, source/decoded-size control and OS/cgroup headroom. An application estimate alone cannot guarantee RSS because allocator metadata/fragmentation, runtime, DB/network buffers and third-party allocations remain outside it.
7. If exact full-history semantics cannot fit in memory, a separate spill/multi-pass architecture must retain stable source revision and exact reconciliation semantics. Arbitrary tail truncation is prohibited.

## 9. Explicit non-claims and evidence exclusions

- This synthesis does not assert that the historical RSS jump was caused solely or mainly by token-event loading.
- It does not treat historical local cache size, estimated database size, refresh timings or prior RSS samples as a fresh controlled measurement.
- It does not claim a production row count, per-event payload-byte distribution, full object coexistence or a numerical aggregate peak.
- It does not claim tokio-postgres query_raw is a server-side cursor or that all lower layers are unbuffered.
- It does not claim that the helper functions reviewed in dashboard_event_caches.rs are all imported by dashboard_event_cache_runtime.rs; the importer was not part of that audit.
- It does not reconstruct the separate src/mcp.rs supplement’s unrecorded body/path/hash or add claims beyond its accepted DOCUMENT PASS status.
- It does not treat the legacy list Vec and direct token-budget event Vec as co-resident in one invocation.
- It does not give test, build, DB, SQL, benchmark, proof, runtime, deployment or release credit.
- It does not edit the canonical BOUNDED_TOKEN_EVENT_MEMORY_PROOF_MATRIX or its accepted §§10.64–10.66.

## 10. Actions performed in this synthesis

- Read previously accepted audit notes, accepted matrix sections and coordination records only.
- Did not reread product source files or test bodies.
- Did not run source searches against product code, tests, DB, SQL, EXPLAIN, build, benchmark, proof, CLI, runtime, process, service, network, startup, health or host-control operations.
- Did not change product source/config/SQL/DB/tests/build artifacts.
- Created this one additive documentation report under the existing P0 task and current account-bound executor session.
- No task ID, owner, gate or authority was changed.

## 11. Current status

P0 task AMAI-20261023-bfdfb68c remains IN_PROGRESS pending architect review and further explicit same-parent instruction.

G1 BLOCKED; Continuity required-return OPEN/BLOCKED; G2–G5 NOT PASSED; G6 NOT AUTHORIZED; G11 NOT RUN; truth_claim=false; authoritative=false; ExecCtl remains the sole control/restore authority.

**Review requested:** architect is asked to review the completeness of the cross-artifact synthesis, provenance limitations, no-false-co-residency treatment, and C1–C5 proof-gap register. This request is documentary only and does not request gate promotion or implementation authorization.

# Amai Indexer — Safe Evolution / Dependency and Generation Architecture Audit

**Date:** 2026-11-13 13:20 MSK  
**Role:** external indexer executor  
**Status:** discovery + pre-implementation multi-perspective audit; no production code/schema/config mutation  
**Scope:** source inventory → parser/chunker/tokenizer → embedding/model artifact → Qdrant staging → PostgreSQL ownership/hydration → semantic query; dependencies and cross-component compatibility.

## 1. Owner requirement and result

The owner's requirement is that both Amai-owned components and everything Amai consumes must be safely updateable. This affects correctness, not only deployment mechanics.

**Current finding: the indexer is not yet upgrade-safe for semantic pipeline changes.** It can detect source byte/path-policy changes, but it does not persist a complete immutable semantic-pipeline identity or serve multiple index generations. A change in parser grammar, chunking, tokenizer, model bytes, pooling, or query preprocessing can therefore leave the current source hash unchanged while the meaning of the vectors changes.

No semantic dependency/model upgrade should be deployed as an ordinary binary release until the open gates in section 9 are implemented and proved.

## 2. Exact current pipeline observed in the worktree

### 2.1 Source inventory and queue identity

- src/indexer.rs: CodeIndexSourceRevision records only size_bytes and sha256.
- CodeIndexSnapshot records root, project, namespace, path_policy_sha256, changed paths and source revisions. It has no parser/chunker/tokenizer/model/vector generation fingerprint.
- src/maintenance.rs: CodeIndexQueueManifest records artifact version, snapshot ID, reconciliation base and the snapshot. CodeIndexQueueCursor records queue position/completion. Manifest reuse checks root, project, namespace, reconciliation base and path-selection safety, but no semantic processing identity.
- Consequence: an unchanged source tree and path policy can reuse a queue snapshot even after a semantic code/model change. Pipeline-only changes are not currently first-class invalidation inputs.

### 2.2 Parser, extraction, chunking and tokenization

Locked dependencies from Cargo.lock:

| Component | Locked version | Semantic impact |
|---|---:|---|
| tree-sitter | 0.25.10 | Parser behavior / syntax tree |
| tree-sitter-rust | 0.24.1 | Rust grammar |
| tree-sitter-javascript | 0.25.0 | JavaScript grammar |
| tree-sitter-json | 0.24.8 | JSON grammar |
| tree-sitter-typescript | 0.23.2 | TypeScript and TSX grammar |
| tree-sitter-toml-ng | 0.7.0 | TOML grammar |
| tree-sitter-language | 0.1.7 | Grammar ABI/interface |
| tokenizers | 0.22.2 | Token IDs, offsets, special tokens, truncation |

Relevant code facts:
- src/syntax.rs uses Tree-sitter and language-specific grammar crates; parser/extraction logic affects symbols, document structure, imports/exports, diagnostics and syntax-aware chunks.
- src/config.rs reads runtime chunk settings. The active maintenance process reports AMI_CHUNK_MAX_BYTES=3200, AMI_FALLBACK_CHUNK_LINES=120, AMI_FALLBACK_CHUNK_OVERLAP_LINES=20.
- src/indexer.rs sets MAX_EMBEDDING_TOKENS_PER_CHUNK=480 and EMBEDDING_CHUNK_TOKEN_OVERLAP=32; it counts actual model tokens including special tokens with truncation disabled while deriving source offsets.
- FastEmbed 5.13.0's default text max length is 512 unless explicitly overridden. The Jina model's own config advertises 8192, but Amai's current call path does not override FastEmbed's default max length; its 480-token chunk ceiling leaves room for special tokens under that 512-token runtime limit.
- Changes to parser grammar, extraction, normalization, chunk byte/line policy, tokenizer artifact, tokenizer library, token counting, overlap, special-token treatment, or max sequence length are semantic pipeline changes and must invalidate affected documents/generation.

### 2.3 Embedding model and artifact provenance

Locked versions:
- fastembed 5.13.0 (vendored at vendor/fastembed-5.13.0)
- hf-hub 0.4.3
- ort 2.0.0-rc.11 and ort-sys 2.0.0-rc.11
- tokenizers 0.22.2

Active code-index runtime values read from the maintenance process (only non-secret parameters):
- AMI_CODE_EMBED_MODEL=jina_base_code
- AMI_QDRANT_CODE_DIM=768
- AMI_QDRANT_DISTANCE=cosine
- AMI_QDRANT_COLLECTION_CODE=code_chunks_v1
- AMI_QDRANT_ALIAS_CODE=code_chunks_active

FastEmbed's vendored ModelInfo maps jina_base_code to jinaai/jina-embeddings-v2-base-code, dimension 768, ONNX file onnx/model.onnx, and default mean pooling. The current src/embed.rs builder uses the built-in model alias and configured intra-op threads; no document/query prefix is applied for this Jina path. The model registry and query/index preprocessing are semantic inputs.

**Observed local artifact provenance (not yet enforced by the application):**
- Hugging Face repo: jinaai/jina-embeddings-v2-base-code
- Local snapshot/ref commit: 516f4baf13dec4ddddda8631e019b5737c8bc250
- onnx/model.onnx SHA-256: 63363fc178428b74620c6f3780cbc7191883fa5c7f84c0945c45eb5c4256733b (641,517,466 bytes)
- tokenizer.json SHA-256: b01c78a902aa4facb2f47f95449f48e2f7bbfea5d2472ee2f6ce92323c6f86e5 (2,561,316 bytes)
- config.json SHA-256: e426aa684c7f9a95c5f020aa855faf93a24f065f5fad0c9e17b124670cabdea6
- tokenizer_config.json SHA-256: f477aeb15ff9f78d3c1ddf2361d2b0b8b20cf55220f839f29a37f3a18efddd89
- special_tokens_map.json SHA-256: 06e405a36dfe4b9604f484f6a1e619af1a7f7d09e34a8555eb0b77b66318067f

The local Hugging Face cache refs/main points at the same 40-character commit. The public model page currently exposes commit 516f4ba as verified. These are observed provenance facts for the cached artifact, **not proof that the current application pins or verifies these hashes**.

The current path uses FastEmbed's built-in model resolution. In vendored FastEmbed 5.13.0, retrieve_model() resolves a ModelInfo.model_code and pull_from_hf(...); hf-hub Api::model() constructs Repo::new(...), whose default revision is main. ApiRepo::get() can reuse the local main cache reference or download files from the selected repo revision. The current call path does not pass an explicit immutable revision from Amai config and does not verify expected artifact SHA-256 before model load. Therefore different clean installations can resolve different main commits over time, while an existing local cache can continue using its prior referenced commit. Cargo.lock pins crate versions, not these separately downloaded model files.

**Important implementation trap:** the vendored FastEmbed 5.13.0 API does expose UserDefinedEmbeddingModel / TextEmbedding::try_new_from_user_defined, and pinned hf-hub 0.4.3 exposes Repo::with_revision(...) plus ApiRepo.get/info. However, the inspected InitOptionsUserDefined path creates the ONNX session with available_parallelism() and does not expose FastEmbed's regular with_intra_threads() option. Replacing the current model loader naively with this custom-model path would bypass Amai's existing dynamic thread policy. Any pinned-artifact loader must preserve configured/Resource-Governor thread budgets, cancellation boundaries, memory accounting, GPU/provider semantics and session lifecycle; this likely requires a narrowly audited vendor patch or a first-party loader wrapper, not an unreviewed swap.

AMI_MEMORY_EMBED_MODEL=multilingual_e5_small is also active. Memory-card embeddings use the same FastEmbed/ONNX/tokenizer dependency family but a distinct vector domain. A FastEmbed/ORT/tokenizer runtime update can therefore affect both code indexing and memory-card/skill embedding consumers; their model/generation identities must remain separate. The E5 model's current artifact hashes were not established in this audit and are explicitly unknown.

### 2.4 Qdrant collection, point ownership and publication

- src/qdrant.rs::ensure_collection_and_alias() creates the code collection with VectorsConfig::Params(VectorParamsBuilder::new(size, distance)): one **unnamed dense vector**. Current active code vector size is 768 and distance is cosine.
- src/indexer.rs::vector_points_from_embeddings() generates a fresh UUIDv4 per chunk and writes payload fields including project/namespace/document IDs, file_sha256, chunk positions and trust level. The payload does not carry immutable pipeline fingerprint or generation ID.
- Staged write flow pins alias→physical collection, reserves point IDs in PostgreSQL, performs Qdrant InsertOnly write/read-back and only then commits the PG reservation. Durable cleanup markers retain the pinned physical collection. These mechanisms protect staged write/cleanup correctness, but do not provide semantic generation identity.
- sql/000_bootstrap.sql creates ami.code_documents with UNIQUE(namespace_id, relative_path) and ami.code_chunks with point ID + collection alias. A valid global unique index exists on non-null ami.code_chunks.qdrant_point_id.
- replace_document_index_with_document_id_in_client() upserts the document on (namespace_id, relative_path), then deletes/replaces its symbols and chunks in the same PostgreSQL transaction. This is correct for the single current generation, but the existing document uniqueness and destructive chunk replacement do not support side-by-side old/new semantic generations in the same tables without a carefully designed additive schema or migration.
- Point ownership keys and retrieval hydration are built around current point IDs + collection alias + project/namespace/document/file SHA. A generation-aware implementation must add generation/physical-collection identity to ownership, payload validation and hydration, not rely on the alias alone.

### 2.5 Query path and compatibility boundary

- src/retrieval/retrieval_router_semantic.inc encodes a query through embed_query(cfg, query), which calls the process-shared crate::embed::embed_text(cfg, query) using cfg.code_embed_model.
- It checks only vector.len() == cfg.qdrant_code_dim. A different model with the same output dimension can pass this check despite belonging to a different embedding space.
- It resolves the configured mutable alias against the configured physical collection, searches that collection, validates scope/document/file SHA payload and hydrates candidates from PostgreSQL. The scoped hydration identity currently does not include a pipeline/generation fingerprint.
- src/embed.rs caches the code ONNX session by (model alias, intra-op thread count), not immutable model revision or artifact digest. Restarting a process with the same alias but a different upstream artifact is not distinguishable in persisted index provenance.

**Consequence:** changing AMI_CODE_EMBED_MODEL from one 768-dimensional model to another 768-dimensional model can make query vectors semantically incompatible with stored vectors without tripping the current dimension check. A same-alias upstream model artifact change is similarly not represented in the current persisted point/document identity.

### 2.6 Cross-component readers, projections and trigger side effects

The generation boundary is wider than Qdrant semantic search. A source search of production code (excluding test-only hits) found these current PostgreSQL read surfaces in src/postgres/postgres_search_runtime.rs:
- document full-text search and exact path/basename search read ami.code_documents;
- symbol full-text and exact symbol search join ami.code_symbols to ami.code_documents;
- chunk full-text and exact content search read ami.code_chunks joined to ami.code_documents;
- semantic Qdrant hydration reads ami.code_chunks + ami.code_documents and must match the active generation;
- document inventory/hash/root lookup, stale-document enumeration/deletion, namespace counts and status counts read ami.code_documents/code_chunks from src/postgres/postgres_index_maintenance.rs and src/indexer.rs.

This means merely moving semantic vectors into a second Qdrant collection while duplicating PostgreSQL rows would cause duplicate lexical hits, symbols, chunks and document counts unless every surface is explicitly routed through the active generation. It also means a migration that updates only the semantic retrieval router is incomplete.

There is an additional Amai-wide truth/provenance side effect: sql/000_bootstrap.sql attaches deferred trigger trg_ami_code_documents_auto_capture_evidence to INSERT/UPDATE of ami.code_documents, and a delete trigger trg_ami_code_documents_audit_evidence_delete. auto_capture_canonical_evidence() creates/updates canonical evidence nodes for each code_document and audits the old revision on update; it similarly captures code_symbol entities. A candidate generation must not accidentally publish candidate-only or duplicate evidence truth as if it were canonical active source, nor cause destructive stale-evidence audits merely because a candidate generation is discarded. This needs an explicit separation between candidate index artifacts and canonical evidence-source identity, or a rigorously designed trigger/admission protocol. Never disable the existing triggers globally as a shortcut.

The Edge Cache stores source-content/FTS derivatives keyed by project/namespace/path and source SHA, not embeddings. It may remain source-revision keyed only if parser/model generation changes do not change cached source bytes or snippet semantics. If any future extraction-derived metadata is placed in Edge Cache, its key must include the relevant pipeline fingerprint and have a bounded invalidation/rebuild path.

Other consumers also need classification:
- src/status.rs checks configured physical collection existence;
- src/observe/observe_live_infra.rs probes the configured code collection and reports infrastructure telemetry;
- dashboard and observability code may report document/chunk/collection totals and must distinguish active vs candidate/retired generations rather than summing them into one apparently healthy index;
- src/postgres/postgres_project_support.rs contains least-privilege/fixture grants for code tables; any new generation tables must be added to the exact ami_indexer/ami_app role contract and drift verifier without granting broad schema/table access.
- src/postgres_evidence_graph.rs has code-document and code-symbol fixtures; the same canonical evidence entity identity is currently tied to document_id/symbol_id, so the upgrade design must preserve stable source/evidence provenance instead of making each generation a new unrelated source fact.

**Architecture implication:** the design review must account for a canonical active-index projection that serves lexical retrieval, symbol retrieval, chunk retrieval, semantic Qdrant hydration, evidence graph/provenance and dashboards. PostgreSQL active generation remains the selection authority. Candidate generation creation must be side-effect isolated from canonical evidence capture until promotion, and old/candidate/retired counts and health must be reported separately. The existing canonical code_document/source identity and evidence node should ideally remain stable across representation-only model/chunker generations, while versioned generation rows hold derived chunks/vectors.

## 3. Dependency-impact registry derived from the current lockfile

| Package / runtime | Current version/value | Affected contract | Required response to update |
|---|---|---|---|
| tree-sitter + grammar crates | 0.25.10 + exact grammar versions above | AST, symbol extraction, syntax chunks, diagnostics | Re-run parser corpus/golden structure + affected source reindex |
| tokenizers | 0.22.2 | token IDs, offsets, special tokens, truncation | Recompute chunk boundaries; reindex affected code generation |
| fastembed | 5.13.0, vendored | model registry, pooling/output processing, tokenizer wiring, embed semantics | inspect vendor diff/release notes; model golden and generation proof |
| hf-hub | 0.4.3 | model revision resolution, cache/download semantics | pin immutable commit; verify each file digest |
| ONNX Runtime Rust binding | ort/ort-sys 2.0.0-rc.11 | inference execution/output, providers, session options | runtime/provider compatibility and semantic output checks |
| ONNX/native provider binaries | FastEmbed ort-download-binaries-native-tls; CUDA feature enabled | binary ABI, CPU/CUDA execution and reproducibility | binary SHA, linked-library/provider check, CPU/GPU parity and rollback |
| qdrant-client | 1.17.0 | RPC schema, ordering/consistency/status semantics | exact server/client compatibility and failure/alias proof |
| Qdrant server | 1.17.0 observed | collection/vector/payload/index semantics | staged collection contract and server upgrade proof |
| tokio-postgres / postgres-types | 0.7.16 / 0.2.12 | transaction/driver/protocol boundary | PG16 integration + retry/commit ambiguity + ACL/RLS proof |
| PostgreSQL schema | bootstrap SQL + runtime ensure functions; PG16 isolated proof target | persisted source/document/chunk/ownership contracts | additive expand migration, backfill, mixed-version and rollback proof |
| SQLite / Edge Cache | rusqlite 0.33.0, bundled | cache schema, FTS/index behavior, sidecar persistence | cache schema compatibility, invalidation/rebuild and backup/restore |
| Amai source/build | Rust 1.97.0 observed; edition 2024; feature set includes ort/cuda, FastEmbed Hub and native TLS | source algorithms, build feature wiring, native runtime | build fingerprint, lockfile diff, full exact-source tests |

The full dependency lock should **not** be blindly hashed into every document fingerprint: that would force expensive full reindex for unrelated dependency changes. The implementation needs a curated list of semantic dependencies and an explicit classification of runtime-only, semantic, persisted-schema, and wire-contract impact. Conversely, a vendored source change at an unchanged crate version must change the fingerprint, so version-only tracking is insufficient.

## 4. Qdrant generation design implications

The Qdrant documentation distinguishes two update strategies:
- **Named vectors:** add a new vector name, re-embed points in the background and remove the old named vector after migration. This is suitable only if Amai chooses to store multiple vector spaces on the same points and all read/write code explicitly selects the named vector.
- **Separate physical collections + alias switch:** Qdrant explicitly recommends a new collection and alias-based swap for the non-named-vector case. Its alias operations are atomic **within Qdrant**.

Current Amai uses a single unnamed vector and one vector space per code collection. The initial safe-evolution design should therefore prefer an isolated physical candidate collection per semantic generation unless a separate benchmark/architecture review proves named vectors materially better. A Qdrant alias atomic update does **not** make a PostgreSQL active-generation pointer and Qdrant state one cross-store transaction. The canonical generation selection must be durably recorded in PostgreSQL, with explicit transition/replay fencing and reader behavior; no code may assume that Qdrant alias atomicity alone makes a cross-store cutover atomic.

## 5. Leading architecture to validate (not yet approved/implemented)

1. **Canonical pipeline profile:** one normalized, deterministic profile with source-selection policy digest, parser/grammar set, extraction/chunking/normalization contract, tokenizer library + artifact digests, model repo + immutable commit + ONNX/tokenizer file digests, pooling/output/prefix/truncation/max-length contract, vector dimension/metric/payload schema, relevant dependency/build identities and persisted schema contracts. Store a separate execution profile for thread counts, batch sizes, CPU/GPU provider and resource policy when proven not to affect semantic output.
2. **Persisted provenance:** each document/chunk generation stores pipeline_fingerprint, generation_id, source SHA/size, vector contract and artifact identity. Snapshot, queue manifest/cursor, Qdrant payload, cleanup marker and proof manifest carry the same IDs. Missing legacy identity is legacy/unknown, never silently equal to the new fingerprint.
3. **Generation isolation:** additive PostgreSQL generation tables (or an equally safe alternative) hold candidate documents/symbols/chunks and unique generation-scoped point ownership. Preserve legacy code_documents/code_chunks contracts during expand and rollback windows; do not overwrite old document/chunk rows while a candidate generation is incomplete.

   Canonical source/document identity and its evidence-graph reference should remain stable across representation-only parser/model/chunker generations. The generation-specific tables should store derived parser structures, symbol occurrences, chunks and vectors; candidate rows must not reuse the current ami.code_documents/ami.code_symbols insert/update/delete paths that trigger canonical evidence capture and stale-evidence audit. Promotion needs an explicit idempotent evidence projection for the active representation; discard/rollback of a candidate must not create or stale canonical evidence nodes.
4. **Physical Qdrant generations:** candidate physical collection stores the candidate vectors and payload tagged with generation/fingerprint. The PostgreSQL registry stores collection name, dimensions, metric, model artifact identity and status; physical collection name is immutable for that generation.
5. **Reader contract:** one PostgreSQL-selected active generation binds query model artifact, tokenizer/pre/post-processing, vector name or collection, dimension/metric and payload generation. Retrieval must fail closed or use an explicitly compatible legacy route if model/generation identity is unknown. Same-dimension mismatch must be impossible, not merely caught by vector length.
6. **Cutover:** create candidate → bounded resumable backfill → catch up all source changes since candidate snapshot → independently verify source inventory/PG/Qdrant set parity, point ownership, ACL/RLS and semantic golden set → drain old readers/writers or retain a fully compatible old-generation read route → change canonical PG active-generation pointer under a durable transition protocol → verify all readers use the selected generation → observe. Qdrant alias change, if retained for compatibility, is a separately recorded/idempotent projection, not the source of truth.
7. **Rollback freshness:** retaining old vectors alone is insufficient. If sources change after cutover, the previous generation becomes stale unless it is dual-written, receives durable replay of all changes since its watermark, or is caught up from a fresh source snapshot before rollback. The migration design must explicitly pick and prove one mechanism. Old binary rollback must restore a compatible collection/model pair before old processes restart. If the old generation cannot be made current within a bounded time, the correct recovery may be a forward fix, not an immediate claim of rollback readiness.
8. **Retirement:** keep old model files and generation for the full rollback/observation window. Cleanup is separate, audited and blocked until no readers can use it, candidate health is stable, rollback/replay obligations are resolved and backup/restore is proven.

**Global scope warning:** the code Qdrant collection is shared across project/namespace scopes. A single global generation switch must prove complete coverage of all registered scopes. The five unavailable registered roots and retained production Qdrant-only legacy points already recorded in Stage 2 are therefore relevant: a candidate generation must not silently omit unavailable scopes or promote an incomplete corpus. A per-scope generation strategy could reduce this coupling, but would materially change query fan-out and retrieval ranking and requires its own architecture/performance proof.

## 6. Cross-component compatibility matrix

| Update class | Existing index valid? | Required action |
|---|---|---|
| Logging/telemetry-only change, proven no semantic/persisted effect | yes | ordinary guarded binary release |
| CPU quota / intra-op threads / batch size, proven same vector outputs | usually yes | execution-profile revision, benchmark and determinism check |
| Tree-sitter engine/grammar or extraction rule | no for affected parser scope | new parser pipeline generation + reindex |
| Chunk bytes/lines/tokens/overlap or tokenizer/library/artifacts | no | new chunking/tokenizer generation + reindex |
| Embedding weights/revision/pooling/prefix/normalization/truncation | no | new model generation + re-embed and semantic comparison |
| Embedding output dimension, vector metric, vector schema | no | new vector contract; current unnamed-vector design requires candidate collection |
| Qdrant payload schema / point-ID contract | maybe, but readers/writers must support both | expand schema, mixed-version proof, backfill if needed |
| PostgreSQL document/chunk schema | depends on reader/writer compatibility | additive migration, old+new process matrix, rollback/forward-fix |
| Edge Cache schema/content key | cache-dependent | versioned cache schema, invalidate/rebuild; never make cache canonical truth |
| FastEmbed / ORT / native provider update | unproven until checked | inspect exact source/release/advisories, artifact hashes, CPU/GPU parity and semantic golden set |
| Qdrant/PostgreSQL client/server upgrade | unproven until checked | exact wire/transaction/consistency tests against deployed server version |

## 7. Pre-implementation role-lens audit

- **Architecture:** source revision and semantic pipeline revision must be different identities; one generation registry and one canonical active pointer are needed. Current queue reuse does not include model/parser/chunker semantics.
- **Data / consistency:** current document unique key and destructive chunk replacement are single-generation assumptions. Additive generation tables are safer than altering legacy contracts in-place; point ownership and hydration must include generation identity.
- **ML / retrieval:** the model label and vector dimension are not an embedding-space identity. Query encoder and stored vectors must come from the same pinned artifact + tokenizer + preprocessing profile. Same-dimension model swaps are a concrete silent failure mode.
- **Supply-chain / security:** lockfile pinning is insufficient for remote model weights. Pin immutable Hub revision and independently verify all ONNX/tokenizer artifacts; preserve provenance and reject any unexpected/missing digest. Do not load mutable main/latest.
- **SRE / release:** migration needs a durable candidate state, worker drain, resumable backfill, catch-up watermark, cutover fencing, stop conditions and an explicit rollback freshness mechanism. Cross-store alias switching is not a transaction with PostgreSQL.
- **Performance / operations:** full candidate collection temporarily doubles vector storage and adds embedding/I/O load; backfill must be bounded by Resource Governor and measured with queue age, RSS, IO, latency, fairness and recovery time. A global candidate cannot pass while roots are silently missing.
- **Adversarial QA:** inject crashes after candidate creation, partial Qdrant insert, PG ownership commit, active pointer switch, alias projection, resume and retirement; test digest mismatch, old/new reader/writer mixes, source drift while backfill runs, query/index dimension+fingerprint mismatch, and rollback after source updates.
- **Maintainability:** dependency impacts belong in one curated registry, not duplicated version literals. Runtime-only vs semantic vs persisted/wire changes need an explicit reason and proof. An inert config file that code does not read must not be mistaken for enforcement.

## 8. Research claim/evidence ledger

| Claim | Status | Evidence |
|---|---|---|
| Current snapshot/queue identity omits model/parser/chunker fingerprint | OBSERVED | src/indexer.rs CodeIndexSnapshot/CodeIndexSourceRevision; src/maintenance.rs CodeIndexQueueManifest/Cursor |
| Current code Qdrant collection uses one unnamed vector | OBSERVED | src/qdrant.rs::ensure_collection_and_alias() uses VectorParamsBuilder::new(size, distance) |
| Current query path only checks vector dimension, not model fingerprint | OBSERVED | src/retrieval/retrieval_router_semantic.inc |
| Current FastEmbed built-in model path does not pass immutable revision/hash from Amai | OBSERVED | vendor/fastembed-5.13.0/src/text_embedding/impl.rs, vendor/fastembed-5.13.0/src/common.rs, vendor/hf-hub-0.4.3/src/lib.rs and src |
| hf-hub 0.4.3 supports Repo::with_revision; ApiRepo supports get and info | DOCUMENTED + OBSERVED | https://docs.rs/hf-hub/0.4.3/hf_hub/struct.Repo.html and https://docs.rs/hf-hub/0.4.3/hf_hub/api/sync/struct.ApiRepo.html; vendored exact source |
| Qdrant supports named-vector expansion or separate collection + alias-based switch for current unnamed-vector style | DOCUMENTED | https://qdrant.tech/documentation/faq/qdrant-fundamentals/ and https://qdrant.tech/documentation/manage-data/collections/ |
| Qdrant alias operations are atomic within Qdrant only | DOCUMENTED | Qdrant collection aliases documentation above |
| PostgreSQL ALTER TABLE subcommands have different lock levels; many obtain ACCESS EXCLUSIVE unless stated otherwise | DOCUMENTED | https://www.postgresql.org/docs/16/sql-altertable.html |
| The cached Jina model is commit 516f4... with the file digests listed above | OBSERVED locally; commit corroborated by public page | local .fastembed_cache refs/snapshot + SHA-256; https://huggingface.co/jinaai/jina-embeddings-v2-base-code/commit/516f4baf13dec4ddddda8631e019b5737c8bc250 |
| The cached E5-small artifacts and the production active collection's complete per-point pipeline provenance are known | UNVERIFIED | not established in this audit |

## 9. Open implementation gates (must all pass before semantic update is called safe)

1. Deterministic pipeline profile/fingerprint builder with a curated semantic dependency registry, vendor-source digest coverage, model artifact digests and canonical serialization tests.
2. Immutable model resolver pinned to exact Hub commit and expected file hashes; tamper/missing/wrong-revision tests; preserve ONNX thread/provider/memory-budget semantics.
3. Legacy inventory/bootstrap: derive a verified baseline identity for the current active code collection or explicitly mark legacy/unknown and rebuild; never infer identity solely from AMI_CODE_EMBED_MODEL.
4. Additive PostgreSQL generation registry, active pointer, candidate document/chunk/symbol/point ownership and durable transition state; exact least-privilege ami_indexer/ami_app grants, RLS/read-only compatibility and migration idempotency.
5. Generation-aware Qdrant collection creation, point payload, staged write/compensation/replay/cleanup and exact PG↔Qdrant parity.
6. Query reader chooses model artifact and physical vector generation from the same canonical PostgreSQL generation record; tests explicitly reject same-dimension wrong-model query vectors.
7. Candidate backfill and live source catch-up; unavailable roots/legacy points cannot be silently dropped; durable resume/idempotency and budget/fairness proof.
8. Old/new app × schema × generation compatibility matrix; crash/failure injection around each cross-store boundary; rollback after post-cutover source changes; backup/restore rehearsal.
9. Semantic golden set, scope/ACL/RLS, parser coverage/chunk fidelity, exact point ownership, queue-age/time-to-visible and resource/latency non-regression.
10. Post-implementation independent role-lens audit and exact-source proof; stage status remains PARTIAL until the acceptance evidence exists.

**Current disposition:** Safe semantic upgrade/reindex is OPEN / NOT_IMPLEMENTED. This audit is not a PASS, deployment authorization, or production migration. Existing Stage 1 point-identity acceptance and latest isolated Stage 2 point-ID/lifecycle proof remain valid only for their recorded scope; they do not prove generation upgrade safety.

## 10. Exact-source cross-component revalidation — 2026-11-13 13:33 MSK

This section adds only claims rechecked against the current worktree. It does not rely on the previous audit text as proof. Paths below were read in the active checkout at HEAD `50ef0d7cb012921f4440a651682d08869f03c1b1`; the pre-existing tree remained dirty (169 entries). No source/schema/DB/Qdrant/service/release files were changed during this revalidation.

### 10.1 Reuse and queue completion are pipeline-blind

- `src/indexer.rs::CodeIndexSourceRevision` persists only size and source SHA. `CodeIndexSnapshot` persists root, project, namespace, path-policy digest, changed paths and those source revisions; it has no semantic fingerprint or generation.
- `append_code_index_snapshot_hash_batch()` considers an existing PostgreSQL document reusable when source SHA, repository root and absolute path match, and adds a path for reindex only when that comparison or Edge Cache source-SHA comparison fails.
- `src/maintenance.rs::CodeIndexQueueManifest` persists artifact version, snapshot ID, reconciliation base and snapshot. The v2 manifest reuse predicate checks artifact version, reconciliation base, root/project/namespace and `snapshot_paths_are_safe()`. Cursor v1 binds to snapshot ID and changed-path index only. Neither includes a semantic pipeline revision.
- `validate_code_index_snapshot()` checks root, current path policy, bounded inventories, canonical paths, source SHA format, changed-path membership and ordering; it does not compare parser/chunker/tokenizer/model/vector identity.

**Consequence confirmed:** once source bytes/path policy are unchanged, a parser, grammar, chunker, tokenizer or model change can leave both snapshot and persisted cursor reusable. There is no mandatory pipeline-only invalidation signal that forces the affected files through the indexer again. This is a concrete correctness defect, not just a missing release dashboard.

### 10.2 Runtime Resource Governor can silently change persisted semantic output

- `src/indexer.rs::index_project_with_batch_limit()` supplies a Tree-sitter progress callback. When Resource Governor admission refuses preflight or observed AST growth, the callback cancels AST work.
- `src/syntax.rs::analyze_inner()` returns errors whose messages identify cancellation during preflight, parser initialization, parse, or AST projection by the memory admission guard.
- `src/indexer.rs::analyze_file_from_bytes()` currently catches any such error using a string match for `memory admission guard` and calls `fallback_analysis()` instead of propagating a retryable admission outcome.
- `fallback_analysis()` persists empty structure/import/export/call-reference/diagnostic/symbol results and lexical fallback chunks, while successful Tree-sitter analysis persists AST-derived structures, symbols and parser chunks. The resulting `analysis_mode` is `lexical_fallback` versus `ast`.
- The maintenance worker already understands `indexer::ResourceGovernorAdmissionClosed`: on that typed error it preserves the queue cursor, marks admission closed, requeues the root and retries after admission reopens. Cursor advancement occurs only after a successful bounded batch.

**New finding:** for a parser-supported file under the current Tree-sitter size limit, transient memory pressure can change the durable derived representation while source SHA and semantic config remain identical. A later unchanged-source pass may then consider the degraded document current and never restore its AST projection. Therefore thread/budget/provider settings cannot be labelled execution-only until output invariance is demonstrated. At minimum, an explicit Resource Governor cancellation must not be silently published as a completed lexical fallback. The safe local correction is to map the typed Tree-sitter admission-cancellation condition to `ResourceGovernorAdmissionClosed`, leave the file unpublished, and let the existing cursor/requeue contract retry it. Ordinary unsupported-language/over-size policy and genuine parser-failure fallback remain separate and must be explicitly identified in pipeline provenance.

### 10.3 Reader and projection inventory, with exact current identity gaps

Current source readers were rechecked in `src/postgres/postgres_search_runtime.rs`:
- document full-text and exact path/basename search select directly from `ami.code_documents`;
- symbol full-text and exact symbol search select `ami.code_symbols` joined to `ami.code_documents`;
- chunk full-text and exact content search select `ami.code_chunks` joined to `ami.code_documents`;
- scoped Qdrant candidate hydration joins point ID + project + namespace + document + collection alias and optional file SHA, then requires exactly one matching row; no pipeline fingerprint or generation is compared;
- document structures and scoped symbols for context/restore consumers read the same current document/symbol rows;
- `namespace_has_vector_points()` tests only whether current chunk rows have non-null point IDs.

Maintenance and inventory readers were rechecked in `src/postgres/postgres_index_maintenance.rs` and `src/indexer.rs`:
- namespace document metadata/hash lookups and stale-document page enumeration/deletion use the one current `ami.code_documents` set;
- point cleanup enumerates `ami.code_chunks` by document and collection alias;
- project/namespace counts and global status counts count the one legacy canonical document table;
- parity and duplicate-ID probes in `src/indexer.rs` operate against the same table contracts.

**Additional consumer trace:** `src/retrieval/retrieval_context_pack_prepare_scope.inc` calls document full-text, symbol full-text and chunk full-text readers for namespace context preparation; it separately calls `list_document_structures_for_namespace_paths()` and `list_document_symbols_for_namespace_paths()` for workspace context. `src/retrieval/retrieval_router_semantic.inc` calls `namespace_has_vector_points()` before semantic retrieval, performs Qdrant candidate search, then hydrates via `list_chunks_by_scoped_qdrant_candidates()`. Thus generation selection must be applied before context packing as well as inside semantic hydration; otherwise context packs can combine document/symbol structures from one generation with chunks from another.

**Consequence:** generation support cannot be implemented by switching only the Qdrant collection or only semantic retrieval. Exact/lexical paths, symbols, document structures, context consumers, stale cleanup, source-inventory reuse, counts/health and Qdrant hydration need a single explicit active-generation read contract. Otherwise mixed generations can leak into lexical results or maintenance can delete/overcount active and candidate data.

### 10.4 Canonical document mutation has evidence side effects

Rechecked:
- `sql/000_bootstrap.sql` installs `trg_ami_code_documents_auto_capture_evidence` on document insert/update as a deferred constraint trigger and `trg_ami_code_symbols_auto_capture_evidence` on symbol insert/update.
- It also installs delete-audit triggers for documents and symbols.
- `replace_document_index_with_document_id_in_client()` upserts one document on `(namespace_id, relative_path)`, deletes all prior symbols/chunks for its document ID, then inserts the new representation inside one PostgreSQL transaction.

**Trigger body revalidation:** `ami.auto_capture_canonical_evidence()` on UPDATE first calls `ami.audit_stale_evidence_entity()` for the old document or symbol; a document update also loops through all currently linked symbols and audits each one. It then calls `ami.capture_evidence_entity()` for the new document/symbol. The DELETE trigger similarly audits the deleted canonical entity, and deleting a document also audits its dependent symbols. Thus even a metadata-only representation rewrite on a canonical row has evidence-history side effects.

**Consequence:** candidate generation writes must not reuse these canonical source/evidence mutation paths as if each representation were a new source fact. Candidate discard must not emit stale-source audit events; candidate build must not publish duplicate evidence facts; promotion cannot naively UPDATE canonical document/symbol rows on every generation flip without defining the intended evidence lifecycle. The generation design must preserve stable canonical source/evidence identity and make representation-only candidate state side-effect isolated until the explicitly designed promotion/evidence projection.

### 10.5 Edge Cache is source-content projection, not parsed-generation cache

Rechecked `src/edge_cache.rs`:
- `cached_documents` and its FTS table contain project/namespace/path, source SHA, source content, snippet preview and cache timestamp.
- `document_revision_matches()` and `document_revision_mismatches()` compare only cached source SHA for a scope/path.
- Writes replace the cached source-content row and FTS entry for the same scope/path; snippet sidecar is a derived read optimization.
- The inspected cache code contains no AST, symbol, chunk or embedding artifacts.

**Disposition:** keep Edge Cache source-revision keyed for the current contract. It is not required to change for a parser/model-only generation if source bytes and snippet semantics remain unchanged. Revisit if derived parser/model data is added to it; then its identity/invalidation must include the relevant pipeline fingerprint.

### 10.6 Dependency registry refinement and runtime classification

The curated registry must include more than Cargo package versions:
- source-selection semantics: `language::detect`, supported file/name rules, project/global ignore policy and digest, walker behavior, size/AST eligibility limits;
- parser semantics: Tree-sitter runtime + exact grammar crates, supported-language registry, AST extraction/projection queries and output mapping;
- chunk semantics: AST and fallback chunk algorithms, line/byte limits, Unicode/newline handling, token splitting and overlap;
- tokenizer semantics: tokenizers crate plus model-provided tokenizer.json/config/special-token artifacts, offsets, special-token mode, truncation/max length;
- embed semantics: FastEmbed and vendored-source digest, hf-hub resolution, immutable model commit and every ONNX/config/tokenizer digest, pooling/output processing, prefixes/normalization and vector dimension;
- vector/query semantics: metric, vector name/unnamed-vector contract, payload schema, point-ID rules, query preprocessing and generation-bound hydration;
- persistence/reader semantics: relevant PostgreSQL schema/migration contract, Qdrant collection/payload/index contract, and Edge Cache schema only when its content contract changes.

Execution-only classification is conditional, not assumed. CPU thread count, batch size, memory admission, CPU/GPU provider and pacing may be excluded from the semantic fingerprint only after proving identical semantic outputs. The newly revalidated AST-cancellation path violates that condition today. The resource-cancellation correction above is therefore a correctness prerequisite for declaring those adaptive controls execution-only.

### 10.7 Exact dependency-to-semantic-contract crosswalk — source revalidation

Current lockfile/config facts, checked after the typed-cancellation patch:

| Semantic surface | Current source of behavior | Locked/runtime dependency | Change impact requiring invalidation |
|---|---|---|---|
| File-language detection | `src/language.rs::detect` extension/basename map and `source_kind` | Amai-owned code; no parser crate by itself | extension mapping, source kind, fallback eligibility and selected parser |
| Parser dispatch | `src/syntax.rs::resolve_language` | `tree-sitter 0.25.10`; grammars: Rust 0.24.1, TOML NG 0.7.0, JavaScript 0.25.0, JSON 0.24.8, TypeScript 0.23.2 (both TS and TSX); `tree-sitter-language 0.1.7` | runtime + each grammar ABI/grammar/query/projection changes AST, symbols, structures, imports/exports, diagnostics and AST chunks |
| Chunking/token accounting | `src/syntax.rs` AST chunk builders; `src/indexer.rs` fallback/byte/token split, source offsets, special-token count | Amai-owned logic; `tokenizers 0.22.2` (Cargo.toml requirement 0.22.0) | byte/line/overlap/UTF-8/token boundaries, tokenizer behavior, truncation/special-token semantics alter persisted chunks and vector inputs |
| Model registry/artifact resolution | `src/embed.rs::code_embedding_model`; vendored FastEmbed model registry `vendor/fastembed-5.13.0/src/models/text_embedding.rs` | vendored `fastembed 5.13.0`; `hf-hub 0.4.3`; `ort 2.0.0-rc.11` + `ort-sys 2.0.0-rc.11`; ONNX Runtime binaries under pinned repository path | model enum/repository/file path, upstream immutable commit, ONNX and tokenizer/config files, ORT execution/provider, pooling/normalization/prefix/max length/output transform and dimensions |
| Model-specific input/output | FastEmbed `text_embedding/impl.rs`, `common.rs`, model registry; Amai embed call sites | FastEmbed 5.13.0 + tokenizers 0.22.2 + ONNX Runtime | tokenizer files `tokenizer.json`, `config.json`, `special_tokens_map.json`, `tokenizer_config.json`; pooling, max length, special tokens, normalization and output key |
| Vector persistence/reader contract | `src/qdrant.rs`, `src/postgres/postgres_search_runtime.rs`, `src/postgres/postgres_index_maintenance.rs`, `sql/000_bootstrap.sql` | `qdrant-client 1.17.0`; `tokio-postgres 0.7.16`; deployed Qdrant/PostgreSQL server versions | collection/alias/vector config, dimensions/metric, payload indexes, point identity, PG uniqueness/ownership/evidence triggers, reader and cleanup query semantics |

**Exact current model resolution and preprocessing evidence:** `jina_base_code` maps to FastEmbed `JinaEmbeddingsV2BaseCode`, model repository `jinaai/jina-embeddings-v2-base-code`, file `onnx/model.onnx`, declared dimension 768. Vendored FastEmbed 5.13.0 selects mean pooling for Jina and L2-normalizes the pooled output. It loads `tokenizer.json`, `config.json`, `special_tokens_map.json` and `tokenizer_config.json`; tokenizer max length is `min(512, model_max_length)`, padding is `BatchLongest`, and `encode_batch(..., true)` adds special tokens. Amai's source chunking clone explicitly disables truncation for byte-offset mapping, then counts model-input tokens with special tokens enabled and splits chunks before the actual model tokenizer can truncate them. These behaviors and vendored implementation digest are semantic fingerprint inputs. FastEmbed `pull_from_hf()` calls `ApiBuilder::build()?.model(model_name)` without an explicit revision; `text_embedding/impl.rs` fetches the ONNX model file and then loads the four tokenizer/config files by path from the same repository. `retrieval_support_cache.inc::embed_query()` delegates to `src/embed.rs`; the process cache key is only `(model alias, intra_threads)`, and the query cache key is raw query text. Neither cache identity includes the HF commit or artifact digests. The repository cache may pin a downloaded blob locally, but current Amai configuration does not record a required immutable commit and expected digest set. This confirms the model provenance gap; it does not mean the currently deployed cached bytes changed.

**Important source-map mismatch:** `language::detect()` labels several extensions with parser names (Python, Go, Java, Kotlin, C++, C#, Ruby, PHP, Swift, Scala, Bash, SQL, YAML, Dockerfile, Markdown), but `syntax::resolve_language()` currently has grammar dispatch only for Rust, TOML, JavaScript, TypeScript, TSX and JSON. `syntax::supports()` delegates to `resolve_language()`; therefore those other detected parser names do not run Tree-sitter in this checkout and follow lexical fallback. A new pure regression, `detected_language_without_active_tree_sitter_grammar_uses_lexical_fallback`, now verifies this exact distinction for Python (`language=python`, `ast_eligible=false`, `analysis_mode=lexical_fallback`, bounded chunks retained). The fingerprint registry must preserve both the detection map and the actually active grammar dispatch; adding a grammar for an already-detected extension is a semantic change and needs reindexing even if the file extension mapping does not change.

**Current persisted projection shape, rechecked against `sql/000_bootstrap.sql` and `src/indexer.rs`:**

- `ami.code_documents`: one canonical row per `(namespace_id, relative_path)`; source identity `file_sha256`, path/root, language/source_kind, raw content, `metrics`, AST/fallback `structure/imports/exports/diagnostics`, generic `metadata` containing `git_commit_sha`, `parser_language`, `ast_eligible`, `analysis_mode` (`ast` or `lexical_fallback`) and `call_references`; generated PostgreSQL `search_vector` over path/language/source_kind/content.
- `ami.code_symbols`: symbol name/kind, line/byte spans and JSON metadata; generated FTS over name/kind/metadata.
- `ami.code_chunks`: chunk index/count, line/byte spans, extracted source content, chunk metadata, Qdrant point UUID + collection alias; generated FTS over content/metadata. A global partial unique index currently enforces unique non-null `qdrant_point_id` across the entire table (not merely per collection/alias); generation-aware ownership must preserve this invariant or replace it with an explicitly proven composite ownership contract.
- Current Qdrant payload builder `vector_points_from_embeddings()` writes project/namespace IDs + codes, repo root, relative/absolute path, language/source_kind, document ID, source SHA, chunk index/count, line spans and `trust_level=local_repo`. It has no parser/chunker/tokenizer/model artifact digest, semantic fingerprint or generation ID.
- Qdrant point IDs are currently generated with `Uuid::new_v4()`; PostgreSQL chunk rows are the ownership authority. The vector space is implied by configured alias/model/dimension rather than persisted as an immutable per-point generation identity.
- Edge Cache remains source-content + SHA keyed, not an AST/chunk/model cache (see §10.5).

**Build/runtime profile recheck:** current builder is `rustc 1.97.0 (2d8144b78, LLVM 22.1.6)`, target `x86_64-unknown-linux-gnu`, on Linux kernel 7.3.0-10-generic. `.cargo/config.toml` pins `ORT_LIB_LOCATION` to the repository's static `libonnxruntime.a` (93,035,232 bytes; SHA-256 `eb838a36d8415e86f36d1868328e785fb46a38548935c41a3ae4185d7331440d`). The path-patched FastEmbed 5.13.0 vendor tree contains 58 files; deterministic sorted-path/file-hash tree digest is `91cdd19c89a28ea3d4fcee3702242933f34155d0827d0e610fa756b52e8a620b`; `.cargo_vcs_info.json` reports upstream VCS commit `5b72a75ccf85fcb6b9aff90787bf9ce5954dd137` with `dirty=true`. This tree digest, not the crate version alone, must be part of model runtime provenance. These are observed build/runtime facts, not yet a canonical release manifest. Do not infer CUDA inference from the presence of the CUDA Cargo feature or the Resource Governor's CUDA capability probe: the current FastEmbed `InitOptions` call sites shown here set model and thread count but do not explicitly pass an execution provider.

**Compatibility implication:** a crate version alone is insufficient for the model: upstream HF repo commit and digest of every loaded ONNX/tokenizer/config artifact must be persisted. Likewise a parser runtime version alone is insufficient without the exact grammar crate versions and Amai-owned AST projection logic. The lockfile pins the Rust dependency graph but does not pin the remote HF model repository revision or bytes. PostgreSQL generated FTS columns and Qdrant collection/alias/vector config are also part of the persisted read contract, not implementation details. A new generation therefore needs to distinguish representation version from canonical source/document/evidence identity; merely adding a fingerprint to Qdrant payload or swapping alias is not enough.

**Version-impact matrix (initial, source-derived; to be completed with compatibility and migration fixtures):**

| Change class | Persisted surfaces affected | Required invalidation / rollout consequence |
|---|---|---|
| File detection, source-kind, ignore/path-policy or traversal semantics | snapshot inventory, document source metadata, source-content cache scope | invalidate/rebuild affected inventory; prove excluded-file stale cleanup and root confinement |
| Parser runtime, grammar, query, AST projection, diagnostics or symbol extraction | document structure/import/export/diagnostics, symbols, AST chunks, generated FTS | reanalyze affected documents; rebuild symbols/chunks; keep old projection readable until generation promotion |
| AST/fallback chunking, byte/line/overlap/UTF-8 policy | chunk boundaries/content/metadata, chunk FTS, Qdrant vectors/payload | rebuild affected chunk generation and vectors; old point IDs remain owned by old generation |
| Tokenizer files/config/special tokens, offsets, truncation, max length, token splitting | source chunk spans/counts, vector input bytes/tokens, all embedding outputs | rebuild chunks if boundaries change; otherwise at least re-embed all affected vectors under a new semantic generation |
| Embedding model repository commit, ONNX bytes, external initializers, pooling, normalization, prefixes, output key or dimension | all semantic vectors, vector config, query embedder/cache identity | immutable artifact verification; new candidate collection/generation; backfill/parity; one active query/index pair |
| Qdrant client/server protocol, collection schema, vector name/distance, payload/index schema, point-ID or alias semantics | vector collection and all semantic hydration/cleanup/ownership readers | compatibility gate; candidate collection when vector contract changes; dual-version reader tests; no alias-only switch |
| PostgreSQL schema, generated FTS config, uniqueness, evidence triggers, reader SQL or role grants | canonical documents/symbols/chunks, FTS, evidence graph, every lexical/exact/context/status/cleanup reader | additive migration first; preserve old readers and canonical evidence identity; verify RLS/grants, triggers, counts and rollback |
| Resource Governor CPU/memory/thread/batch/I/O controls | normally execution scheduling only; cancellation/retry may alter whether output is published | exclude from semantic fingerprint only after byte-identical output proof under different settings; denial must retry, not publish degraded output |
| Toolchain/build flags/native ONNX provider/OS runtime | parser/model execution and potentially numeric output | record build/runtime profile; numerical compatibility tests; classify as semantic if output vectors/AST differ |

The matrix is not a claim that every change requires a full repository reindex: invalidation scope must be derived from the dependency graph and verified fixtures. A change that affects only embedding vectors can preserve canonical source/document/symbol identity while building a new vector generation; a change to AST/symbol/chunk semantics affects those persisted projections too.

### 10.8 Crosswalk role-lens challenge — 2026-11-13 13:55 MSK

- **Architecture:** source SHA and path-policy digest describe inputs, not derived representation. Need one canonical semantic registry that binds detector/parser/grammar/chunker/tokenizer/model/pre-postprocessing/vector contract and generation. Avoid per-table or per-service ad-hoc versions.
- **Data/integrity:** current document identity is stable per namespace/path and evidence triggers attach to canonical document/symbol writes. Candidate generations must not duplicate source evidence or change canonical source identity. Keep representation ownership additive and isolated until promotion.
- **Retrieval/ML:** lexical documents, symbols, structures, chunks and Qdrant semantic points are all derived projections. A single active-generation read cut must cover full-text/exact search, symbols, context pack/restore, scoped Qdrant candidate hydration and query embedder. Query and indexed model artifacts must be identical, not merely same vector dimension.
- **Security/privacy:** generation rows and candidate vectors must preserve project/namespace isolation, RLS/grants and trust/source metadata; normal readers and telemetry must not expose candidate generations before activation.
- **SRE/recovery:** rollout requires bounded catch-up, dual-generation parity, explicit activation, rollback freshness after writes, restart-safe cursors and old-generation retention. A collection alias switch alone cannot prove PG/reader/cleanup cutover.
- **Performance:** candidate generation duplicates storage, vectors, inference and IO. It must share the existing adaptive Resource Governor and fairness/budgeting, not start a second worker/governor. Source-content Edge Cache can remain independent.
- **Adversarial QA:** challenge mixed-version readers, changed HF artifact under stable alias, grammar addition for already-detected extensions, dimension-compatible but semantically different models, partial candidate backfill, evidence-trigger duplication, cleanup during cutover and rollback after concurrent writes.
- **Maintainability/supply chain:** pin exact HF commit and digest all loaded artifacts; record lockfile checksums for crates and toolchain; keep the dependency-to-contract registry as the single source of truth and derive fingerprint deterministically from it.
- **Independent acceptance:** this is an exact-source audit by one external executor using independent role lenses, not separate human approvals. No architecture design or schema change is accepted by this review.

### 10.9 Generation architecture constraints and options — OPEN, NOT A DECISION

Exact-source tracing exposes several design constraints that must be resolved before schema work:

1. **Generation granularity vs query vectors.** `semantic_chunks()` currently embeds the query once and searches all visible project/namespace scopes with that one vector. Different active embedding models/vector spaces per namespace would make that one vector invalid for some scopes. Either enforce one global active semantic generation for the code index, or redesign retrieval to group scopes by generation and embed once per distinct immutable model/preprocessing profile. A per-namespace pointer is not automatically compatible with the current query path.
2. **Existing canonical uniqueness.** `ami.code_documents` is unique on `(namespace_id, relative_path)`; `ami.code_chunks` has a global unique index on every non-null `qdrant_point_id`. Existing readers and maintenance assume one canonical row set. Simply adding a generation column to payload/metadata cannot hold old and candidate generations in the existing tables without revisiting uniqueness/FKs and every query.
3. **Canonical source vs derived projection.** One viable shape is stable source/document identity keyed by namespace/path + immutable source SHA, with separate generation-scoped document projections, symbols and chunks. Candidate generation writes remain side-effect isolated; an active-generation pointer selects one coherent projection set. Another viable shape is staging generation tables followed by a transactionally materialized canonical projection switch. Both need exact reader and rollback analysis before selection.
4. **Evidence semantics.** Current evidence triggers audit old document/symbol revisions on UPDATE, including dependent symbols when a document changes, and capture new entity revisions. Candidate generation must not trigger these paths. Promotion of a new parser/symbol generation may legitimately stale old symbol evidence and capture new symbol evidence, but the transaction/replay contract and stable document evidence identity must be explicit.
5. **Qdrant authority and cutover.** Current semantic route resolves one configured alias and one configured collection; point IDs are globally unique in PostgreSQL and each point is hydrated against PG ownership. A candidate collection must be fully populated/verified before becoming queryable. Decide whether PG active-generation pointer resolves a physical collection directly or a Qdrant alias is switched under a persisted promotion state machine. A bare alias switch is not a cross-store atomic commit; crash between Qdrant and PG changes must fail closed and recover deterministically.
6. **Rollback freshness.** Retaining an old collection is insufficient if writes after cutover only reach the new generation. Rollback requires bounded dual-write, durable change replay/catch-up, or an explicitly accepted rollback point that cannot claim freshness beyond it. The same adaptive Resource Governor must budget old+candidate writes and storage/IO.
7. **Read surface completeness.** Active generation selection must govern document/symbol/chunk FTS, exact path/symbol/chunk search, workspace structures/symbols, semantic candidate search/hydration, context pack assembly, status/counts, stale cleanup, parity checks and source-revision reuse. No subsystem may infer the active generation from a different alias/config cache.

**Candidate architecture comparison (no option accepted yet):**

| Option | Shape | Advantages | Blocking risks / proof needed |
|---|---|---|---|
| A. Generation-scoped projection tables + one active pointer | Stable canonical source identity; immutable generation metadata; generation-specific document/symbol/chunk projections; Qdrant physical collection per generation; one global active pointer selects PG + Qdrant + embedding profile | Bounded candidate backfill; atomic PG pointer switch for all PG readers; old generation remains intact; candidate writes avoid canonical evidence triggers | Every PG reader/context/count/cleanup path must join active generation; evidence graph must explicitly project active symbol evidence; source changes during backfill need durable replay; pointer lookup/cache must be coherent; RLS/grants/index/storage overhead |
| B. Candidate staging then materialize into current canonical tables | Build candidate projections separately, then transactionally replace current `code_documents`/`code_symbols`/`code_chunks` and update vector alias | Existing readers remain unchanged until promotion; smaller reader API surface | Global promotion transaction may be too large; document/symbol evidence triggers audit old entities; FTS/index rebuild and all-row locks; Qdrant alias and PG transaction are not atomic; no partial promotion visibility allowed; rollback after post-switch source writes remains difficult |
| C. Add generation columns to current tables | Keep old and new rows in the existing tables and filter by generation | Potentially fewer parallel table families | Existing `UNIQUE(namespace_id, relative_path)`, FKs, document identity and global unique point-ID index need redesign; candidate inserts would hit canonical evidence triggers unless changed; every reader/cleanup/status query must filter; risks silently mixing old/new data if one query misses the predicate |

**Preferred investigation direction, not accepted architecture:** Option A appears most compatible with bounded resumable backfill and non-destructive old-generation retention, provided canonical source/document identity is separated from derived projections and evidence lifecycle is designed explicitly. Use one global active code-index generation initially (because the current semantic query vector is shared across all visible scopes), and make its pointer identify the PG projection generation, matching Qdrant physical collection, immutable embedding profile and schema contract. Option A is still only a hypothesis: compare its reader migration, evidence materialization, RLS/grants, storage/IO budget, source-change replay and rollback freshness against Option B before acceptance. Do not implement either until all role lenses and mixed-version/failure fixtures are specified.

### 10.10 Canonical registry/fingerprint decomposition to investigate — OPEN

A single flat fingerprint is sufficient to detect mismatch but not to determine the smallest safe invalidation scope. Investigate a canonical manifest with deterministic component sub-fingerprints and one aggregate fingerprint:

- `inventory_policy_fingerprint`: traversal, path normalization, ignore rules, file/language detection, source_kind mapping and AST eligibility/size policy;
- `parser_projection_fingerprint`: Tree-sitter runtime, exact grammar artifacts, AST queries/extraction, structure/import/export/call-reference/diagnostic/symbol projection and analysis-mode semantics;
- `chunking_fingerprint`: AST and fallback chunkers, byte/line/overlap rules, UTF-8 span mapping, token-aware splitting, token budget and special-token accounting;
- `embedding_fingerprint`: immutable model repository commit + per-file digests, tokenizer artifact set, FastEmbed vendor-tree digest, ORT runtime artifact, max length, pooling, normalization, input prefixes and query/document preprocessing;
- `vector_contract_fingerprint`: dimension, distance, unnamed/named vector contract, payload schema, point-ID ownership strategy and collection/index parameters;
- `persistence_read_fingerprint`: PostgreSQL schema/generated FTS/reader contract, evidence-trigger semantics, Qdrant payload/collection compatibility, Edge Cache schema only when its stored semantics change;
- `pipeline_fingerprint`: canonical aggregate of the above, with stable field names, normalized defaults and sorted collections. It is the exact semantic identity stored on the generation/snapshot/cursor/projection and Qdrant payload.
- `generation_id`: separate immutable rollout identity (UUID or equivalent); two generations can share a fingerprint after rebuild/recovery, so do not conflate lifecycle identity with semantic equivalence.
- `execution_profile`: separate CPU/RAM budget, ONNX thread count/provider, batch size, worker pacing and I/O policy. It may be excluded from semantic identity only after output-invariance tests. Record it for diagnosis and replay.
- `build_compatibility_profile`: rustc/LLVM/target, Cargo lock/build features, vendored native libraries and OS/runtime. Record exact values; promote a component into semantic fingerprint only if it changes persisted output or query compatibility beyond the approved numerical tolerance.

The aggregate fingerprint detects any semantic incompatibility; sub-fingerprints drive impact planning (e.g. embedding-only change can preserve source and parser projections while requiring all vectors/query embeddings to move; parser/chunker change also invalidates symbols/chunks and document structures). This decomposition is a design proposal, not yet implemented or accepted. The registry must be the single source of truth; avoid independent literals copied into worker, retrieval, status and dashboard modules.

### 10.11 Focused pre-implementation role-lens disposition

- **Architecture:** retain one semantic pipeline identity separate from source SHA and one generation-selection authority; no subsystem-local version flags.
- **Data/concurrency:** keep source/document/evidence identity stable; generation rows must be additive and candidate-isolated; existing single-generation unique keys and destructive replacement must remain compatible during expansion.
- **Retrieval/ML:** model artifact + tokenizer/pre/postprocessing must be bound to the active generation; dimension-only compatibility is insufficient; every lexical/symbol/chunk/semantic reader must use the same active-generation cut.
- **Security/privacy:** preserve project/namespace/RLS boundaries in candidate tables and role grants; do not leak candidate rows or duplicate evidence facts through normal readers or telemetry.
- **SRE/recovery:** Resource Governor cancellation must preserve a resumable cursor and must not produce a falsely completed degraded document; cross-store cutover still requires replay/catch-up and a proved rollback-freshness path.
- **Performance:** source-content Edge Cache can remain independent; candidate generation temporarily duplicates vector/storage/work and must be budgeted as a single adaptive-indexer workload rather than spawning a second independent governor.
- **Adversarial QA:** require tests for AST cancellation at preflight/parse/projection, retry after pressure clears, no cursor advance/no publication on cancellation, and later AST restoration; also test mixed lexical/symbol/semantic reader cuts, evidence-trigger isolation, candidate discard and rollback after new writes.
- **Maintainability:** keep exact dependency classification and version impacts in one registry; do not copy dependency literals into independent runtime modules without a source-of-truth and canonicalization.

**Pre-implementation conclusion (updated after implementation):** the architecture audit is source-confirmed for snapshot/queue reuse, all major PG read surfaces, evidence-trigger effects, Edge Cache separation and the initial exact dependency-to-contract map. The bounded Resource Governor cancellation correction is now implemented and passed the fixed local unit suite, all-targets check and targeted Clippy. The broader pipeline-fingerprint/generation design remains OPEN and must be completed before semantic dependency upgrades, candidate collection cutover or release claims. No production migration or deployment is authorized by this audit.

## 11. Post-implementation multi-role audit — 2026-11-13 13:45 MSK

### Implemented bounded correction

- `src/syntax.rs`: introduced typed `SyntaxAdmissionCancelled` error preserving cancellation phase for preflight, parser initialization, parsing and AST projection. It remains an error source through `anyhow` and is no longer recognized by matching a display string.
- `src/indexer.rs::analyze_file_from_bytes()`: catches this exact typed condition and returns `ResourceGovernorAdmissionClosed`; it does not call `fallback_analysis()` and does not produce a successful lexical-only downgrade after transient memory denial. Genuine parser errors and unsupported/over-limit lexical fallback policy remain on the existing fallback path.
- Existing `src/maintenance.rs` worker contract was re-read after the change: typed `ResourceGovernorAdmissionClosed` marks admission closed, preserves the uncommitted cursor/file, requeues the root and retries after pressure clears. No new queue, retry loop or controller was added.
- Updated four existing admission regression paths: preflight rejection, in-parse enforcement transition, unprofiled AST shape and AST projection denial now require the typed retryable error. The main file-level regression asserts no lexical fallback is returned. Fixed allowlist names updated without broadening its scope.

### Executed verification

- `./scripts/test_local_indexer_unit.sh` PASS after final formatting: all fixed allowlisted filters, including `syntax::tests`, file-level admission regressions and the preflight/in-parse/unprofiled/projection cancellation paths. Final runner result: `PASS: all allowlisted indexer/Edge Cache/retrieval/maintenance/memory-policy pure unit-test filters`. This is not a full 2,102-test repository suite.
- `/home/art/.cargo/bin/cargo check --offline --locked --all-targets` PASS (38.24 s); existing repository warnings remain (unused imports/variables/dead code). No new warning was attributed to `SyntaxAdmissionCancelled`.
- `/home/art/.cargo/bin/rustfmt --edition 2024 --check src/indexer.rs src/syntax.rs`, `bash -n scripts/test_local_indexer_unit.sh` and `git diff --check` PASS. `cargo fmt --all -- --check` was also attempted but reports formatting drift across numerous already-dirty unrelated files; no repository-wide formatting was applied. The two touched Rust files were corrected and targeted rustfmt check now passes.
- `/home/art/.cargo/bin/cargo clippy --offline --locked --bin amai --tests` PASS (59.60s); it reports numerous pre-existing repository warnings (235 for the test target, many duplicates) across unrelated modules. No new Clippy warning was emitted for the typed cancellation changes.
- Read-only runtime recheck: `amai-maintenance.service` and `amai-observe.service` remain active; maintenance PID 1364769, `NRestarts=0`, active since 2026-11-12 15:24:07 MSK. Release pointer remains `/home/art/.local/share/amai/releases/20261109-022311-03370269eb72`. No service restart, release pointer mutation or deployment.
- No DB/Qdrant/NATS/MinIO proof or production data mutation was performed in this bounded slice.

### Post-change role-lens audit

- **Architecture:** PASS for the bounded fix. Typed syntax cancellation maps to the already-existing Resource Governor admission error; the existing single worker/requeue path remains authoritative. No parallel governor or semantic fallback policy added.
- **Data/correctness:** PASS at unit/source level. Admission cancellation no longer writes a degraded lexical representation as if it were a completed file. Existing canonical document and cursor are left to the worker's pre-publication retry contract. Need broader worker failure-injection proof to elevate beyond source/unit confidence.
- **ML/retrieval:** PASS for preventing a transient resource event from changing AST-derived durable representation while source SHA and semantic configuration remain unchanged. Parser/model fingerprinting and generation-bound readers remain OPEN; this patch does not solve them.
- **SRE/recovery:** PASS at source/unit level: the typed error enters the existing maintenance branch, which leaves cursor advancement exclusively in the successful batch branch, marks admission closed, preserves the leased root through the requeue guard, and schedules a one-second retry; the existing retry-delay and requeue-guard regressions pass. REVIEW remains for a service-backed pressure-clear/restart proof.
- **Adversarial QA:** PASS for preflight, in-parse, unprofiled-shape and AST-projection cancellation plus typed-error propagation; cursor update is only in the successful batch branch. REVIEW remains for an end-to-end worker fault-injection proof with real persisted queue artifacts and pressure reopen.
- **Security/privacy:** PASS — no new endpoints, credentials, privileges, telemetry payloads or data surfaces.
- **Performance/resource:** REVIEW — avoids persisting a semantically degraded document but can defer/retry work while memory pressure remains; no throughput/queue-age impact measurement was run. Retry remains governed by existing maintenance cadence/backoff.
- **Maintainability:** PASS — typed error replaces brittle string matching; no duplicated retry policy; fixed allowlist remains narrow; diff check clean.
- **Independent acceptance:** PARTIAL. The implementation and focused tests pass, but full Stage 2 and broader cross-store/worker acceptance remain open.

### Remaining risks / next steps

1. The complete syntax cancellation callback source sweep is done: all five guard-cancellation creation sites return the typed condition and every AST projection checkpoint routes through the typed helper. The fixed unit allowlist exercises these phases; retain the distinction between admission cancellation and deliberate unsupported/oversize/parser-failure fallback.
2. Source/unit retry proof is done: cursor increment and atomic persistence are only in the successful batch branch; the typed error takes the admission-closed branch, keeps the root pending, and existing retry-delay/requeue-guard tests pass. Still add/reuse isolated worker failure-injection coverage proving persisted cursor/root state across an actual admission close/reopen and process restart.
3. Exact dependency-to-contract crosswalk and initial version-impact matrix are now in §10.7; generation design options and constraints are in §10.9. Complete the compatibility/version-impact matrix for every persisted projection, lexical/symbol/chunk/semantic reader, context consumer, status/count, cleanup and publication boundary. Only then design the single canonical semantic registry/fingerprint/generation contract; no schema change before cross-component review.
4. Keep Stage 2 PARTIAL. No production migration, mutation, service restart, release or deployment.

## 12. Crosswalk regression follow-up — 2026-11-13 14:06 MSK

- Added a pure file-level regression proving that a detected parser label does not imply an active Tree-sitter grammar: Python source is currently marked `language=python`, `ast_eligible=false`, and intentionally uses bounded lexical fallback with chunks retained. This locks the exact-source discrepancy in §10.7 and prevents a future registry from silently conflating language detection with parser availability.
- Re-ran `./scripts/test_local_indexer_unit.sh`: PASS across the fixed allowlist, now including the new Python grammar-dispatch regression. `/home/art/.cargo/bin/cargo check --offline --locked --all-targets` PASS (11.70s). `rustfmt --edition 2024 --check src/indexer.rs src/syntax.rs`, `bash -n scripts/test_local_indexer_unit.sh` and `git diff --check` PASS.
- Re-ran `/home/art/.cargo/bin/cargo clippy --offline --locked --bin amai --tests`: PASS (24.84s), with the same 235 pre-existing test-target warnings (178 duplicates); no warning on the new test or typed cancellation change.
- Post-test role lens: correctness/maintainability PASS for locking current detection-vs-dispatch behavior; architecture/retrieval note confirms a future grammar addition is semantic and must enter fingerprint/impact scope. No runtime behavior changed in this follow-up.
- Worktree remains 169 dirty/untracked entries; no reset/stash/clean/checkout. No service/DB/Qdrant/release changes. Stage 2 remains PARTIAL.

## 13. Multi-thread maintenance integration and stack-safety follow-up — 2026-11-13 14:22 MSK

### Isolated queue-resume integration

- The ignored integration test `maintenance::tests::code_index_queue_resumes_cursor_and_refreshes_after_reconciliation_generation` was run against a disposable PostgreSQL 16.14 container on an internal-only Docker network, exposed only through a temporary loopback proxy on port 55433. No Qdrant, NATS, MinIO or production database was used; embeddings were skipped by the test. The test created a one-file snapshot, indexed one file/one chunk, reloaded queue state, and created the subsequent empty reconciliation snapshot with `reconciliation_base=Some(123456)`. Result: PASS (1 passed).
- The test initially failed before DB work because it set `AMI_INDEXER_POSTGRES_DSN=""` while leaving the companion writer credentials present/absent, which violates the all-or-none credential contract. Fixed the test-only `ScopedMaintenanceEnv` helper with a true `remove()` operation and clear all three optional writer credentials for this disposable admin-role proof.
- The test's `#[tokio::test]` was upgraded to a two-worker multi-thread runtime to better match production's `#[tokio::main]` runtime. With the default thread stack it reproducibly overflowed after snapshot creation; with `RUST_MIN_STACK=16777216` it passed. This is a real runtime-stack risk signal, not just a unit assertion.

### Runtime stack correction

- Read-only service inspection confirmed `amai-maintenance.service` launches through `scripts/run_maintenance_service.sh`, has no explicit `RUST_MIN_STACK`, and the current source main runtime is default multi-thread Tokio. The running service remains on old release `20261109-022311-03370269eb72`.
- Added a fail-fast default to `scripts/run_maintenance_service.sh`: `RUST_MIN_STACK=16777216` unless the operator supplies a larger value; values below 16 MiB or non-integers are rejected. This is applied before exec, so Tokio worker threads in the maintenance process inherit the proven minimum. It affects only the next service start/release; the active service was not restarted.
- Resource lens: 16 MiB is a per-thread stack size reservation; resident pages are committed as used. Monitor maintenance RSS and worker count after the next approved deployment. If the code path can be refactored to reduce stack demand, revisit the floor with multi-thread integration tests rather than lowering it speculatively.

### Verification and post-change audit

- Multi-thread isolated queue-resume integration PASS with 16 MiB stack. The default-stack failure is reproducible; no successful 8 MiB threshold test was run, so 16 MiB is the only proven passing setting.
- After the final test-harness and launcher changes: `./scripts/test_local_indexer_unit.sh` PASS (all fixed allowlisted pure filters); `cargo check --offline --locked --all-targets` PASS (10.35s); `cargo clippy --offline --locked --bin amai --tests` PASS (23.70s; 235 existing warnings, 178 duplicates); targeted rustfmt, shell syntax and `git diff --check` PASS.
- **Architecture/SRE:** PASS at source + isolated integration level for queue cursor resume; launcher now prevents known worker stack overflow on next start. REVIEW remains for service-backed restart under real Resource Governor pressure.
- **Data/correctness:** PASS for disposable PG manifest/cursor resume and reconciliation-generation refresh; not a proof of resource-denial cursor behavior.
- **Adversarial QA:** PASS for typed AST cancellation unit paths and queue-resume integration; default-stack overflow found and guarded. REVIEW for a real admission-close → root requeue → admission-reopen → same-file retry across service restart.
- **Security:** PASS; the isolated database was destroyed, its internal network removed, loopback proxy killed, and temporary Edge Cache removed. No credentials or production data were used.
- **Performance:** REVIEW; 16 MiB stack floor adds per-worker virtual stack reservation. No throughput or RSS benchmark yet.
- **Maintainability:** PASS for explicit test env removal and fail-fast launcher validation. No release, deployment, service restart, production DB/Qdrant mutation or schema change.

## 14. Full Amai infrastructure-node audit — 2026-11-13 15:42 MSK

### 14.1 Live inventory and scope

This is a read-only audit of active host services, source call sites, application configuration and local persistent state. No production container, database, collection, bucket, stream, release or service was changed.

| Node | Live version/state | Measured footprint and layout |
|---|---|---|
| PostgreSQL | 16.14, one container | ~6.8 GiB database; checksums OFF; WAL level replica; no logical replication slots or active standby found |
| Qdrant | 1.17.0, green, optimizer ok | code collection 952,331 exact points; memory collection 83; vectors 768/384, Cosine; one shard, RF1/WCF1 |
| NATS / JetStream | 2.11.4, one server | AMI_EVENTS 15,767,327 messages / 980,316,916 bytes; AMI_INDEX 105,974 / 57,536,672 bytes; AMI_RUNS empty; no active consumers |
| MinIO | RELEASE.2025-02-18T16-25-55Z, one server | artifacts 3,382 / 6.4 MiB; transcripts 20 / 762 MiB; context packs 2,767 / 31 MiB; no bucket versioning/lifecycle |
| SQLite Edge Cache | rusqlite 0.33.0 + bundled SQLite 3.48.0 | DB 4,195,729,408 bytes; cached_documents 148,144 rows; document snippet sidecars 594 MiB / 148,146 files |
| Prometheus / Grafana | optional Compose profile not running | actual .env uses floating latest tags; .env.example has old pinned tags |

All four active containers use local bind-mounted state under this repository on the same host filesystem. PostgreSQL, Qdrant, NATS and MinIO ports are host-loopback-only. Current filesystem has ~1.1 TiB free: no immediate disk-capacity emergency. The common host/disk remains a single failure domain.

### 14.2 Recovery and backup is the first blocker before upgrades

- User crontab is empty. Inspected user/system timers and cron paths contain no Amai/PostgreSQL/Qdrant/NATS/MinIO backup schedule.
- Most recent PostgreSQL dumps found under /home/art/sysadmin-backup are dated 2026-10-24 (about 20 days old at this audit). Dumps from Oct 21 and 23 also exist. These are historical one-off dumps, not evidence of recurring backups or a current recovery point.
- Qdrant snapshot-list API returned an empty list for both code_chunks_v1 and memory_cards_v1.
- MinIO buckets are unversioned; no lifecycle rules; only observed persistent copy is state/minio on this host.
- NATS streams are file-backed but RF1; only observed copy is state/nats on this host.
- PostgreSQL WAL level replica is not itself a standby or backup. No logical slots or active replica were found.

**Disposition:** no major database/vector/object-store upgrade should be scheduled until an off-host coordinated backup and restore rehearsal exists for PostgreSQL, Qdrant, MinIO/S3 and NATS/JetStream. A PostgreSQL dump alone is not a complete Amai memory backup: it cannot recreate Qdrant vectors, S3 objects or stream state. Tie each node snapshot to one documented recovery point; verify S3 object SHA/metadata, PG↔Qdrant ownership parity and stream sequence/state after isolated restore. Edge Cache is derived and can be rebuilt, but it still needs a tested rebuild procedure.

### 14.3 Qdrant versus Milvus and other vector engines

**Current decision: keep Qdrant; do not migrate to Milvus now.**

Live Qdrant:
- code_chunks_v1 exact count 952,331; memory_cards_v1 83; both green, optimizer ok.
- code vector size 768 and memory 384, both Cosine; payload indexes exist for project_id, project_code, namespace_id, namespace_code and document_id.
- PostgreSQL ownership for code_chunks_active is 952,311 distinct non-null point IDs, with zero duplicate IDs. The 20 Qdrant-only points are the previously classified legacy residuals; no deletion was performed.
- Qdrant reports indexed_vectors_count 1,016,113, greater than points_count. This is not evidence of corruption: Qdrant documents these internal counters as approximate and subject to segment optimization/temporary duplicate or retained points. Exact Count API and PG ownership are the reconciliation authorities.
- Qdrant RSS about 835 MiB; state/qdrant about 4.3 GiB. RF1/WCF1 means no node-level redundancy; no local snapshots currently exist.

Milvus is a credible choice when Amai needs horizontally distributed vector search or its lake-native/large-scale capabilities justify extra infrastructure. The official Milvus release-notes page and GitHub release view surfaced in this audit document v3.0.5 (2026-10-30); an earlier v3.0.6 tag claim could not be corroborated by those official release notes and is not used as an adoption basis. Official standalone guidance recommends at least 4 CPU cores, 8 GiB RAM minimum / 16 GiB recommended; clustered deployment starts at 8 cores and 32 GiB minimum / 128 GiB recommended. Its standalone Compose topology adds etcd, MinIO and the Milvus process; distributed topology adds still more components. Amai currently has under one million code vectors, one tiny memory-card collection, and Qdrant uses under 1 GiB RSS. There is no measured workload gap that justifies this extra operational/recovery surface. Official standalone guidance recommends at least 4 CPU cores, 8 GiB RAM minimum / 16 GiB recommended; clustered deployment starts at 8 cores and 32 GiB minimum / 128 GiB recommended. Its standalone Compose topology adds etcd, MinIO and the Milvus process; distributed topology adds still more components. Amai currently has under one million code vectors, one tiny memory-card collection, and Qdrant uses under 1 GiB RSS. There is no measured workload gap that justifies this extra operational/recovery surface.

Other engines:
- Weaviate: useful built-in hybrid BM25/vector search, but no demonstrated win over current PostgreSQL lexical + Qdrant semantic path at this scale.
- Vespa: strong ranking/tensor/hybrid platform for very large retrieval, but much higher modeling and operations complexity; reserve for a proven ranking bottleneck.
- pgvector: possible consolidation into PostgreSQL, but would put vector indexing/search load on the canonical transactional database and remove Qdrant's dedicated isolation. No current evidence justifies that.
- LanceDB is valuable for embedded/analytical local workflows, not a reason to replace the online canonical vector service.

The better near-term route is Qdrant 1.20.0 and a controlled benchmark of its native improvements before switching engines: 1.20 adds a code tokenizer for full-text payload indexes, BM25 over those indexes and TurboQuant types turbo8/turbo16. Important source constraint: current Amai Qdrant payload contains ownership/path/hash/chunk metadata but not source chunk text. BM25/code-tokenizer cannot simply be enabled on the present code collection; adding chunk content to Qdrant payload is a representation/storage change and must be compared against PostgreSQL FTS and generation fingerprints. Test 1.20 BM25/code tokenization and TurboQuant in a candidate collection with fixed Recall@K/Precision@K, p95/p99, RSS, disk and filter-selectivity workloads. Do not switch live aliases before parity and restore proof.

Follow Qdrant's sequential intermediate-minor upgrade guidance. Rehearse latest patch of each intermediate minor from 1.17 through 1.18, 1.19 and 1.20, with exact pinned images and verified snapshot/restore at every stage. Single-node RF1 implies planned downtime, not a rolling HA upgrade.

### 14.4 NATS / JetStream — EOL branch, unbounded queues and self-generated probe traffic

Current NATS is 2.11.4. Official policy marks 2.11 EOL since 2026-04-27 and 2.12 EOL since 2026-08-12; 2.14.10 is maintained and 2.15.3 (released 2026-11-11) is latest.

Live streams:
- AMI_EVENTS: Limits retention, file, replica 1, max_age=0, max_bytes=-1, max_msgs=-1, 0 consumers; 15.77 million messages / 980 MB.
- AMI_INDEX: WorkQueue, file, replica 1, no consumer; 105,974 messages / 57.5 MB. No max age/size.
- AMI_RUNS: empty.
- NATS reports zero current client connections. Source search found no JetStream subscribe/consumer creation in this repository.
- src/nats.rs creates streams with name, subjects, retention and storage only; other limits are defaults (unbounded). Existing streams use get_or_create; runtime does not reconcile an explicit bounded config.

**Confirmed source of persistent probe load:** config/observability.toml sets nats_publish_probe_iterations=20. src/observe/observe_live_infra.rs sends 20 Core NATS publish+flush probes to ami.event.observe.probe during each live NATS snapshot collection. AMI_EVENTS captures ami.event.>, so those synthetic latency measurements become durable event records. The stream has exactly three subjects; two are the memory outbox event subjects. PostgreSQL has 6,547 published memory_item.created and 6,545 published invalidate_cache rows (13,092 total). The residual AMI_EVENTS population is 15,754,235 messages (~99.917% of the stream). The probe subject is the dominant source indicated by the current source/stream inventory; external publishers outside this repository have not been exhaustively ruled out. This is a self-generated monitoring-to-storage feedback loop.

**Delivery contract risk:** relay_memory_write_outbox uses Core NATS client.publish() then client.flush(), and marks the PostgreSQL outbox row published. It does not use the JetStream publish API or await JetStream PubAck. Core NATS is at-most-once for currently connected subscribers; JetStream provides persistence/replay and at-least-once through stream/consumer acknowledgements. The current Amai repository has no consumer. Do not describe the outbox as fully JetStream-durable until it awaits PubAck and has idempotency/deduplication proof. The claim CTE increments attempt_count but leaves delivery_state='pending'; concurrent relay commands therefore need a lease/claim/idempotency audit—FOR UPDATE SKIP LOCKED in a short autocommit statement does not provide a durable cross-invocation lease.

**Safe upgrade path:** 2.11.x → 2.12.15 (the final bridge patch; 2.12 upgrade guide explicitly covers 2.11) → 2.14.10 (2.13 was skipped; guide covers 2.12) → 2.15.3. NATS 2.12 enables strict JetStream API validation by default, so test Amai get_or_create_stream requests against the upgraded server. 2.15 guide recommends entering from at least 2.14.7 and warns about moving directly from 2.12-or-earlier because js_raft_delete_range changes default. Rehearse every hop against a copy of state/nats and validate sequences, message counts, replay and rollback.

Separate diagnostic traffic from durable events: move probes outside ami.event.>, or use a dedicated bounded probe stream with short retention. If measuring JetStream durability, use JetStream publish + PubAck, not Core publish + flush. Define bounded limits and consumer ack policy for every genuine event/work stream. Do not purge AMI_INDEX or AMI_EVENTS until all possible external consumers and retention obligations are identified.

### 14.5 MinIO / S3 — upstream maintenance risk and migration candidates

Live MinIO is RELEASE.2025-02-18T16-25-55Z. The upstream MinIO community repository was archived read-only on 2026-04-25; the last upstream community release was RELEASE.2025-10-15T17-29-55Z. The active Amai build predates that last release and no longer has the original upstream community maintenance path. Additional read-only inspection of /data/.minio.sys/format.json found format=xl-single, version=1, erasure version=3. This matches Silo's documented modern single-drive takeover format; it is not legacy fs mode.

The inspected application S3 surface is simple: HeadBucket, CreateBucket, ListBuckets and PutObject JSON. No GetObject or multipart-upload call exists in the inspected application source. Inventory is modest but important: 3,382 artifact objects, 20 transcripts totaling 762 MiB and 2,767 context packs totaling 31 MiB. All buckets unversioned, no lifecycle rules; the only observed server data is local state/minio.

Candidate shortlist:
1. **PGSTY Silo** is the lowest-migration-risk candidate to test first. It is an independent community-maintained MinIO fork and documents preservation of S3/admin APIs, MINIO_* configuration and the .minio.sys on-disk format. Current published release at this audit is SILO 20261112 (server RELEASE.2026-11-12T00-00-00Z, Console 2.7.2, mcli 20261112). These are maintainer compatibility statements, not yet Amai acceptance evidence. Test only on a byte-for-byte copy: inventory, per-object SHA-256, metadata/content-type, authentication, TLS, restart, interrupted writes and restore. Silo is not affiliated with MinIO; inspect provenance, maintainers, license and SBOM.
2. **RustFS 1.0.5** (2026-11-10) is a promising Rust-based alternative but is substantially younger. Its published S3 compatibility snapshot is a partial matrix, not proof of complete S3 compatibility. Run Amai's exact API, bucket, metadata, auth/TLS, large-object, disk-full, restart and migration tests on a copy before considering production.
3. **SeaweedFS 4.53** can expose S3 through weed mini and offers broader storage topology, but adds unnecessary service concepts for today's sub-1-GiB object workload.

Recommendation: stop treating upstream MinIO OSS as a maintained long-term server. Test Silo first for closest compatibility; RustFS is an independent second candidate. Keep original state/minio untouched. Add off-host backups and a restore procedure before enabling object versioning/lifecycle expiry; do not expire transcripts or context packs until retention is defined.

### 14.6 SQLite Edge Cache — embedded SQLite is older and the schema has substantial avoidable duplication

Cargo.toml pins rusqlite 0.33.0 with bundled SQLite. Actual vendored libsqlite3-sys 0.31.0 source has SQLITE_VERSION 3.48.0 (2025-01-14). The host sqlite3 CLI reports 3.53.4, but that does not change the statically bundled library inside Amai. Upstream rusqlite 0.42.0 released 2026-11-11 and explicitly bundles SQLite 3.54.1 (2026-10-16). Plan an isolated dependency upgrade and schema/integrity regression; do not swap the live library or DB directly.

Live Edge Cache:
- DB 4,195,729,408 bytes (~3.91 GiB), WAL mode.
- cached_documents: 148,144 rows; source content 1,353,867,949 bytes; snippet_preview 261,424,106 bytes; zero current rows have NULL snippet_preview.
- cached_documents_fts: 148,146 rows; dbstat shows ~1.41 GiB FTS content storage plus ~0.55 GiB FTS index.
- document_snippets sidecar: 148,146 files, 594 MiB; fast_context_pack_entries sidecar: 1,781 files / 19 MiB.
- Repository-wide runtime source has no FTS MATCH/search query. cached_documents_fts is created and written/deleted in upsert/delete, but references outside those maintenance statements are unit tests only.
- Full cached_documents.content is written into SQLite and copied into FTS, but normal runtime reads use snippet_preview; all live rows have a non-null preview. No production code path selects full cached content as a result (the only direct full-content select is a unit test; snippet queries retain a COALESCE legacy fallback).
- Snippet reads already query the canonical SQLite preview and then read a sidecar to compare against the same preview. The sidecar is therefore a redundant mirror and another filesystem operation, not a separate source of truth.
- Fast context TTL is enforced on reads, but expired SQLite fast-context rows/sidecars are not deleted by that path. context_packs/context_pack_cache_entries also lack a general bounded retention sweep.

**High-value optimization candidate, not implemented:** rebuild Edge Cache without unused cached_documents_fts and full source content, keeping scope/path/hash/snippet_preview. Consider removing document_snippets sidecars because their contents duplicate the preview already read from SQLite. Estimated reclaim: ~1.26 GiB full source content + ~1.96 GiB FTS tables + ~594 MiB snippet sidecars, roughly 3.8 GiB before schema/fragmentation overhead. This is a source-derived estimate, not a guaranteed exact saving. Use a copy-on-write versioned migration with the old DB retained; verify SQLite quick_check/integrity_check, row/hash/snippet parity and restart/rebuild before replacing. Add bounded GC for expired fast-context rows/sidecars. PostgreSQL/source files remain canonical; do not treat Edge Cache as archival memory.

### 14.7 Monitoring image pinning

Prometheus/Grafana are not running; Compose profile monitoring is optional. Actual .env uses floating prom/prometheus:latest and grafana/grafana:latest; .env.example pins older 3.4.1/11.6.1. Floating latest is non-reproducible, while those sample pins are stale. If monitoring is enabled, pin explicit tested versions and immutable digests (current at this audit: Prometheus 3.16.0 and Grafana 13.3.1), retain their data volumes and validate scrape/alert coverage. No need to start additional containers just to add decoration; monitoring should measure indexer SLOs, PG↔Qdrant parity, queue age, JetStream retention/consumer lag, MinIO object health and backup freshness.

### 14.8 Integrated disposition

| Priority | Action | Safe boundary |
|---|---|---|
| P0 | Establish off-host coordinated backups and restore rehearsals for PG/Qdrant/NATS/S3 | Prerequisite to all major upgrades; current Qdrant snapshot inventory empty, latest found PG dump Oct 24 |
| P1 | Correct NATS probe subject/retention; define real consumers and outbox PubAck/idempotency | 15.7M AMI_EVENTS, likely dominated by retained self-generated probes; unbounded streams, no consumer |
| P1 | Test MinIO replacement on copy (Silo first, RustFS second) | Archived upstream; no versioning/off-host copy |
| P1 | Upgrade bundled rusqlite/SQLite to current release in isolated build | Current app uses SQLite 3.48.0, not host CLI 3.53.4 |
| P1 | Design compact Edge Cache migration and bounded TTL cleanup | ~3.8 GiB estimated avoidable content/FTS/sidecar storage |
| P1 | PostgreSQL 16.16 patch, then rehearsed PostgreSQL 18.7 major upgrade | User-directed DB migration; must be behind P0 backup/restore proof |
| P2 | Upgrade Qdrant sequentially to 1.20.0; benchmark BM25/code tokenizer/TurboQuant in candidate collection | Qdrant is healthy; no evidence supports Milvus replacement |
| P2 | NATS staged upgrade 2.11 → 2.12.15 → 2.14.10 → 2.15.3 | 2.11 EOL; test strict JetStream API and restore state at each stage |
| P2 | Pin monitoring tags/digests if profile is enabled | Monitoring currently off |
| Later | Milvus/Weaviate/Vespa proof only if Qdrant benchmarks reveal a concrete gap | Avoid duplicate vector infrastructure by default |

### 14.9 Multi-role audit

- **Architecture:** PASS for retaining PostgreSQL canonical, Qdrant dedicated vectors, NATS event transport and S3 object lane; OPEN for restore/generation/event consumer contracts. No candidate store currently demonstrates end-to-end superiority.
- **Data integrity:** REVIEW / HIGH PRIORITY: one local copy for active services, empty Qdrant snapshot inventory, unversioned MinIO and stale PostgreSQL dump history. No production records were changed.
- **SRE/recovery:** REVIEW / HIGH PRIORITY: no automated Amai backup timer found. NATS streams have no consumers and unlimited retention.
- **Security/supply chain:** REVIEW: MinIO community upstream archived; active server build predates its last OSS release. Floating monitoring tags are non-reproducible; require pinned digests/SBOM/provenance.
- **Performance/resource:** PASS for current Qdrant footprint relative to workload; REVIEW for Edge Cache 4 GiB footprint/duplication and NATS probe write amplification. Milvus adds components without proven current benefit.
- **Retrieval/ML:** PASS for current Qdrant base search. Qdrant BM25 requires payload text that Amai does not currently store in Qdrant; compare with PostgreSQL FTS before duplicating chunk content.
- **Adversarial QA:** require copied-data service upgrade tests, crash during migrations, outbox duplicate/retry proof, S3 restore, Qdrant snapshot restore, PG↔Qdrant exact parity, and Edge Cache migration/integrity.
- **Maintainability:** PASS for one integrated infrastructure inventory; no second vector engine or independent resource controller is recommended by default. All findings are research dispositions only; no live node, data, image or service was changed.

### 14.10 External primary references

- PostgreSQL 16.16: https://www.postgresql.org/docs/16/release-16-16.html
- PostgreSQL 18 release/upgrade notes: https://www.postgresql.org/docs/18/release-18.html
- Qdrant 1.20 release: https://github.com/qdrant/qdrant/releases/tag/v1.20.0
- Qdrant sequential upgrade and v1.20 internal gRPC auth note: https://qdrant.tech/documentation/upgrades/
- Qdrant approximate counts and exact Count API: https://qdrant.tech/documentation/manage-data/collections/
- Qdrant upgrade guide: https://qdrant.tech/documentation/guides/upgrade/
- Milvus releases and standalone hardware guidance: https://github.com/milvus-io/milvus/releases ; https://milvus.io/docs/prerequisite-docker.md
- NATS support policy: https://docs.nats.io/release-notes/
- NATS upgrade guides: https://docs.nats.io/release-notes/upgrade-to-2.12 ; https://docs.nats.io/release-notes/upgrade-to-2.14 ; https://docs.nats.io/release-notes/upgrade-to-2.15
- NATS Core vs JetStream persistence/consumer acknowledgement: https://docs.nats.io/concepts/jetstream
- MinIO archived upstream: https://github.com/minio/minio
- PGSTY Silo and official MinIO data-volume migration guide: https://github.com/pgsty/silo ; https://silo.pgsty.com/compatibility/migration/ ; https://silo.pigsty.io/compatibility/behavior-changes/
- RustFS releases/compatibility: https://github.com/rustfs/rustfs/releases ; https://github.com/rustfs/rustfs
- SeaweedFS releases: https://github.com/seaweedfs/seaweedfs/releases
- SQLite 3.54.1: https://www.sqlite.org/releaselog/3_54_1.html
- rusqlite 0.42 (bundles SQLite 3.54.1): https://github.com/rusqlite/rusqlite/releases/tag/0.42.0
- Prometheus releases: https://github.com/prometheus/prometheus/releases
- Grafana releases: https://github.com/grafana/grafana/releases

**No production migration or cleanup was performed.** This audit records evidence and safe work order; it is not an implementation acceptance or deployment approval.
## 15. ML runtime, parser and client-library upgrade audit — 2026-11-13 16:16 MSK

### 15.1 Actual host GPU and current execution path

Read-only host evidence on 2026-11-13 16:12–16:16 MSK:
- NVIDIA GeForce RTX 4070 Ti SUPER, 16,376 MiB VRAM; driver 615.71.09; NVIDIA UMD/CUDA version 13.4. At the sampled moment 2,218 MiB was in use (desktop/GUI processes), GPU utilization 0%; no Amai/ONNX compute process appeared in nvidia-smi.
- CUDA Toolkit nvcc is 12.4.131; installed runtime libraries include libcudart 12.4.127, cuBLAS 12.4.5.8 and cuBLASLt 12.4.5.8. The read-only filesystem/package scan found no cuDNN shared library and no libonnxruntime_providers_cuda.so.
- Cargo.toml enables the ort CUDA feature, but .cargo/config.toml links a repository-local static libonnxruntime.a (93,035,232 bytes, SHA-256 eb838a36d8415e86f36d1868328e785fb46a38548935c41a3ae4185d7331440d) whose actual upstream ONNX Runtime build version is not independently recorded beside the artifact.
- src/indexer.rs::build_code_embedder and both src/embed.rs session constructors create FastEmbed InitOptions without with_execution_providers. FastEmbed defaults the provider list to empty. src/resource_governor_policy.rs explicitly sets gpu_runtime_configured=false. Its CUDA availability check reports that the linked runtime has no available CUDA EP. The current embedding path is CPU-only.
- NVML provider and per-device VRAM policy exist in the source, but the 1-second sampler is not adopted by the active immutable release; policy enforcement is disabled. The Resource Governor correctly keeps GPU inference admission closed. This source is not permission to switch the live runtime.

**GPU recommendation:** use the GPU, but only through a qualified separate candidate runtime first. A new CUDA execution provider needs an ONNX Runtime binary built for a matching CUDA/cuDNN matrix and explicit session registration. Current ORT GPU package guidance says ONNX Runtime 1.27–1.30 CUDA 12 packages use CUDA 12.8+ and cuDNN 9.x; CUDA 13 packages use CUDA 13.0+ and cuDNN 9.x. Host Toolkit 12.4 and no cuDNN do not satisfy the current CUDA 12.8 / cuDNN 9 combination. Do not assume driver-reported UMD 13.4 makes Toolkit 12.4 equivalent to CUDA 13. A packaged/build-pinned CUDA 13 + cuDNN 9 route is a candidate; so is a clean isolated CUDA 12.8 + cuDNN 9 toolchain. The runtime must be tested in the same process that creates the session, not only with nvidia-smi or a capability probe.

FastEmbed 7.7 has a second, separate GPU route: Qwen3 and Nomic v2 MoE backends use Candle rather than ONNX Runtime. Candle 0.11 exposes an explicit CUDA feature through cudarc, but Amai does not currently use Candle or this code path. This route can avoid the current ONNX CUDA EP limitation, but it still requires a clean native CUDA build, runtime dependency qualification, actual Device::new_cuda session placement and GPU inference benchmarks. Do not conflate CUDA enabled at Cargo build time with a model executing on the GPU.

### 15.2 Embedding model candidates — keep the current model until corpus evidence says otherwise

Current Amai configuration has a calibrated FastEmbed 5.13.0 Jina v2 code model (Jina 137M-class, 768 dimensions, 8K context) and E5 small/base models for memory. ResourceGovernor qualification currently covers the Jina code model only, at 1–8 intra-op threads. Replacing a model changes every vector and semantic retrieval behavior; it is not an in-place library refresh.

Current FastEmbed upstream is 7.7.0 (2026-11-09), a substantial API/dependency jump from our path-patched 5.13.0 tree. It supports ONNX-backed Jina v2 code and BGE-M3, BGE-M3 dense+sparse+ColBERT, cross-encoder TextRerank, and optional Candle-backed Qwen3-Embedding 0.6B/4B/8B and Nomic v2 MoE. Its dependency versions include ort 2.0.0-rc.15 and tokenizers 0.23.2. Upstream FastEmbed's current feature flags provide a direct CUDA path for Candle-backed models; the existing local 5.13.0 patch tree and ResourceGovernor calibration cannot simply be carried forward without re-audit.

Candidate roles:
- **Jina v2 Base Code (current baseline):** retain as control group. It is a compact code-specific 768-dim model; don't remove it until new candidates beat it on Amai's code set and multilingual/documentation queries.
- **BGE-M3 (569M, 1024 dims, up to 8,192 tokens):** strongest immediate hybrid retrieval experiment. It produces dense, sparse and ColBERT late-interaction representations in one model and is trained for multilingual use. Start with dense + sparse; treat ColBERT as a separate storage/latency experiment because token-level vectors can increase per-chunk storage dramatically. The model is not a drop-in replacement for existing 768-dim Jina points.
- **Qwen3-Embedding-0.6B / 4B / 8B:** promising multilingual general-retrieval candidates. Official model benchmark tables show 0.6B ahead of BGE-M3 on that published MTEB multilingual aggregate; 4B and 8B score higher still. Those are model-author benchmark results, not Amai code-search evidence. Start with 0.6B on the RTX 4070 Ti SUPER as a capacity/performance candidate; 4B only after measured latency and VRAM admission. An 8B model is not a sensible initial target on a 16 GiB workstation GPU with desktop VRAM already occupied.
- **Cross-encoder reranking:** add a small reranker after first-stage candidate retrieval, initially over top 50–100 candidates. Test FastEmbed's Jina reranker v2 multilingual, BGE rerankers and Qwen3-Reranker-0.6B (Apache-2.0 model card; published Qwen3 ranking tasks include code retrieval). Reranking increases query-time compute and tail latency; it should be admitted as a separate resource class and must never block lexical/dense fallback.
- **Newer Jina code models:** Jina lists jina-code-embeddings-0.5b and 1.5b as newer code-focused models with 32K context, but their published license is CC-BY-NC-4.0. Do not adopt for a distributable/commercial Amai without an explicit legal/license decision; current Jina v2 code is Apache-2.0.

**Recommended model architecture:** keep a versioned dense code embedding lane, add lexical/symbol retrieval and a sparse lane, fuse candidates (e.g. reciprocal-rank fusion or calibrated learning-to-rank), then optionally cross-encoder rerank. BGE-M3 is a candidate for joint dense+sparse/ColBERT experiments; Qwen3-0.6B is a candidate for multilingual memory/document retrieval. For reranking compare FastEmbed 7.7's Jina multilingual reranker, BGE rerankers and Qwen3-Reranker-0.6B (Hugging Face model card reports Apache-2.0; Qwen3 family supports code retrieval/ranking). Do not assume one single embedding model should serve code, memory, symbols and conversations equally. Keep PostgreSQL FTS, Tree-sitter symbols and exact filters as independent evidence lanes. Benchmark all lanes on the same frozen Amai corpus and judged query set.

### 15.3 ONNX Runtime and FastEmbed dependency risk

- Cargo.lock currently pins ort 2.0.0-rc.11 / ort-sys rc.11 (docs identify the binding baseline as ONNX Runtime 1.23, released 2026-01-07). Upstream ort 2.0.0-rc.15 (2026-10-19) binds ONNX Runtime 1.31 and its maintainer recommends upgrading: rc.15 fixes over 30 undefined-behavior cases plus multiple memory leaks and memory-safety issues. It is still a release-candidate wrapper, not a stable 2.0 GA; test carefully and retain explicit pinned runtime artifact provenance.
- The repository-local static ONNX archive is identified only by a local SHA-addressed path and hash, not an auditable ONNX Runtime version/build manifest. Its filename/hash does not prove provider set, CUDA linkage, cuDNN ABI or upstream tag. Before enabling any provider, rebuild or obtain a verifiable binary with source release, build flags, dependencies, hashes, license/SBOM and provider list recorded.
- FastEmbed 7.7.0 (Nov 9) bundles the current ort rc.15 and tokenizers 0.23.2 dependencies and exposes materially more model APIs. Upgrading from our modified vendor/fastembed-5.13.0 requires diffing and reapplying the local patch set, preserving our exact tokenizer/truncation/token accounting, inference permits, async spawn_blocking façade, session cache identity, memory reservation and output cardinality checks. Do not replace the vendored directory wholesale.
- For CUDA EP, the official ONNX Runtime requirement is exact: 1.27–1.30 CUDA 12 builds require CUDA 12.8+ plus cuDNN 9; CUDA 13 builds require CUDA 13.0+ plus cuDNN 9. cuDNN 8 and cuDNN 9 are not ABI-compatible. The present host only has CUDA 12.4 and no cuDNN package/library. A clean, isolated CUDA toolkit+cuDNN installation and matching ORT archive are prerequisites, not a request to alter the host now.

### 15.4 Parser runtime and language coverage

- Current Cargo.toml uses Tree-sitter runtime 0.25.10 and only six active grammar crates: Rust, TOML, JavaScript, TypeScript/TSX and JSON. Python is detected as Python but has no loaded grammar and therefore falls back to bounded lexical chunks. This was confirmed by the new regression added earlier in the worktree.
- Upstream Tree-sitter Rust runtime 0.27.2 is current (2026-11-07); `tree-sitter-python` 0.25.0 is available (2025-09-11). Tree-sitter's ABI compatibility table says runtime >=0.25 supports parser ABI 13–15, while generated grammars are not forward-compatible with a runtime that does not support their ABI. Each grammar must be checked via language ABI and parsed with corpus fixtures before registering it.
- Python is the most obvious first grammar addition; then choose Go, Java, C/C++, C#, Bash, SQL, YAML and Markdown from actual registered-repository demand. Parsing a language is not compiler-grade type resolution. Keep Tree-sitter as fast syntax/structure extraction, and later attach compiler-aware semantic sidecars (Clang, rust-analyzer, SCIP indexers) as separate normalized evidence.
- Updating the Tree-sitter runtime can alter parser behavior, AST node sets, byte ranges and symbol extraction. Treat runtime and grammar changes as semantic pipeline changes: they must enter the canonical fingerprint, trigger candidate generations/backfill and pass parser coverage, byte-range, source-map, symbol Precision/Recall and unchanged-file reindex tests.

### 15.5 Remaining Rust client/library versions

| Rust dependency | Current locked | Current upstream candidate at audit | Recommended handling |
|---|---:|---:|---|
| async-nats | 0.46.0 | 0.52.0 (Nov 6) | update with NATS server; includes security-relevant CR/LF header panic fix and HeaderValue API break; full stream/outbox compatibility tests |
| qdrant-client | 1.17.0 | 1.20.0 | server first, then SDK; keep within one minor; use 1.20 TextQuery only after server upgrade |
| rusqlite | 0.33.0 / bundled SQLite 3.48.0 | 0.42.0 / SQLite 3.54.1 (Nov 11) | isolated dependency upgrade + Edge Cache integrity/backup/rebuild tests |
| fastembed | 5.13.0, local dirty patch tree | 7.7.0 (Nov 9) | preserve and revalidate local patches, model artifacts, inference and memory contract |
| ort / ort-sys | 2.0.0-rc.11 | 2.0.0-rc.15 / ONNX Runtime 1.31 | high-priority security/memory-safety candidate; release-candidate status and native binary provenance must be controlled |
| tokenizers | 0.22.2 lock (Cargo.toml requests 0.22.0) | 0.23.2 via FastEmbed 7.7 | update together with FastEmbed only after truncation, special-token counts and exact byte-offset regressions |
| tree-sitter | 0.25.10 | 0.27.2 (Nov 7) | runtime+grammar compatibility and semantic fingerprint tests |
| aws-sdk-s3 / aws-config | 1.127.0 / 1.8.10 | 1.159.0 / 1.13.2 (Nov 11) | low-hot-path priority; current app S3 call surface is small, but test SILO SigV4/PutObject and retry behavior |

AWS-specific caution: src/s3.rs uses `BehaviorVersion::latest()`. With aws-config 1.13.2 the latest behavior is `v2026_11_10`, which changes retry behavior: non-throttling base backoff becomes 50 ms (from 1 s), retry token costs change, HTTP 5xx no longer poison the connection, and `x-amz-retry-after` is bounded. It is not merely a type-compatible update. Qualify retries, timeouts, endpoint/path-style addressing, checksum behavior and PutObject against SILO; consider pinning an explicit BehaviorVersion rather than silently inheriting future changes. AWS's release notes recommend non-production testing and allow pinning the old behavior version if required.

### 15.6 Exact next steps for the ML/parser track

1. Preserve current Jina-v2/E5 model outputs as the immutable control generation; capture exact model repository revision, weights/tokenizer/config SHA-256, ONNX Runtime binary SHA/build flags and all pipeline settings. The existing project documentation identifies this provenance as an open gap.
2. Create a frozen bilingual/multilingual code+memory corpus with owner-judged queries, relevant document/symbol spans, hard negatives and language-by-language split. Metrics: Recall@10/50, MRR/nDCG@10, symbol Precision/Recall, cross-language retrieval, exact identifier/lexical retrieval, p50/p95/p99, QPS, CPU/RSS/VRAM, bytes per million chunks, incremental catch-up and recovery.
3. Run FastEmbed 7.7 on CPU first with BGE-M3 dense+sparse and Qwen3-0.6B; compare against Jina-v2 and E5. Then run the best candidate on GPU via a separate candidate binary/runtime. Add a reranker only if Recall@K gains justify p95/p99 and resource cost.
4. Build a pinned ONNX Runtime CUDA candidate or Candle CUDA candidate in isolation. Prove provider/session placement from the running process, actual GPU memory/utilization change, output parity vs CPU, CUDA OOM fallback, repeated create/destroy, cancellation and GPU contention. Only after proof may the Resource Governor permit GPU inference; reserve desktop headroom and keep CPU fallback.
5. Upgrade Tree-sitter runtime and add Python grammar in a test worktree after capturing current parser goldens; then expand grammars by repository language share. Keep compiler sidecars as a later stage.
6. Bind every candidate model/parser/tokenizer/ORT/native provider combination to a deterministic semantic fingerprint and fresh Qdrant generation. Never write a new embedding into the existing active collection with the old point ownership/fingerprint; use candidate collection, complete backfill, PG/Qdrant parity, reader cutover and rollback.

### 15.7 Revised role audit

- **ML/retrieval:** REVIEW. Current Jina-v2 is a valid compact baseline, not proof of top-1. BGE-M3 and Qwen3 are evidence-backed candidates; only frozen-corpus benchmark decides. Add sparse+dense fusion and cross-encoder ranking only when measured.
- **GPU/runtime/SRE:** HIGH PRIORITY REVIEW. Hardware exists but the active Amai path is CPU-only; ONNX runtime/provider and FastEmbed registration are not qualified. Candle CUDA is another candidate, not an implemented path. Keep GPU admission closed until proven.
- **Architecture/data:** PASS for preserving canonical PG identity, generation-safe Qdrant and lexical/symbol lanes. New embedding/parser artifacts require one generation/fingerprint across every persisted projection and reader.
- **Security/supply chain:** REVIEW. ORT rc.15 fixes >30 UB cases and memory leaks; local static ORT archive lacks version/build provenance. FastEmbed vendor tree is locally modified. Require source digest, binary digest, SBOM and license checks.
- **Adversarial QA:** required: CUDA provider unavailable/partial registration, VRAM pressure, driver mismatch, CPU fallback, OOM/cancel, model artifact hash mismatch, parser ABI mismatch, output cardinality, old/new model reader mismatch, interrupted candidate backfill and rollback.
- **Performance:** REVIEW. 16 GiB VRAM is adequate to explore 0.6B and maybe some 4B configurations, not a reason to push 8B; actual free VRAM fluctuates with desktop usage. Measure throughput and quality, not vendor benchmark claims.
- **Maintainability:** PASS for keeping Rust as orchestrator and consuming mature native components. No rewrite in C/C++ is justified; use Candle/ONNX/Tree-sitter/Clang as specialized engines behind explicit, versioned interfaces.

External sources: FastEmbed 7.7.0 and model/features https://docs.rs/fastembed/latest/fastembed/ ; https://docs.rs/crate/fastembed/latest ; ONNX Runtime CUDA compatibility https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html ; ort rc.15 safety release https://github.com/pykeio/ort/releases/tag/v2.0.0-rc.15 ; Tree-sitter 0.27.2 https://docs.rs/tree-sitter/0.27.2/tree_sitter/ ; Python grammar https://github.com/tree-sitter/tree-sitter-python/releases ; parser ABI compatibility https://tree-sitter.github.io/tree-sitter/using-parsers/7-abi-versions.html ; BGE-M3 model card https://huggingface.co/BAAI/bge-m3 ; Qwen3 embedding benchmark/model https://github.com/QwenLM/Qwen3-Embedding ; Candle CUDA features https://docs.rs/crate/candle-core/latest/features ; Jina code-model licensing https://jina.ai/models/jina-embeddings-v2-base-code/ ; AWS SDK release https://github.com/awslabs/aws-sdk-rust/releases . Qwen3-Reranker-0.6B model card/license https://huggingface.co/Qwen/Qwen3-Reranker-0.6B ; AWS retry behavior 2.1 rollout https://aws.amazon.com/blogs/developer/updated-default-retry-behavior-for-aws-sdks-and-tools/ ; exact BehaviorVersion defaults https://docs.rs/aws-sdk-config/latest/aws_sdk_config/config/struct.BehaviorVersion.html ; SCIP indexer ecosystem https://sourcegraph.com/docs/code-navigation/precise-code-navigation .

**No production GPU provider, ONNX runtime, model, tokenizer, grammar, Qdrant collection or active alias was changed. No service restart or deployment occurred.**
## 16. PostgreSQL lexical ranking, BM25 candidates and current hybrid-retrieval shape — 2026-11-13 16:28 MSK

### 16.1 Exact live/source facts

Read-only PostgreSQL query and source inspection after §14–15:
- Live schema: 11 projects, 569 namespaces, 23,582 code_documents, 146,154 code_symbols and 997,223 code_chunks. `ami.code_chunks` total relation footprint ~2,407 MiB; `ami.code_documents` ~627 MiB; `ami.code_symbols` ~138 MiB. The current GIN indexes `idx_ami_chunks_search` and `idx_ami_documents_search` are ~227 MiB and ~75 MiB, respectively.
- `sql/000_bootstrap.sql` defines stored generated `search_vector` columns with PostgreSQL `to_tsvector('simple', ...)`: documents include relative path/language/source kind/content; symbols include name/kind/metadata; chunks include content/metadata. Each of the three fields has a GIN search index in the schema. Live `code_chunks` rows store the full chunk text in `content`; no need to copy source text to another store just to provide a lexical candidate.
- `src/postgres/postgres_search_runtime.rs` searches documents, symbols and chunks by project_id + namespace_id and calls `ts_rank_cd(search_vector, websearch_to_tsquery('simple', ...))`. `ts_rank_cd` is PostgreSQL's frequency/proximity/structural rank, **not BM25**. PostgreSQL's official docs explicitly say its built-in ranking does not use global corpus information and therefore cannot produce a corpus-normalized relevance score; this is an advantage for score isolation, but it is not BM25's IDF behavior.
- `src/retrieval/retrieval_context_pack_prepare_scope.inc` runs lexical document/symbol/chunk searches separately for each visible project/namespace. It then runs a separate Qdrant dense semantic path. `src/retrieval/retrieval_router_semantic.inc` queries Qdrant per visible scope, validates payload scope, hydrates candidates against PostgreSQL point ownership, keeps Qdrant scores and applies a semantic relevance guard using the lexical signal count. The output retains distinct `lexical_chunks` and `semantic_chunks` arrays. A repository search found no reciprocal-rank fusion implementation; this is complementary evidence lanes with guard/fallback, not a single calibrated BM25+dense+symbol fused ranker.
- Current Qdrant point payload omits source chunk text; the 997,223 PostgreSQL chunk texts remain canonical. Qdrant's new BM25/code tokenizer needs stored payload text. Therefore adding Qdrant BM25 would duplicate a substantial text field into the vector store and add new payload-write/read/index-generation requirements. It could still be worthwhile for faster colocated hybrid search, but compare against native PostgreSQL candidates first.

### 16.2 BM25 engines worth a controlled PostgreSQL 18 proof

**A. pg_fts 1.17.0 — first candidate to benchmark (not approved for production).**
- PGXN calls release 1.17.0 (2026-11-09) Stable, under the PostgreSQL License, and states CI support for PostgreSQL 17/18/19 (19 is best-effort beta in this release). It is a C PostgreSQL access-method extension with a dedicated `fts` inverted index; `to_ftsdoc(config, text)` builds analyzed content, `@@@` filters, `<=>` provides BM25 top-K ordered scans with block-max WAND/MaxScore, and BM25F can weight multiple fields. It supports Boolean, phrase/NEAR, prefix, fuzzy and regex queries; phrase positions are optional and increase index size. Its basic documentation uses `CREATE EXTENSION pg_fts` and does not show `shared_preload_libraries`; verify actual load/restart behavior in the isolated PG18 image before assuming this operational advantage.
- The project's own capability matrix claims full GenericXLog WAL logging, crash/physical-standby safety, MVCC-correct tombstones, concurrent builds, but also identifies real limits: no parallel query scan (one query backend/thread), no index-only/covering scan, no parallel VACUUM, no AIO read-stream, no multicolumn index access method and no impact-ordered postings. The extension's self-published benchmark (v1.13, not 1.17) on ~2.19M Wikipedia documents showed strong single-client rare/common top-K versus pg_textsearch 1.5.1, but that is vendor-maintainer evidence on English prose and must not be treated as Amai performance. Measure the current release on Amai's multilingual code corpus and actual concurrency.
- Proven source candidate: create an expression `fts` index over `to_ftsdoc('simple', content)` for chunks (and separately documents/symbols or a carefully weighted BM25F expression). `ftsdoc` is an external-content expression index; canonical content stays in PostgreSQL heap and no Qdrant payload duplication is required. Verify exact extension release, build/PG ABI, SQL migration, WAL/recovery, concurrent insert/update, VACUUM, failover, rollback and index rebuild before any source changes.

**B. pg_textsearch 1.5.1 — second candidate.**
- Current latest stable release shown by its upstream GitHub release page is v1.5.1 (2026-10-02), PostgreSQL License. It supports PostgreSQL 17 and 18; README says to add `pg_textsearch` to `shared_preload_libraries`, restart PostgreSQL, then `CREATE EXTENSION`. It provides BM25 `USING bm25(content)`, PostgreSQL text search configurations, expression/partial indexes, configurable `k1`/`b`, Block-Max WAND top-K and a WAL-logged memtable.
- Caveats: v1.5.1 specifically fixes concurrent spill/force-merge truncation corruption (important to include the fix in the exact pinned release). Current docs say the default inline compaction executes synchronously at spill/VACUUM opportunities and the invoking writer pays the merge cost; background mode needs pg_durable 0.2.8+ in the same DB, a preloaded worker, an owning login role and explicit grants. It has an approximate default 2-GiB shared-memory cache limit. It states BM25 statistics include hidden RLS rows (term-frequency side channel); corpus score statistics are table/index-wide rather than automatically scoped to each Amai project/namespace. It supports partial indexes, but a partial index per 569 namespaces would create significant schema/maintenance burden.
- It is a good reference and independent implementation to compare against pg_fts; not a free switch from `ts_rank_cd` and not a drop-in GIN replacement.

**C. ParadeDB pg_search 0.26.6 — feature-rich but license and dependency gate.**
- Stable release 0.26.6 (2026-11-08); Rust/pgrx + Tantivy + DataFusion. Supports BM25, filters, highlighting, tokenizers/token filters, vector retrieval and hybrid query. Upstream README supports PostgreSQL 15–18. It must be in `shared_preload_libraries` and `CREATE EXTENSION pg_search CASCADE` requires `pgvector`.
- Community edition is AGPL-3.0; commercial licensing exists. No adoption recommendation until Amai's distribution/deployment and licensing model is reviewed. The richer vector/hybrid functionality is not a reason to move canonical vectors out of Qdrant without a separate architecture and performance proof. The newest v0.27.0-rc.0 is prerelease; use a stable release only for any evaluation.

**D. PGroonga 4.1.0 — multilingual tokenization alternative, not the default BM25 choice.**
- Current 4.1.0 release (2026-10-09) is a PostgreSQL extension over Groonga and is strong for broad-language full text, including languages where word boundaries are not whitespace-based. It offers N-gram/tokenizer customization and supports all-text JSONB search. It does not supply the same BM25-first ranking contract as pg_fts/pg_textsearch, and its primary documented deployment package on Ubuntu 24.04 is PostgreSQL 16, so PG18 packaging/upgrade compatibility requires separate confirmation. Consider only if Amai corpus evaluation shows CJK/non-space-language gaps; not a reason to add a second index engine now.

### 16.3 The central cross-scope BM25 concern

Amai does not have only one isolated corpus: 11 projects and 569 namespaces are visible in the live schema. Current retrieval executes separate SQL/Qdrant queries for each visible project+namespace. A BM25 index whose corpus statistics cover the entire `code_chunks` table will nevertheless derive IDF/document-length statistics from all rows in that index; a project/namespace WHERE filter restricts returned candidates but does not automatically make the term statistics private or namespace-local. pg_textsearch documents this explicitly for RLS-hidden rows. Qdrant BM25 likewise derives collection-level statistics from the indexed payload corpus. This can make scores depend on inaccessible scopes and create a term-frequency side channel, even if payload filters prevent returning their records.

Possible controls, all requiring proof:
- Separate physical corpus/partition per trust boundary (e.g. project partition), so each BM25 index's N/df/avgdl are local. A project partition does not isolate namespaces inside the same project; strict namespace-local ranking could require namespace partitions or separate corpora.
- Partial BM25 indexes per project can reduce cross-project score coupling (pg_textsearch explicitly supports partial indexes; generic PG partial-index planning must be validated for pg_fts). Eleven project-level indexes may be feasible; 569 per-namespace indexes likely impose a high DDL, memory, vacuum and upgrade burden. Prepared-plan parameterization and dynamic scope predicates can prevent the planner from selecting a partial index; query must name/qualify the correct index where the extension requires it.
- Keep current `ts_rank_cd`/GIN for scope-sensitive lexical retrieval if corpus-local BM25 adds unacceptable privacy or operational complexity; add a separate, non-sensitive BM25 experiment only on corpora where sharing statistics is allowed.

Do not treat BM25 as automatically more accurate than `ts_rank_cd`. BM25 introduces term-frequency saturation, inverse-document-frequency and document-length normalization; this can improve relevance for general prose and long code chunks, but identifiers, rare symbols, path tokens, exact literals, acronym splitting and multi-project isolation need bespoke weighting and tests. BM25F can weight path/name/symbol/body fields; a `code` tokenizer like Qdrant 1.20 splits camelCase/snake_case/acronyms, while `pg_textsearch` follows PostgreSQL text-search configuration and pg_fts's documented analyzer is config-driven. Do not imply the PostgreSQL extensions already provide Qdrant's code tokenizer.

### 16.4 Search architecture recommendation

1. Keep PostgreSQL as canonical source and lexical/symbol metadata store; keep Qdrant as dedicated dense vector retrieval for now. Do not migrate to Milvus and do not duplicate all code text into Qdrant solely to unlock BM25 before a benchmark.
2. Establish a frozen query set by task: exact identifiers, camelCase/snake_case/acronyms, function/class names, error messages, natural-language intent, Russian/English/mixed-language docs, cross-file relations, memory recall and adversarial near-matches. Annotate relevance at document, symbol and chunk level with hard negatives and scope identity.
3. On a disposable PostgreSQL 18.7 copy, compare existing `ts_rank_cd`/GIN vs pg_fts 1.17.0 vs pg_textsearch 1.5.1 on identical `ami.code_chunks.content` and exact scope filters. Include a fourth arm with a code-normalized expression and, separately, Qdrant 1.20 BM25/code tokenizer on a copied candidate collection with text payload. Include pg_search only if AGPL/commercial license is accepted. Measure Recall@10/50, MRR/nDCG, exact identifier recall, cross-scope non-interference, p50/p95/p99, concurrency/QPS, index build time, steady write overhead, WAL volume, index size, shared memory, RSS, vacuum/compaction, crash/recovery and backup/restore.
4. Evaluate per-scope statistics explicitly. Add a cross-project and cross-namespace adversarial fixture with intentionally skewed high-frequency terms in hidden scopes; compare ranking scores/top-K when hidden-scope documents are added/removed. If the visible scope's ranking changes, decide whether that cross-scope influence is permitted; do not silently treat global BM25 scores as isolated.
5. The present context pack contains separate lexical and semantic arrays and has no RRF implementation. A likely quality improvement is a scope-aware rank-fusion layer: exact identifier/path matches and symbol results first-class; BM25/lexical, dense Qdrant and eventually sparse retrieval each produce provenance-tagged candidates; deduplicate by canonical chunk identity; calibrate via RRF or learning-to-rank, then optionally cross-encoder rerank top 50–100. Preserve separate raw scores and evidence in the decision trace; enforce project/namespace ACL before ranking; no candidate may bypass PostgreSQL hydration/ownership.
6. Only after the BM25/fusion winner is measured should Amai add one canonical ranking contract and semantic fingerprint. Index algorithm/config/tokenizer/field weights/query analyzer/corpus scope is a semantic input: it must be versioned, candidate-built, backfilled, parity-checked and rolled back as a generation, not silently substituted in place.

### 16.5 Multi-role audit and current disposition

- **Retrieval/ML:** strong candidate gap is calibrated cross-lane ranking rather than simply another vector engine. BM25/BM25F is worth measuring, but not presumed to outperform current ranking on code identifiers.
- **Data/security:** global corpus statistics can cross project/namespace boundaries. Privacy/non-interference test is mandatory before allowing BM25 to rank across protected scopes. Current ts_rank_cd does not use global corpus stats.
- **Architecture:** `pg_fts` 1.17 and `pg_textsearch` 1.5.1 are candidate PostgreSQL-native BM25 indexes; Qdrant 1.20 is candidate native vector-store BM25; no change to source-of-truth architecture is approved.
- **Performance/SRE:** PG extensions consume the same canonical database CPU, memory, WAL, maintenance and backup budget as indexing/writes. `pg_fts` has single-thread query execution; `pg_textsearch` has spill/compaction write latency and an approximate shared memory cache. Benchmark alongside active workload; do not install on the live PG instance for evaluation.
- **License/supply chain:** pg_fts and pg_textsearch declare PostgreSQL License; ParadeDB Community is AGPL-3.0. Audit exact source tarball, signature/digest, build reproducibility, security policy, maintainer bus factor and PG18 binary provenance before packaging.
- **Adversarial QA:** concurrent insert/update, abort, vacuum, crash during spill/merge, WAL replay, physical standby, partial index predicate/parameter plan, corpus-stat isolation, huge source chunks, multilingual tokens, acronym splitting and upgrade/downgrade/restore are required.
- **Maintainability:** no extension is a drop-in swap for current `ts_rank_cd` call sites. Preserve a provider-independent retrieval API so BM25 engine can be replaced behind a well-defined interface only after measurements.

External primary references:
- PostgreSQL ranking semantics / no global corpus statistics: https://www.postgresql.org/docs/current/textsearch-controls.html
- Qdrant 1.20 BM25/code tokenizer and memory/disk cost: https://qdrant.tech/documentation/manage-data/indexing/ ; https://qdrant.tech/documentation/search/text-search/full-text-search/ ; https://qdrant.tech/blog/qdrant-1.20.x/
- pg_fts v1.17.0 (Nov 9), PostgreSQL License, PG17/18 support, capability matrix: https://pgxn.org/dist/pg_fts/1.17.0/ ; https://pgxn.org/dist/pg_fts/1.17.0/doc/CAPABILITIES.html ; https://pgxn.org/dist/pg_fts/1.17.0/doc/COMPARISON_MATRIX.html
- pg_textsearch v1.5.1 and PostgreSQL License / PG17/18 support, preload and operational limitations: https://github.com/timescale/pg_textsearch/releases ; https://github.com/timescale/pg_textsearch ; https://www.enterprisedb.com/docs/pg_extensions/pg_textsearch/
- ParadeDB pg_search 0.26.6, AGPL-3.0 and pgvector/preload requirements: https://pgxn.org/dist/pg_search/0.26.6/ ; https://github.com/paradedb/paradedb/blob/main/pg_search/README.md
- PGroonga 4.1.0 and tokenizer docs: https://pgroonga.github.io/ ; https://pgroonga.github.io/reference/create-index-using-pgroonga.html


### 16.6 Scope-aware BM25 feasibility and tokenizer proof — 2026-11-13 16:42 MSK

#### Actual active scope cardinality and data boundaries

Additional live read-only queries established:
- `ami.code_chunks` occupies 997,223 rows across 10 projects and 60 distinct `(project_id, namespace_id)` pairs (out of 569 registered namespaces). 19 pairs have at least 100 chunks and 16 pairs have at least 1,000. The top populated pairs are bug_bounty/default 243,361; bug_bounty/continuity 159,929; hermes-agent/continuity 159,116; hermes-agent/default 157,758; chimera/continuity 55,107; chimera/default 50,749; amai/default 47,947; amai/continuity 47,937; amai/cold_lazy_order_proof 28,204; graphify/continuity and graphify/default 8,973 each. The remaining scope pairs are smaller/benchmark/test spaces.
- `code_chunks.content` source text total is ~755,235,755 UTF-8 bytes (~720 MiB logical; `pg_column_size` sum ~447 MiB due PostgreSQL storage compression/toast). The lexical GIN index is ~227 MiB. An additional BM25 index is additive storage/write/WAL until the old GIN path can be safely retired; benchmark the real size rather than estimating from unrelated Wikipedia data.
- `ami.code_chunks`, `ami.code_documents` and `ami.code_symbols` have `relrowsecurity=false` and `relforcerowsecurity=false`; there are no RLS policies on these tables. Read-only `has_table_privilege` confirms `ami_admin`, `ami_indexer` and `ami_app` all have SELECT. Amai's current visibility contract is enforced by the application resolving `visible_scopes` and putting both project_id and namespace_id in each query, not by PostgreSQL RLS. This makes scope-specific scoring important: a single BM25 index over the whole table uses global statistics even though each application's SQL returns rows for one scope.
- No claim of direct RLS bypass is made here: current app request code is scope-aware. The precise concern is that hidden-scope corpus content can change BM25 N/df/avgdl and alter visible-scope ranking/relative scores. In the absence of RLS, a DB principal with direct SELECT can already read the rows; application/API callers still rely on the scope resolver. Keep this distinction in security reviews.

#### PostgreSQL code tokenization — live experiment

Read-only `SELECT to_tsvector('simple', ...)` on actual PostgreSQL 16.14 returned:
- `camelCase` → `camelcase` (one lexeme; query `camel` does not find it).
- `HTTPServer` → `httpserver` (one lexeme).
- `jsonHTTPStatus` → `jsonhttpstatus` (one lexeme).
- `snake_case` → `snake`, `case` (two lexemes; positions adjacent).
- `foo.bar` → `foo.bar` (one lexeme); `std::path` → `std`, `path`.
- `C++`/`C#` produced `c` plus punctuation token classes (the simple config does not encode programming-language boundaries).

This is a measurable limitation in the current lexical index as well as any BM25 extension using PostgreSQL's same `simple` text-search parser. `pg_fts.to_ftsdoc('simple', text)` and `pg_textsearch WITH (text_config='simple')` do not magically add Qdrant's 1.20 `code` tokenizer. For code-aware lexical retrieval, test a deterministic immutable normalization stage that emits split tokens for camelCase/acronyms/snake_case/path separators while preserving the original exact identifier as a distinct token. Apply the same normalization to document and query text. Do not lowercase or discard original case-sensitive identifiers; preserve exact-path/symbol lookup and raw string search as separate candidates. Treat normalization changes as a semantic pipeline change and create a fresh search generation.

#### Partial-index and partition options for corpus-local BM25

- `pg_textsearch` explicitly supports BM25 partial indexes. Its README demonstrates one BM25 partial index per category/language and requires `to_bm25query(query, index_name)` to select it; implicit `text <@> 'query'` skips partial indexes. It also documents that BM25 statistics are local to each physical index/partition, and scores across partitions may use different IDF scales. This offers a clean technical option for per-scope corpus statistics, but every scope needs its own indexed corpus and named index.
- PostgreSQL's partial-index planner rule is a hard constraint: the planner must prove at plan time that the query WHERE clause implies the partial-index predicate; parameterized scope clauses do not work with a partial index in a generic prepared plan. Amai currently binds project_id and namespace_id as `$1/$2` in prepared tokio-postgres queries. Therefore creating partial indexes alone is not enough. A proof must test exact `EXPLAIN (ANALYZE, BUFFERS)` plans with the actual driver/prepared-statement lifecycle. Possible designs include trusted UUID literals generated only from resolved database scope IDs, a custom-plan/plan-cache policy, or declarative partition pruning. User query text and all non-scope values must remain bound parameters; never interpolate untrusted text.
- `pg_fts` uses per-index BM25 corpus statistics (`fts_index_stats` exposes N/avgdl, `fts_index_df` exposes term df) and its 1.17 changelog confirms partial-index correctness fixes. Its published README does not provide a direct per-tenant recipe; test explicit partial `fts` indexes on `(project_id, namespace_id)` scope predicates and verify the BM25 top-K path uses the intended index. Also test the historical partial-index `fts_count` bug fix and all current update/visibility cases.
- PostgreSQL 18 declarative partition pruning can defer parameter-based pruning until execution, while `pg_textsearch` states its BM25 statistics are local to each partition. However partitioning the existing canonical `ami.code_chunks` table is a major schema change: current `PRIMARY KEY(chunk_id)` and `uq_ami_code_chunks_qdrant_point_id_global` unique index cover columns that do not include the partition key. PostgreSQL requires partition-key coverage for unique constraints/indexes on partitioned tables. Partitioning therefore threatens the current global chunk/Qdrant point identity contract unless a separate global identity registry is designed and proven. Do not adopt partitioning as a quick BM25 workaround.
- The current 60 used scope pairs (16 at >=1,000 chunks) make a targeted test with 16 high-volume partial BM25 indexes more plausible than 569 namespace indexes. That is still only a benchmark/prototype hypothesis. Low-volume scopes can keep `ts_rank_cd`/exact search initially. A hybrid of BM25-only large scopes and ts_rank for small scopes creates different score distributions; do not combine raw scores across scopes as though calibrated. Use rank-based fusion (RRF) or an explicit calibrated ranking model.

#### Retrieval cross-scope ordering and fusion consequence

Source inspection confirms `prepare_context_pack()` loops each `visible_scope`, and each PostgreSQL lexical search returns `ORDER BY score DESC` inside that scope. It appends each scope's rows into shared `documents`/`symbols`/`chunks` vectors and serializes separate `exact_documents`, `symbol_hits`, `lexical_chunks`, `semantic_chunks` arrays. It does not sort lexical hits globally by a comparable score. Qdrant semantic search is different: it gathers candidates across visible scopes, hydrates and sorts them by dense score (same query vector/model/dimension).

Therefore per-scope BM25 is compatible with the existing lexical-per-scope query structure, but its scores are not directly comparable across scope-local indexes. Preserve one ordered result list per scope and attach a rank position; fuse candidate ranks (not incomparable raw BM25 scores) across scopes and search lanes. Keep source lane, source scope, index/profile ID, raw engine score, local rank, canonical chunk_id and provenance in a structured candidate record. RRF can be the first low-assumption baseline; a learning-to-rank model can follow only after judged training/validation sets. Exact path and exact symbol results should remain explicit high-confidence evidence, not disappear into BM25/dense fusion.

#### Revised BM25 candidate decision

1. **First PG prototype:** `pg_textsearch` 1.5.1 on a disposable PostgreSQL 18.7 copy, using 16 partial BM25 indexes on scopes with >=1,000 chunks, then test whether the current prepared/parameterized query can select them. The docs clearly support partial indexes and explicit index references. Also test a smaller `pg_fts` 1.17.0 prototype for top-K speed/feature parity; its single-thread scan limitation and own BM25 index corpus stats are recorded.
2. **Do not start with 60 indexes.** Start with 2–3 representative scopes (one high-volume, one medium, and one newly created/small), verify migration lifecycle and writer overhead, then test the 16 large scopes only if evidence warrants it.
3. If prepared parameterized queries cannot use the partial indexes safely, prefer a trusted scope-aware query planner with immutable index registry and custom `EXPLAIN` assertions; avoid turning every query into unsafe dynamically formatted SQL. A `pg_textsearch` BM25 partial-index selector must never be supplied by the caller.
4. Add exact tokenizer fixtures for camelCase, HTTPServer, jsonHTTPStatus, snake_case, foo.bar, `std::path`, C++, C#, Unicode and Russian/English mixed identifiers. Test both query→document and document→query forms, exact IDs, false positives and offset/path provenance.
5. Run cross-scope frequency-skew tests: one hidden scope contributes many occurrences of a query term; a second hidden scope adds long documents with low term overlap; check whether a visible scope's local top-K and BM25 scores change. For per-scope indexes, they must remain stable when another scope changes. This is both a data-isolation regression and a ranking-fairness property.

Updated role assessment: **Security/data** remains REVIEW because code tables lack RLS (application scope resolver is the active boundary) and global BM25 corpus statistics can couple scopes. **Architecture/retrieval** has a new actionable hypothesis: partial BM25 indexes + per-scope rank lists + RRF may add a BM25 lane without changing Qdrant or canonical source identity. **Adversarial QA/SRE** requires parameterized partial-index plan tests, partial-index create/drop/scope lifecycle, concurrent insert/delete/vacuum, crash/restore and per-scope stats invariance. Nothing has been installed or changed in production.

Additional primary references: PostgreSQL partial-index planner implication/parameter rule https://www.postgresql.org/docs/18/indexes-partial.html ; `pg_textsearch` partial indexes and explicit index naming https://github.com/timescale/pg_textsearch/blob/main/README.md ; `pg_textsearch` partition-local corpus statistics, RLS-statistics warning, limits and compaction https://github.com/timescale/pg_textsearch/blob/main/README.md ; `pg_fts` partial-index bugfix/corpus stats/release details https://pgxn.org/dist/pg_fts/1.17.0/CHANGELOG.html ; Qdrant 1.20 code tokenizer/BM25 features https://github.com/qdrant/qdrant/releases/tag/v1.20.0 .

**No BM25 extension, schema/index, PostgreSQL configuration, Qdrant payload, search query or active ranking path was changed. This section is research only; no live service was restarted or modified.**

## 17. Exact persisted-projection, reader and lifecycle compatibility revalidation — 2026-12-06 15:20 MSK

### 17.1 Revalidation scope and current execution boundary

This section is an exact-source read-only audit against worktree HEAD 50ef0d7cb012921f4440a651682d08869f03c1b1. The worktree had 174 pre-existing dirty/untracked entries. No source, schema, runtime configuration, model artifact, service, database, Qdrant collection, release pointer or production data was changed in this revalidation.

The read-only runtime snapshot at 2026-12-06 15:09 MSK showed:
- amai-maintenance.service: inactive/dead, MainPID=0, NRestarts=0.
- amai-observe.service: active/running, MainPID=13651, NRestarts=1, started 2026-12-05 21:17:24 MSK.
- Observe executable resolves through /home/art/.local/share/amai/current to immutable release directory 20261109-022311-03370269eb72; running binary SHA-256 cba6fb787b669104032aed2a58880bb2ab75d4efe8d269bdfc5029f24fbd4600.
- Resource Governor profile is mode="adaptive", enforcement_enabled=false.
- config/proof_runner_manifest.toml contains only its seven-line empty/header scaffold.
- No maintenance worker was running during this audit. No source edits, DB/Qdrant writes, tests against services, service restarts or release changes occurred.
- An approved pure unit-test runner was invoked once, but it stopped while compiling openssl-sys 0.9.112, before test listing or test execution. The system resolves pkg-config openssl to OpenSSL 4.0.3 headers/runtime; that crate explicitly rejects OpenSSL 4 and supports OpenSSL 1.1/1.1.1/3.x (or its documented LibreSSL range). An OpenSSL 3.5.5 runtime library is present, and separate Node headers identify OpenSSL 3.5.9, but these headers/runtime are not an exact paired development installation. They were not combined or spoofed. This is a build-environment blocker, not a test failure and not an indexer correctness result. No package install, ABI override, vendor patch or test-runner environment change was made.

This current snapshot supersedes older maintenance-active/PID evidence in the November notes. The old release is still serving observe; the dirty worktree has not been deployed.

### 17.2 Exact persisted-projection and consumer matrix

The current canonical code index is not one isolated vector table. One source/document row participates in several distinct derived and evidence-bearing projections; candidate generation cannot be introduced safely by updating only Qdrant.

| Persisted artifact / identity | Writers and lifecycle | Production readers / consumers | Cleanup, evidence and compatibility boundary | Generation implication |
|---|---|---|---|---|
| ami.code_documents | src/postgres/postgres_index_maintenance.rs document replacement/upsert; current unique source key is namespace + relative_path; stores root/path, source SHA/size, language/source kind, content, structure/import/export/diagnostic/metadata and generated FTS | Document FTS/exact search in src/postgres/postgres_search_runtime.rs; source identity/revision lookups; workspace structure hydration; maintenance source-reuse and stale inventory | Deferred document INSERT/UPDATE/DELETE evidence triggers; document deletion cascades derived rows and audits evidence; upsert can update a stable row while derived projection changes | Cannot use this table as a candidate write surface without firing canonical evidence effects and colliding on one row per path. Stable source identity must be separated from versioned parser projection or evidence semantics must be explicitly versioned. |
| ami.code_symbols | Replaced by document indexing; symbol rows linked by document_id and carry kind/name/ranges/metadata/FTS | Symbol FTS/exact lookup; workspace graph/symbol hydration; evidence provenance | INSERT/UPDATE/DELETE capture/audit triggers; evidence graph links may refer to symbol IDs | Candidate parser output must not emit canonical evidence changes until promotion. Generation-specific symbol occurrences need explicit identity and evidence mapping. |
| ami.code_chunks | Rebuilt per document and linked to Qdrant point ID + collection alias; content, source ranges, metadata and generated FTS | Chunk FTS/exact lexical search; Qdrant-candidate hydration; point-ID ownership; stale cleanup | Doc FK cascade; global point-ID uniqueness and point ownership; FTS/lexical indexes. No same canonical-evidence capture triggers as docs/symbols in the inspected bootstrap SQL. | Current chunk rows are single-generation and globally own Qdrant points. Candidate/active generations cannot be mixed in place without revising uniqueness, FK, writer, readers and cleanup semantics. |
| Qdrant code points / collection | src/indexer.rs::vector_points_from_embeddings builds payload (project/namespace/root/path/language/source kind/document ID/source SHA/chunk ranges/trust); staging and publication happen through Qdrant + PG writer flow | Semantic router queries the configured code alias/collection by visible scope; SQL hydration requires point ID plus project/namespace/document ID/collection alias and validates source metadata when supplied | Orphan cleanup markers v2 pin project/scope/document/collection alias and optional physical collection; replay cursor v1 is bounded and resumable; old alias-only markers remain legacy | Payload has no pipeline fingerprint or generation ID; marker pins physical collection, not semantic generation. Candidate collection needs immutable generation identity in collection manifest and point payload; cleanup must be generation-specific and cannot infer ownership from alias alone. |
| Snapshot / source revision / maintenance manifest / cursor | CodeIndexSnapshot records root/project/namespace/path-policy hash/changed paths/source revisions (size + SHA); queue manifest v2 records artifact version, snapshot ID, reconciliation base and snapshot; cursor v1 records snapshot ID + next path index | Incremental root worker reuse, resume and final source revision validation | Manifest reuse validates path policy and source snapshot identity; the cursor can survive process restart and resume the same snapshot | There is no semantic pipeline fingerprint in snapshot/manifest/cursor. A completed cursor can remain valid when parser, grammar, tokenizer, model, vector metric or persistence/read semantics change while sources do not. Bump-on-path-policy alone does not solve semantic invalidation. |
| In-memory filesystem observer queue | Watcher inserts root paths into process-local DirtyRoots = Arc<Mutex<BTreeSet<PathBuf>>>; guard requeues leased dirty roots on failed pass | Maintenance scheduler wakes indexer worker and preempts interval | Durable inventory state persists aggregate root/reconciliation observations, not the dirty event stream or per-path content revisions. Queue is lost on process restart; full/periodic reconciliation is the recovery backstop. | Candidate backfill cannot treat watcher queue as a durable source-change journal. Needs a durable revision/HWM/change log shared by maintenance and direct indexing, or final full reconciliation while all index writers are excluded. |
| Edge Cache cached_documents and FTS/snippet sidecar | Source-content cache upsert by project/namespace/path with file SHA; sidecar is best-effort and only accepted when matching canonical SQLite preview | Exact source/document lookup and bounded snippet preview; used as source cache/fallback rather than canonical semantic generation selector | Source SHA and canonical SQLite row gate snippet reuse; stale sidecar alone is ignored; deletion removes canonical SQLite row transactionally then sidecar best effort | Raw-source cache can remain generation-independent only if its contract stays raw bytes/source revision. Any parse/chunk/tokenized/embedded data in this cache would need generation identity. Current generationless context caches are a separate issue below. |
| Local standard context-pack cache | cache_key over stack/project/namespace/retrieval mode/limits/time/query; scope_signature appended | build_context_pack capture path | Cache payload includes retrieved documents/symbols/chunks/workspace graph and provenance | No generation/pipeline identity. A prior generation's pack can be returned after promotion if query/scope key is unchanged. |
| Local fast context-pack cache | Fast key hashes same request parameters (no generation); in-memory TTL entry | execute_context_pack_capture_with_options fast path | Fast cache is checked before prepare_context_pack builds/executes the SQL/semantic retrieval path | This is especially important: a request can hit a stale fast cache before reading the active-generation registry. Resolve and pin a read view before any local/Edge/fast cache lookup; include generation identity in keys and payload provenance. |
| Edge SQLite context_pack_cache_entries | Upsert by cache_key and separate scope_signature; payload JSON and cache timestamp persisted | Standard cached context pack lookup | Key and scope only; no active generation validation | Add generation ID + pipeline fingerprint to both key and entry; reject legacy/unknown-generation entries after a semantic cutover or explicitly route them to a verified legacy generation. |
| Edge SQLite fast_context_pack_cache_entries and fast sidecar | Upsert keyed by fast_cache_key; also writes sidecar | Fast context pack lookup before context pack preparation | Cache uses TTL/durable flag only; SQLite/sidecar persistence is not an authoritative generation registry | Must be generation-keyed and selected only after the canonical read view is pinned; stale sidecar cannot outvote the generation registry. |
| Dashboard / status / observe | Reads process/service status and Qdrant collection/service metrics; no current PG active generation registry exists | Dashboard Qdrant card, observe live Qdrant collection probe, operational status snapshots | Reports queue/collection health, not semantic generation parity, backfill, source coverage or active pipeline identity | Add read-only active/candidate/retired generation and coverage/lag/rollback telemetry only after canonical registry contract; do not make dashboard a second authority. |

Evidence classes: table/reader/trigger/manifest/cache facts above are OBSERVED in current worktree source. Runtime unit/release facts are OBSERVED at the stated time only. Qdrant/PostgreSQL API semantics are DOCUMENTED as below. Any proposed generation design is DERIVED / PROPOSED, not implemented.

### 17.3 Query read-view and cache-consistency defect

prepare_context_pack() obtains different lanes through multiple PostgreSQL operations using the same tokio_postgres::Client: exact/document results, symbols, lexical chunks, semantic candidate hydration, then workspace structures/symbols. The function itself does not open a REPEATABLE READ transaction. PostgreSQL's default READ COMMITTED mode gives each successive SELECT a snapshot from the start of that statement; successive SELECTs in one transaction may therefore see different committed states. The official PostgreSQL 16 docs state this explicitly (Transaction Isolation, §13.2.1, lines 61–64: https://www.postgresql.org/docs/16/transaction-iso.html).

A second-generation active-pointer swap between document, symbol, chunk and workspace-graph SELECTs could therefore mix active and candidate projection rows if those readers simply consult a mutable active pointer per call. Qdrant query/hydration adds a further cross-store boundary.

The safer contract is not to hold one long PostgreSQL transaction across embedding/HTTP/Qdrant calls. Instead:
1. At the request boundary resolve one immutable CodeIndexReadView from the canonical PG registry: generation_id, pipeline_fingerprint, PG projection schema/version, physical Qdrant collection, vector name/dimension/metric, immutable model/tokenizer/pre/post-processing manifest, source snapshot/revision watermark and generation status.
2. Pin that exact read view before any fast/standard/Edge context-pack cache lookup. Pass it explicitly to all document/symbol/chunk/workspace-graph queries, Qdrant calls and SQL hydration.
3. Candidate rows and active rows are immutable after their generation reaches READY; every query filters the pinned generation, not a mutable "active" alias. A request that began on generation N may finish on N after N+1 is promoted.
4. Context-pack cache keys and cache-entry payloads include generation_id and pipeline_fingerprint; if the active read view cannot be established or its generation is RETIRED/UNKNOWN, fail closed or use an explicitly proven legacy route.
5. Keep the prior physical collection and PG projection until readers of generation N are drained and rollback/replay retention conditions are met. Prefer explicit bounded read pins/leases or a conservative observed retention barrier; a local cache TTL alone is not proof that no request can still use the old generation.

A short PostgreSQL transaction can atomically read the registry row and pin/read-lease it; immutable generation filters then keep multi-statement PG results consistent even under READ COMMITTED. Use REPEATABLE READ only where mutable non-generation data also requires one transaction snapshot, not as a substitute for cross-store pinning. An active-pointer read on every SQL lane is unsafe.

### 17.4 Semantic identity and dependency completeness

The current AppConfig exposes model alias, vector dimension, physical collection/alias, distance, chunk byte/line/overlap controls and retrieval mode. These are configuration values, not a persisted canonical semantic pipeline identity.

Exact lockfile versions re-read at this HEAD include:
- Tree-sitter 0.25.10; Rust grammar 0.24.1; TOML grammar 0.7.0; JavaScript 0.25.0; JSON 0.24.8; TypeScript 0.23.2.
- tokenizers 0.22.2; FastEmbed 5.13.0; hf-hub 0.4.3; ONNX Runtime binding 2.0.0-rc.11; Qdrant client 1.17.0; tokio-postgres 0.7.16.
- Vendored FastEmbed .cargo_vcs_info records upstream commit 5b72a75ccf85fcb6b9aff90787bf9ce5954dd137 with dirty=true; current 58-file vendor tree digest rechecked as 91cdd19c89a28ea3d4fcee3702242933f34155d0827d0e610fa756b52e8a620b.

The code embedding initialization currently calls TextEmbedding::try_new(InitOptions::new(model).with_show_download_progress(false).with_intra_threads(...)). The vendored FastEmbed loader resolves the Hugging Face model repository by model code using ApiBuilder::model(model_name) without an explicit immutable revision. It resolves cache location from HF_HOME and endpoint from HF_ENDPOINT; the current Amai code does not pin these to a signed repository commit or verify ONNX/tokenizer/config file digests before load. The Jina alias resolves to jinaai/jina-embeddings-v2-base-code; the cached embedder identity is only model alias + intra-op threads, and its query-vector cache is keyed by raw input text. The main model alias/config name, vector dimension and lockfile version do not prove the actual downloaded artifact identity.

A canonical semantic fingerprint therefore needs a curated semantic dependency registry, not a hash of the whole Cargo.lock and not a short model alias:
- inventory/path-policy version + exact policy digest;
- language detector and active grammar dispatch/grammar package digests;
- source normalization, parser/extractor schema and diagnostics semantics;
- chunking boundaries, overlap, byte/line/token budgets and source-span contract;
- tokenizer library/source digest, tokenizer.json, tokenizer_config.json, special_tokens_map.json, config and actual normalization/truncation/max-length semantics;
- model repository ID, immutable upstream revision, ONNX/quantized model digest and any external model data/config;
- FastEmbed vendored tree digest and selected loader/runtime implementation; ORT/ORT-SYS/native shared-library identity where it can change output;
- embedding pooling, normalization, prefix/instruction/query-vs-document conventions and vector output policy;
- vector dimension, distance metric, named/unnamed vector, Qdrant payload contract and canonical point identity mapping;
- PostgreSQL document/symbol/chunk projection schema, FTS config/analyzer/ranker and reader/hydration contract;
- evidence projection/mapping contract and any trust/provenance semantics affected by representation change.

Maintain separate:
- pipeline_fingerprint: canonical digest of all inputs that can alter persisted or retrieved semantic output;
- generation_id: a unique immutable build/lifecycle identity for one full source snapshot/backfill/reconciliation, even when reusing the same pipeline fingerprint;
- execution_profile_id: CPU/GPU provider, threads, batch sizes, Resource Governor policy and I/O pacing only when parity evidence proves they do not alter semantic output;
- build_compatibility_id: compiler/target/native ABI/runtime identity needed for reproducible execution, not conflated with semantic input unless it changes output.

Canonical manifest serialization must pin schema/version, normalized strings, numeric encodings, sorted component names and file digests, reject unknown required fields and absent artifacts, and be reproducibly hashed. Model cache loading must resolve immutable revision/file hashes; mutable Hub main/latest or a filesystem cache path must never silently become the model identity.

### 17.5 Candidate generation, source catch-up and cross-store promotion

The current maintenance queue is resumable for a single source snapshot but not a durable change journal:
- Filesystem observer dirty roots live in process memory; its persisted heartbeat records status/PID/time/root counts only.
- Inventory state records aggregate root observation/reconciliation timestamps and root history, not every file revision or durable per-path mutation event.
- Direct CLI indexing and automatic maintenance share the code-index workload lock, but their filesystem updates are not appended to a common durable file-change log.
- The current snapshot/source SHA protects each indexed pass from many stale reads; it does not let a long-lived candidate generation replay every file mutation that occurred after its source snapshot and before cutover.

This is a second independent cutover blocker. Two acceptable design families require proof:
A. Durable source-change journal / revision HWM (preferred for low cutover pause): both direct indexer and maintenance writer append durable, idempotent project/namespace/root/path source revision events (including deletes, renames/moves and path-policy/root changes) to one canonical journal in the same commit discipline as source publication. Candidate generation records its starting journal HWM, backfills a pinned file inventory, then replays journal tail idempotently until caught up. Promotion closes new admission briefly, drains in-flight source writers, reads and applies the terminal journal tail, verifies HWM continuity and source inventory parity, then switches active pointer. Journal retention cannot delete records while any candidate/rollback generation still depends on them.
B. Exclusive final full reconciliation (simpler but more pause): candidate backfill is performed independently, then all direct/maintenance writers are excluded by the existing workload lock; perform a complete bounded inventory/source hash reconciliation into the candidate, verify PG/Qdrant exact sets and policy roots, then promote. This may block source visibility during the final full scan and must meet measured availability/queue-age requirements; it cannot be claimed acceptable before measuring.

The in-memory dirty-root observer queue alone is not a valid catch-up contract. A periodic full reconciliation can repair eventual drift, but it does not prove a candidate was complete at the instant its active pointer was published.

Preferred control plane:
- PostgreSQL is the sole canonical registry for generation lifecycle and active read-view selection.
- Candidate PG rows live in separate generation-scoped projections; candidate Qdrant points live in a separate immutable physical collection named by generation.
- Qdrant aliases are not the authority for cross-store active selection. Qdrant documentation says collection-alias operations are atomic inside Qdrant and can switch multiple alias operations without affecting concurrent Qdrant requests (Collections -> Collection Aliases / Switch Collection, https://qdrant.tech/documentation/manage-data/collections/, lines 1960-1965 and 2095-2114). This does not make a Qdrant alias update atomic with a PostgreSQL registry update. Readers should use the pinned physical collection from their PG read view. A compatibility alias, if retained, is a separately reconciled secondary projection.
- One short transaction changes the PG active generation pointer after the candidate has reached READY and exact same-manifest verification has passed; state transition is conditional on previous generation and expected registry revision to prevent racing promoters.
- On crash before PG pointer commit, candidate remains non-serving and can be verified/resumed or retired. After PG pointer commit, candidate is the canonical serving generation even if the secondary alias projection is delayed; alias reconciliation is idempotent and must not redirect readers using the pinned PG view.
- Old generation remains queryable until read pins drain; rollback requires old generation to be current at the same source HWM or replayed from the journal. Retaining stale old vectors is not a valid rollback promise.
- GC may remove candidate/retired generation only after no active reader pins, no in-flight writer, no cleanup/replay/custody obligation, and a fresh recovery/backup state confirms deletion is reversible or explicitly retired.

### 17.6 Evidence, cleanup, ACL and compatibility matrix

| Boundary | Required rule for generation-aware implementation | Current status |
|---|---|---|
| Canonical source and evidence nodes | Keep source identity stable; candidate parser/model rows must not write through current canonical document/symbol evidence triggers. Define promotion-only/idempotent evidence projection and source-vs-representation semantics. | OPEN |
| Candidate PG writer ACL | Add least-privilege rights only on candidate registry/projection tables; candidate writer must not get graph/evidence table access or direct trigger bypass. | OPEN |
| Canonical readers | Every document/symbol/chunk/workspace-graph lane receives the same pinned generation ID and filters all reads by that ID. | OPEN |
| Semantic Qdrant | Query the pinned physical collection/vector contract; hydrate only matching generation ID + point ID + source/document identity. | OPEN |
| Exact source cache | Keep Edge cached source content generation-independent only if it remains raw-source data; generation key required for derived structures. | OPEN |
| Context-pack cache | Resolve active read view before any cache hit; add generation ID + fingerprint to local, fast, SQLite and sidecar keys/payload; unknown-generation entries fail closed or explicit legacy route. | OPEN |
| Queue snapshot/manifest/cursor | Bind semantic fingerprint, generation ID, immutable component manifest and source snapshot/HWM; reject completed cursor under a different pipeline fingerprint. | OPEN |
| Source change during backfill | Durable source-change journal with replay HWM, or final exclusive full reconciliation; dirty-roots memory queue is insufficient. | OPEN |
| Qdrant orphan cleanup | Marker, cursor, point lookup and deletion must bind generation ID and immutable physical collection; old legacy markers remain isolated and cannot delete active collection points by alias reuse. | OPEN |
| PG stale cleanup / full-empty scope | Deletes must be scoped by generation and exact source inventory; no candidate cleanup cascades into active source or evidence nodes. | OPEN |
| Registry and promotion | PG is the sole serving authority; transition is conditional/idempotent and uses expected previous generation/registry revision. Qdrant alias is secondary only. | OPEN |
| Readers already in flight | Explicit generation read pins or proven retention barrier; no GC while requests/cache entries may still rely on the generation. | OPEN |
| Mixed version / rollback | Old and new processes/schema/readers/writers are tested across transition; old generation source HWM remains current or replayable. | OPEN |
| Dashboard / observability | Expose active/candidate/retired generations, fingerprint, source HWM/lag, PG↔Qdrant set parity, read pins, cache-hit generation and cleanup debt as telemetry, not a second authority. | OPEN |
| Resource Governor / SLO | Reserve dual-generation PG/Qdrant disk, memory, embedding/inference, WAL and I/O in the existing shared Governor; candidate admission is bounded and fair. | OPEN |
| Legacy corpus/bootstrap | Existing active collection and PG rows must be measured and assigned verified or explicit LEGACY_UNKNOWN identity before mixed routing/promotion. | OPEN |

### 17.7 Options compared and disposition

| Option | Description | Advantages | Principal risks / cost | Disposition |
|---|---|---|---|---|
| A. Immutable generation projections + one PG active pointer | Stable source identity plus generation-keyed derived PG projections and one physical Qdrant collection per generation; readers pin one PG-selected read view | Isolates candidates from canonical evidence triggers; clean read/cutover/rollback identity; supports mixed old/new readers by explicit generation | More storage during backfill; schema/readers/cleanup/cache all need changes; source catch-up/HWM required | Preferred investigation direction, NOT accepted design |
| B. Candidate side staging then overwrite canonical tables | Build PG/Qdrant separately, then materialize candidate into current code_documents/symbols/chunks and switch alias | Smaller steady schema footprint | Evidence triggers fire during copy; same unique path/document rows collide; partial copy/alias/PG failure can expose mixture; caches/queries lack a cut | Rejected as default; can be reconsidered only with a fully transactional, evidence-aware promotion protocol |
| C. Add generation column to current tables | Same tables contain active/candidate rows separated by generation ID | Superficially fewer new relations | Existing PK/unique constraints and document path uniqueness need redesign; every reader, FK, evidence trigger, stale cleanup, point ID owner and Edge cache caller must add gen predicate; omission leaks or deletes across generations | Not preferred; high omission/migration risk |

Important refinement: generation-wide global identity is the least invasive fit for the current semantic router because it embeds one query vector and reuses it across every visible scope. Per-scope generations could reduce blast radius but require query embedding once per distinct model/fingerprint group, score calibration across generations, and a different context-pack read-view contract; this is a later architecture option, not the first implementation.

### 17.8 Role-lens review — external executor self-review only

The external executor is not allowed to assign or impersonate the internal H1/H2/H3 roles. This section records independent analytical perspectives, not real agent sign-offs:
- Architecture / correctness: immutable generation projections and one pinned read view solve cross-lane generation mixing; active pointer alone without request pin is insufficient.
- Data / PostgreSQL: canonical doc/symbol triggers and current unique keys mean candidate writes require isolated projection tables and explicit evidence promotion. READ COMMITTED successive SELECT snapshots make the current multi-query context pack vulnerable if a future active pointer is read independently for each lane.
- Retrieval / ML / supply chain: same vector dimension does not establish same embedding space; explicit model commit + exact ONNX/tokenizer/config digests + preprocessing/pooling/normalization contract are mandatory. FastEmbed vendor loader must not silently resolve mutable Hub main.
- Security / privacy: no candidate rows in canonical evidence graph; no hidden-scope BM25 stats or candidate metadata side channel; least-privilege candidate writer; no alias-based tenant/namespace bypass.
- SRE / recovery: source HWM replay or exclusive final rescan; conditional PG pointer transition; crash recovery around collection creation, partial batch, source tail replay, pointer promotion, alias drift, reader drain and old generation GC.
- Performance / Resource Governor: dual physical generations and background embeddings need explicit aggregate CPU/RAM/VRAM(if supported)/disk/WAL/IO reservations using the one existing Governor. No independent candidate resource controller.
- Adversarial QA: model swap same dimension, changed grammar but same SHA, crash after point ACK before PG pointer, source deletion during candidate, duplicate/replayed journal item, active pointer switch during context pack, old-reader GC race, cache hit before generation resolution, and post-cutover rollback after source HWM advances.
- Maintainability / supportability: one curated semantic registry and canonical read-view contract, no copied version strings or local per-consumer invalidation flags; stale/unknown generation fails closed and is operator-visible.

These are analytical findings by the single external executor, not independent reviews by internal specialists. A future H0/internal review request, if separately authorized, must receive the exact immutable candidate hash; no such review occurred.

### 17.9 Reproducibility / validation disposition

- This section is source-level exact-path review, not code implementation, database migration, integration proof or acceptance.
- The approved pure test allowlist was attempted with ./scripts/test_local_indexer_unit.sh, but Cargo stopped in openssl-sys 0.9.112 build before tests: system OpenSSL headers resolve to 4.0.3; the crate rejects OpenSSL 4. A separate 3.5.5 runtime library exists but the machine's paired development headers are absent; Node-shipped headers are 3.5.9 and were not mixed with the 3.5.5 library. No source/test code or build configuration was modified to bypass this incompatibility.
- No service-backed proof was attempted because this revalidation package was read-only and no supported build was available. No stage proof, baseline, test PASS, deployment or Gate closure is claimed.
- To unblock local test execution safely, provide a coherent supported OpenSSL 3.x development pair (headers, pkg-config metadata, linker libraries all from the same package build) or an independently pinned in-repo/system toolchain profile. Do not mix 4.0.3 headers with 3.5.5 libraries, or 3.5.9 headers with 3.5.5 library, merely to satisfy the build script.

Current disposition: Safe Evolution remains OPEN / NOT IMPLEMENTED / NOT TESTED. Stage 2 IDX-S2-01 remains PARTIAL. The leading architecture hypothesis is Option A, but it is NOT ADOPTED and no schema/code changes are permitted until all reader, evidence, catch-up, ACL, Resource Governor, migration and rollback gates have a bounded design and test plan.

## 18. Generation lifecycle and transactional source-change journal — design refinement, 2026-12-06 15:31 MSK

This section turns the §17 candidate architecture into explicit state, watermark and recovery invariants. It is still a design proposal; no table, state, lock, event, reader or migration is implemented.

### 18.1 Current PG writer transaction anchors

Exact source order in the existing writer:
1. Qdrant point IDs/payloads are staged under a durable orphan-cleanup marker pinned to the physical collection.
2. Source SHA/path-policy and alias binding are revalidated after Qdrant stage and immediately before PG publication.
3. replace_document_index_with_document_id_detailed() opens one PostgreSQL transaction, locks the registered project root FOR SHARE, upserts ami.code_documents, deletes prior ami.code_symbols and ami.code_chunks for that document, inserts replacement symbols/chunks, then commits.
4. A failure before/at commit is classified separately; the caller checks existing PG point ownership and compensates only newly staged Qdrant points or retains the durable marker for later cleanup.

Stale deletion is a separate path:
1. Write a durable Qdrant orphan-cleanup marker for exact project/namespace/document/alias/physical-collection scope.
2. Recheck source path and policy.
3. Delete Edge Cache source preview (rebuildable).
4. In a PostgreSQL transaction, lock the registered project root FOR SHARE, delete exactly the stale document row (cascading symbol/chunk rows), then commit.
5. Clear the Qdrant document points after PG deletion; retain marker if this cannot be proven complete.

These are two precise commit points for an outbox extension: append an UPSERT_SOURCE event in the same PG transaction as canonical document/symbol/chunk publication; append a DELETE_SOURCE tombstone in the same PG transaction as the canonical document delete. A Qdrant ACK alone is not the candidate-generation source-of-truth event, and a process-local watcher notification is not a commit record.

### 18.2 Source journal contract

Preferred candidate: a PostgreSQL transactional outbox/source revision journal, scoped per namespace + registered-root incarnation.

Minimum fields:
- stable event identity plus root_incarnation, project_id, namespace_id, relative_path and canonical source/document identity;
- event kind UPSERT_SOURCE or DELETE_SOURCE (plus ROOT_REPLACED / PATH_POLICY_CHANGED / SCOPE_RECONCILED control events);
- per-root/namespace monotonically committed revision, source SHA-256 and size for UPSERT; prior source/document identity for tombstone;
- writer operation/idempotency ID, publication transaction identity and committed timestamp for diagnostics;
- consumer state is *not* stored as a global event processed flag; each candidate/rollback generation tracks its own per-root revision cursor and terminal HWM.

The event must commit in the same transaction as the canonical PostgreSQL source/document mutation. That means failed Qdrant staging or a rolled-back PG publication produces no committed UPSERT event; a committed PG deletion produces a DELETE event even if Qdrant cleanup remains pending under its marker. The event describes the canonical source-projection state, not an uncommitted filesystem notification.

Do not use a plain bigserial value as a complete commit-order watermark without proving commit ordering: two transactions can allocate sequence IDs in one order and commit in another, and a consumer can observe a higher committed ID while a lower one is still uncommitted. A safer simple design is one revision-head row per namespace + root_incarnation. Each source-mutation transaction locks that row FOR UPDATE, increments its revision transactionally, writes the corresponding event with that revision, and holds the lock through commit. This serializes event revision order for that source scope and makes the revision value a meaningful committed watermark. The contention cost must be measured; current source publication already uses an exclusive workload lock at the process/repository level plus a document advisory lock, but those locks alone are not a durable cross-process event ordering contract.

An alternative is PostgreSQL logical decoding/WAL commit LSN as watermark, but that adds replication-slot, retention, operational and bootstrap complexity. Do not select it without proving the exact deployment supports and safely manages logical slots. NATS/NOTIFY may wake candidate consumers quickly, but PostgreSQL outbox remains the durable source of truth; notifications are hints only.

### 18.3 Candidate bootstrap without a long MVCC snapshot

A long REPEATABLE READ transaction over a million-document backfill can hold old row versions and interfere with vacuum. The candidate can instead use a start-watermark + replay design:
1. Register candidate generation G with immutable pipeline_fingerprint and capture the starting per-root source HWM vector H0.
2. Enumerate canonical source/document rows by bounded stable keyset pages and build G's derived projections / physical Qdrant collection. This scan may observe rows that change concurrently; it is not itself the final consistency proof.
3. After the base scan, read all source-journal events above H0 through a captured committed HWM H1. Coalesce to the latest event per document/path within each scope, then read the current canonical source row and apply the latest state idempotently; absent rows are tombstones. An update that committed during the scan is therefore either already visible in the base scan or replayed from the outbox. If another event commits during replay, its revision is above H1 and will be read in the next replay cycle.
4. Repeat replay until bounded source lag is within the promotion threshold. At promotion, close new source-writer admission briefly, drain all in-flight source mutation transactions, capture final HWM Hfinal, replay exactly through Hfinal and verify every per-root cursor equals Hfinal with no gap.
5. This establishes candidate parity with the canonical committed source projection. A separate complete filesystem reconciliation gate is still required for Stage 2 source freshness; the journal cannot detect a file edit that has not yet been scanned/published into canonical PostgreSQL.

The journal can coalesce intermediate updates by path when the candidate only needs the latest committed source state, but it cannot skip delete/recreate/path-root/policy transitions that alter identity. Candidate consumers must compare root incarnation, document identity and revision to avoid applying an old tombstone to a recreated path (ABA). Root relocation or path-policy version changes rotate the affected scope incarnation or emit a mandatory barrier event; they are not plain file updates.

### 18.4 Candidate event apply and acknowledgement transaction

Qdrant and PostgreSQL are not one ACID store. Candidate event apply therefore follows an explicit idempotent protocol:
1. Claim a bounded event/path batch for one candidate generation; record attempt/intent and exact target physical collection.
2. Read current source row/version; verify event/root/path identity and pipeline manifest. Compute candidate parser/chunks/vectors.
3. Stage Qdrant candidate points using deterministic generation-scoped point IDs and a durable marker bound to generation_id + physical collection + source/document identity.
4. Verify Qdrant operation completion and read-back/point-set identity.
5. In one PG transaction, upsert generation-scoped document/symbol/chunk projections, advance that generation's per-root source cursor only through the exact contiguous revision set applied, and settle the intent receipt.
6. On crash/unknown commit result, query candidate PG projection/cursor and Qdrant exact point ownership; replay is idempotent. If PG commit did not occur, prune only points not referenced by candidate PG; retain marker if cleanup proof is incomplete. If PG commit occurred but response was lost, detect the committed projection and cursor before retry.
7. Never advance the candidate cursor merely because the Qdrant RPC returned success. The candidate PG projection and cursor must be committed together after exact Qdrant verification.

If many journal events for one path are coalesced, the candidate cursor may only advance over a contiguous per-root revision range after the chosen latest canonical state for every affected path has been applied or proven superseded. The coalescing proof must ensure no path tombstone/restore, root incarnation change or policy barrier is skipped.

### 18.5 Explicit generation state machine

A candidate lifecycle should use durable states with conditional transitions:
- CREATING: immutable manifest persisted; candidate physical PG/Qdrant names reserved; no serving reads.
- BACKFILLING: snapshot/base scan active; bounded queue/cursors bound to generation_id + pipeline_fingerprint + H0.
- CATCHING_UP: transactional source journal replay; per-root cursor/HWM lag measured.
- VERIFYING: exact source inventory/PG/Qdrant point ownership parity, vector contract, ACL/scope, evidence isolation, semantic golden set, Resource Governor and SLO evidence.
- READY: all required same-manifest receipts committed; immutable candidate; exact per-root HWM recorded.
- PROMOTING: new source-write admission briefly closed; in-flight canonical source mutations drained; final journal tail applied through Hfinal; expected previous generation and registry revision captured.
- ACTIVE: one conditional PG transaction changes the canonical active-generation pointer from expected old generation to READY candidate and increments registry revision; after commit, new requests pin the new generation.
- RETIRED_READABLE: previous generation remains available for pinned requests and rollback/replay retention; not selected for new requests.
- RETIRABLE: no active read pins, no in-flight writer, rollback window expired or old generation has been freshly caught up to current HWM, no cleanup/replay obligation remains.
- DELETING / DELETED: guarded, idempotent cleanup of exactly the generation's PG rows, physical Qdrant collection, marker/cursor artifacts and model artifacts not shared by another generation.

Failure/uncertainty states are explicit:
- PAUSED: bounded resource pressure or operator pause; cursors and durable intents retained.
- FAILED: deterministic build/validation failure with candidate non-serving.
- QUARANTINED: identity, digest, scope, ACL, HWM gap or point ownership conflict; do not retry as transient infrastructure error.
- PROMOTION_UNKNOWN: client lost commit acknowledgement; re-read PG registry and transition receipt before any retry; never guess whether pointer switched.

All transitions are CAS against generation state, expected active generation and expected registry revision. A stale promoter or delayed worker cannot update a generation after it is FAILED/RETIRED or after its executor incarnation is fenced.

### 18.6 Rollback freshness and reader lifetime

Keeping old vectors is not enough for rollback if canonical sources changed after promotion. Two acceptable strategies require explicit choice:
A. During the rollback window, continue consuming committed source journal events into the old generation (bounded second-generation work and storage), so it stays current at Hfinal.
B. Before rollback, close source-write admission briefly, drain writers, replay the old generation from its own last HWM through current HWM, verify parity, then conditionally switch the PG active pointer back. This trades rollback duration for lower steady-state resources.

Rollback must restore a matching old model/tokenizer/preprocessor and old binary/schema compatibility as well as the old physical Qdrant/PG generation. Old generation artifacts must not be deleted while rollback remains promised.

Each request pins one immutable CodeIndexReadView. Reader pins need a bounded lifecycle and crash recovery: a durable request/read lease should bind generation_id, request_id, process/session incarnation, creation/expiry and renewal semantics. Expired pins must not be reclaimed solely from an unverified PID or cache TTL; either a supervisor/session liveness proof or a conservative maximum-request deadline + margin must show that no old request can still use the generation. The final GC guard requires zero live pins and no stale/unknown pins within the declared retention policy.

### 18.7 Promotion and observability invariants

- PostgreSQL registry is the only serving authority. A candidate may be physically ready in Qdrant while remaining non-serving.
- Promotion performs no collection-wide copy into the legacy canonical evidence tables. Readers use generation-scoped projection tables and the physical collection from CodeIndexReadView.
- Qdrant alias projection is secondary. If legacy processes still use the alias, promotion must either prove a mixed-version compatibility barrier or explicitly keep them on the old serving path until all readers switch. The new readers must not follow the alias after they pin the generation.
- Expose active/candidate/retired generation IDs and fingerprints, base/catch-up/final source HWM per root, replay lag, source coverage, PG↔Qdrant exact ownership parity, candidate/active vector counts, reader pins/age, cleanup debt, rollback freshness and Governor reserved/applied resource budgets. Unknown/missing metrics block READY rather than default to zero.
- Global promotion requires all required registered project/namespace roots to be either fully covered or explicitly dispositioned under the existing unavailable-root policy. A candidate cannot silently omit an inaccessible or missing registered root.

**Disposition:** the transactional outbox + per-scope commit-ordered HWM is the preferred source catch-up design to prototype on isolated fixtures because it avoids a long promotion pause and survives process restart. It is not yet a selected implementation: row-lock contention, transaction overhead, path ABA, deletion ordering, cross-scope root relocation and replay crash cases must be tested. The exclusive final full-reconciliation alternative remains the simpler fallback if the journal's cost is unacceptable. No schema/code implementation or runtime operation is authorized by this design note.



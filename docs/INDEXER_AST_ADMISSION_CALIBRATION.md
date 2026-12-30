# Indexer Tree-sitter AST admission calibration

**Status:** empirical safety profile; not a hard memory bound and not production-enforcement approval.  
**Parser:** vendored Tree-sitter 0.25.10.  
**Languages covered:** Rust, JSON, JavaScript, TypeScript, TSX and TOML.  
**Implementation:** `src/syntax.rs` (`estimate_tree_sitter_working_set_bytes`, `preflight_shape`) and `src/indexer.rs` (file permit and parser-progress admission).

## Purpose and fail-closed boundary

Before entering Tree-sitter, the indexer computes an allocation-free source-shape summary while holding the shared parser lock. The parser cache retains only one grammar, so the estimate distinguishes a warm parser (same language as the previous parse) from a cold/language-switch parser.

Source bytes are also admitted before allocation: the indexed-file path and Edge Cache repair path reserve `4 × observed_source_bytes + 64 KiB` from the same file permit using the metadata of the descriptor actually opened by the reader. The additional 64 KiB accounts for the reader's fixed stack buffer; the 4× term covers the owned source buffer's capacity and associated working copies. If the file grows while it is being read, the reservation is increased before the next `Vec` extension. A stale inventory/earlier metadata sample therefore cannot authorize an unreserved larger source buffer. A denied growth aborts that file read (it does not attempt lexical fallback without the source bytes); AST-only denial after a successful bounded read still uses lexical fallback. The unguarded `read_source_file`/`analyze_file` wrappers are test-only; production indexing must use the guarded reader and `analyze_file_from_bytes`.

When Resource Governor enforcement is active:

- A supported language and a source shape inside the calibrated envelope must reserve the preflight estimate before AST parsing begins.
- An unsupported language or unprofiled/out-of-envelope source shape is denied AST admission and uses the existing lexical fallback.
- If enforcement turns on after an observe-only preflight, the next `Parsing` checkpoint rejects an unprofiled shape before parser initialization; for a profiled shape, its preflight reservation is retained and must fit the newly enforced capacity.
- Parser-progress callbacks may increase the reservation based on observed memory, but cannot reduce it below the preflight reservation while parsing/projection remains active.
- A denied parser callback cancels AST work; the indexer still attempts lexical fallback under its source-relative reservation.

Observe-only mode records known preflight reservations in the logical ledger but does not deny AST work. This preserves accounting if the governor changes to enforced while a file is in flight.

## Current compiled-in model

The coefficients are versioned calibration constants tied to the vendored Tree-sitter version and this parser/indexer implementation. They are deliberately compiled in rather than runtime-tunable: changing them requires rerunning the profile and regression suites and updating this document.

| Admission state | Floor | Per lexical unit |
|---|---:|---:|
| Cold parser / grammar switch | 105,000,000 B | 1,100 B |
| Warm parser / same grammar | 4,194,304 B (4 MiB) | 350 B |

Estimate:

`max(state_floor, lexical_units × state_bytes_per_unit)`

The cold floor is above the largest isolated fresh-process observation (91,160,576 B). The warm floor is above the largest isolated warm-repeat observation (2,867,200 B). The warm per-unit coefficient is above the largest observed same-process large-Rust rate (28,717,056 B / 102,013 units, approximately 282 B/unit). These margins are empirical engineering headroom, not a statistical confidence interval or mathematical guarantee.

## Admitted source-shape envelope

All of the following must hold:

| Shape field | Maximum |
|---|---:|
| Lexical units | 165,007 |
| Identifier runs | 52,705 |
| Punctuation bytes | 120,006 |
| Lines | 14,401 |
| Maximum line bytes | 363,643 |
| Delimiter nesting depth | 5 |
| Unmatched closing delimiters | 0 |

The lexical preflight intentionally counts punctuation inside strings/comments as a conservative source-shape signal. It is not a parser and does not claim to predict exact AST node count.

## Fresh-process observations

Each case below was run in its own fresh Cargo test process; the same process then repeated the same case to measure a warm parse. `process_peak_delta` is the maximum of positive `/proc/self/status` VmRSS delta and VmHWM delta for that process interval.

| Fixture | Source bytes | Lexical units | First-pass peak delta | Warm-repeat peak delta |
|---|---:|---:|---:|---:|
| Rust AST/symbol corpus | 395,103 | 102,013 | 75,399,168 B | 1,126,400 B |
| JSON metadata corpus | 363,644 | 165,007 | 84,983,808 B | 2,867,200 B |
| JavaScript AST/symbol corpus | 379,980 | 114,800 | 81,276,928 B | 1,433,600 B |
| TypeScript AST/symbol corpus | 408,720 | 100,800 | 84,516,864 B | 1,425,408 B |
| TSX component corpus | 341,670 | 116,000 | 69,951,488 B | 2,633,728 B |
| TOML metadata corpus | 333,500 | 93,600 | 91,160,576 B | 1,114,112 B |
| Rust giant identifier | 363,644 | 1 | 46,985,216 B | 245,760 B |
| Rust giant comment | 363,644 | 3 | 46,612,480 B | 241,664 B |
| Rust giant string | 363,616 | 7 | 46,903,296 B | 245,760 B |
| Rust Unicode identifier | 363,644 | 3 | 48,488,448 B | 573,440 B |
| Rust whitespace-heavy line + declaration | 363,660 | 4 | 47,243,264 B | 184,320 B |

An additional same-process language-switch profile exercised Rust → JSON → JavaScript → TypeScript → TSX → TOML → Rust, with a warm repeat after each parse. It exposed a warm Rust underestimation after a small prior Rust parse: the 395,103-byte Rust AST corpus grew RSS by 28,717,056 B. The current 350 B/unit estimate gives approximately 35.7 MB for that 102,013-unit shape.

A separate three-cycle grammar-retention profile exercised Rust → JSON → JavaScript → TypeScript → TSX → TOML three times in one process. The first cycle increased retained RSS by 62,672,896 B (parser/grammar initialization and retained cache); the second added 45,056 B; the third added 4,096 B. This did not show a continuing per-cycle memory leak in this fixture sequence. It does show that a warm process can retain a substantial multi-grammar high-water footprint even though the shared parser holds only one active grammar at a time; the per-file permit and process RSS sample must account for that retained cache.

## Runtime measurement and cancellation limitations

- Tree-sitter 0.25.10 checks the progress callback every 100 parser operations. This bounds callback frequency in operations, not bytes or elapsed time; one expensive parser operation can allocate substantially between checks.
- `/proc/self/status` VmHWM is a process-lifetime high-water mark. If an earlier operation already established a higher peak, a later transient allocation that is freed before sampling can be invisible; RSS only reports what remains resident at the sample. Therefore post-hoc RSS/VmHWM deltas are reconciliation signals, not a hard cap. Preflight reservation is the primary admission protection.
- The DevSpace alias cgroup is shared and has no `memory.max` limit. Its aggregate `memory.current`/`memory.peak` values are not attributable to an individual indexer parse and are not used as per-case calibration evidence. Do not reset the shared peak or move the active DevSpace process to manufacture a measurement.
- The fixtures are generated and adversarial shape probes, not a representative sample of every real repository. More languages, source distributions and larger corpora require new calibration before admission is widened.

## Verification and operational boundary

The fixed local pure-unit allowlist includes estimator boundaries, out-of-envelope fallback, observe-only reservation tracking, observe-only→enforced transition, proof that the preflight reservation cannot shrink during parser/projection work, post-analysis release of unused headroom after measured-peak reconciliation, real parser-progress cancellation, unprofiled-shape race cancellation, AST-projection cancellation when capacity falls below the retained preflight reservation, and existing Edge Cache/retrieval/maintenance/memory-policy regressions. Profile tests are explicitly ignored/manual and must be invoked separately for calibration.

Latest validated commands for this slice:

- `rustfmt --edition 2024 --check src/indexer.rs src/syntax.rs src/maintenance.rs`
- `bash -n scripts/test_local_indexer_unit.sh`
- `git diff --check`
- `cargo check --offline --locked --bin amai`
- `bash scripts/test_local_indexer_unit.sh`
- `bash scripts/maintainability_gate.sh --json`

The runtime governor remains `enforcement_enabled=false` in the live release. No production service restart, DB/Qdrant mutation, cgroup/systemd change or deployment was performed for this calibration work. Do not enable enforcement or deploy based solely on these measurements; a separate operational proof and acceptance review are required.

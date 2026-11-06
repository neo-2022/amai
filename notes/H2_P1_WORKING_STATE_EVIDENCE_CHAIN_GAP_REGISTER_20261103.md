# H2 / P1 — working-state evidence-chain gap register

- Parent: `AMAI-20261023-09b6f62f` (L1; remains `IN_PROGRESS`)
- Owner: `assistant_d2579d332914eb00b1a258cba9858445`
- Date: 2026-11-03
- Disposition: document-only integration map of five already reviewed/STOP-only artifacts. This note is not a source audit, implementation plan, gate closeout, or authority grant.
- Output scope: this new note only. No prior note, matrix, crossbrief, or source file was changed.

## 1. Evidence inventory and provenance

Only the five input artifacts below were read for this map. Their pre-write line counts, byte counts, and SHA-256 values matched the corrected architect input contract exactly.

| # | Input artifact and root | Exact identity | Review class | Bounded subject and what it supports |
|---:|---|---|---|---|
| 1 | Workbench: `/home/art/amai-workbench/notes/H2_ODD05_SELECT_RELEVANT_EVENTS_HELPER_AUDIT_20261103.md` | 85 lines / 8,363 bytes; SHA-256 `5ff8ac76d09fb91ac7df30991594225f1e09b1f8e265ddb50002cbecdede0176` | DOCUMENT PASS | `src/working_state.rs::select_relevant_events`, lines 5128–5211. Supports the function-local project/namespace equality filters, exact-scope precedence over shared/missing/empty scope, and the use of the first scoped element's session ID. It also records that this function performs no sort or timestamp ranking and inherits input order. |
| 2 | Product: `/home/art/agent-memory-index/notes/H2_ODD05_META_CONTINUITY_CLASSIFIER_AUDIT_20261103.md` | 82 lines / 6,532 bytes; SHA-256 `05d7e23c678d84b83e999ef2ae5aa5f9c576876889ed49b18e5ad9c6695dd206` | DOCUMENT PASS | `src/working_state.rs::is_meta_continuity_event`, lines 5105–5126. Supports only the exact local event-kind guard and the eight literal lowercased substring predicates over `headline`, `next_step_hint`, and `summary`. |
| 3 | Workbench: `/home/art/amai-workbench/notes/H2_ODD05_SKILL_CARD_LOCAL_TIMESTAMP_HELPER_AUDIT_20261102.md` | 60 lines / 3,527 bytes; SHA-256 `da95edc7982fef979789b65634b1405aff329a41e6b369b356d20425a1257da8` | DOCUMENT PASS | `src/postgres/postgres_skills.rs::maybe_rfc3339_utc`, lines 270–272. Supports only the visible signature `-> Option<String>` and direct indexed retrieval `row.get::<_, Option<String>>(idx)`. It does not establish parsing, decoding, timestamp validity, or consumer behavior. |
| 4 | Workbench: `/home/art/amai-workbench/notes/H2_ODD05_TIMESTAMP_HELPER_AUDIT_20261102.md` | 32 lines / 2,247 bytes; SHA-256 `25c5a3da3613838af139e82051d0a396c94ff6486801d15a62710071807f468d` | STOP-only DOCUMENT PASS | Duplicate-definition discovery only: same-named definition candidates were located in `postgres_skills.rs` and `postgres_project_support.rs`. No helper body, callsite, caller selection, or timestamp semantics were established by this STOP note. |
| 5 | Product: `/home/art/agent-memory-index/notes/H2_ODD05_WORKING_STATE_SCOPED_SNAPSHOT_QUERY_STOP_AUDIT_20261103.md` | 63 lines / 3,428 bytes; SHA-256 `b5f0e2852ff8fe1eb235d9d7984dbfb7b9c9dd8db9bba72111c802a50581559e` | STOP-only DOCUMENT PASS | Attempted bounded scope: `src/postgres/postgres_observability.rs::list_observability_snapshots_by_kind_for_scope_index_only`. The accepted note is a STOP disclosure only. Query body findings are NONE; filter, ordering, cap, result-shape, and query semantics remain NOT REVIEWED / UNKNOWN. |

### Explicitly excluded artifacts and governance references

- The row-mapper audit remains **UNREVIEWED / EXCLUDED**. Its body was not opened or used as an input. No field mapping, conversion, decode, or linkage is inferred through it.
- The historical P1 acceptance-matrix identity is mentioned only as a prior governance-record reference: 207 lines / 41,161 bytes / SHA-256 `523d8ee4364e21f36d1135e534d85f733415f4c98905a3b5053f132c5683f5c3` (prior architect review record `4161ef9b-0d19-4874-916a-1c4e4fa34f19`). That matrix was not opened or used as a content input for this map. A different workbench alias is not treated as the same accepted revision.
- No other notes, source files, callsites, schemas, tests, fixtures, or consumers were inspected.

## 2. Evidence-chain map and boundaries

```text
(A) PostgreSQL scoped snapshot-list attempt
    STOP-only; query body findings NONE; order/filter/cap/result semantics UNKNOWN
             - - - - - - - - - - - - - - - - - - - - - - - - >
             candidate upstream input to selector; concrete producer linkage
             and the meaning/order of the supplied vector are not established

(B) select_relevant_events
    exact project + namespace filtering
    exact agent-scope wins; shared/missing/empty is fallback
    session key comes from scoped[0]; no local sort or timestamp ranking
             |
             | local predicate use
             v
(C) is_meta_continuity_event
    exact event_kind == "continuity_handoff" guard
    AND one of eight literal lowercase substring predicates
    local text classifier only; not authenticity/validity proof


(D) postgres_skills.rs::maybe_rfc3339_utc
    separate bounded local helper:
    row.get::<_, Option<String>>(idx)
    No established edge to (A), (B), (C), or the row mapper.

(E) Row mapper
    UNREVIEWED / EXCLUDED; not opened, not mapped, not bridged.

Downstream consumer, runtime state, persistence provenance and authorization:
UNKNOWN / NOT ESTABLISHED by these five artifacts.
```

The dashed A→B relationship is a candidate architectural dependency, not a proven end-to-end data lineage. The selector audit establishes that the function consumes a vector and preserves/uses its input order; the STOP-only query note establishes no semantics for the attempted database list function. Therefore this map does **not** establish that the attempted query produces the vector passed to this selector, nor what ordering the vector represents.

The B→C edge is limited to the selector's local use of the meta-continuity predicate. The classifier's accepted audit establishes only that predicate's body. It does not prove that a handoff is genuine, valid, authorized, current, or trustworthy.

D is shown separately because the timestamp-helper audit is for a skill-card module. No reviewed artifact connects that helper to the working-state snapshot list, selector, classifier, row mapper, or consumer. The duplicate-definition STOP artifact does not resolve which same-named definition any caller uses.

E is deliberately disconnected. The excluded row-mapper artifact cannot be used to infer a source field, output field, mapping, conversion, or continuity of provenance.

## 3. Dependency matrix

### FACT — directly supported by the accepted bounded artifacts

| ID | Fact | Evidence boundary |
|---|---|---|
| F1 | The selector filters candidate records by exact project-code and namespace-code string equality. | `select_relevant_events`, lines 5128–5211, as recorded in input 1. |
| F2 | Within the remaining records, exact requested agent scope has precedence; shared, missing/non-string, or empty scope is considered only when no exact-scope record exists. | Same function-local scope logic, input 1. |
| F3 | The selector derives its session key from `scoped[0]`; this function body does not sort or rank by timestamp. | Same function-local behavior, input 1. |
| F4 | The meta-continuity function first requires exact `event_kind == "continuity_handoff"`, then evaluates eight literal substring predicates against lowercased text fields. | `is_meta_continuity_event`, lines 5105–5126, input 2. |
| F5 | The local skill-card helper directly requests `Option<String>` from indexed `Row::get`. | `maybe_rfc3339_utc`, lines 270–272, input 3. |
| F6 | The scoped snapshot-list audit ended as STOP-only and records no query-body semantics. | Input 5; STOP-only review boundary. |
| F7 | The duplicate timestamp-helper note establishes duplicate-definition discovery only, not selected implementation behavior. | Input 4; STOP-only review boundary. |

### DERIVED — narrow consequences of those facts

| ID | Derivation | Limit |
|---|---|---|
| D1 | The selector's choice of session is dependent on the input vector's current order because it reads the first scoped record. | It does not establish that first means newest. |
| D2 | The selector cannot independently establish recency through sorting or timestamp comparison in the inspected body. | The ordering may be determined elsewhere; that upstream behavior is not established here. |
| D3 | The classifier is a local text-pattern predicate, not semantic verification of continuity. | Matching text does not authenticate an event or prove a successful handoff. |
| D4 | The timestamp helper's visible body performs typed indexed retrieval without an explicit parse/normalize step in that body. | This does not establish behavior inside `Row::get`, the driver, or another layer. |
| D5 | The timestamp helper and selector/classifier evidence cannot be joined into a single data path from these inputs. | No callsite, row-mapper, or consumer link is established. |

### UNKNOWN — not proven by this evidence set

| ID | Unknown |
|---|---|
| U1 | Whether the attempted PostgreSQL list function actually feeds the selector; its query composition, SQL inputs, predicates, filters, sort order, cap/limit, and returned-record shape. |
| U2 | Whether the vector reaching the selector is newest-first, oldest-first, stable, deterministic, or otherwise ordered. |
| U3 | Whether database ACL/RLS, grants, principal identity, tenant/project/namespace authorization, or agent-scope authorization restrict access as intended. |
| U4 | Whether records are fresh, current, revision-compatible, unexpired, or valid when selected. |
| U5 | How `Row::get` decodes database values; SQL NULL handling; driver/type mapping; decode errors; and timestamp representation. |
| U6 | Which row mapper consumes the timestamp helper, what fields it maps, or whether its output preserves source identity and provenance. |
| U7 | Whether the timestamp helper definition in `postgres_skills.rs` or the other same-named definition is used by any particular caller. |
| U8 | What downstream consumers do with selected records, continuity-classifier results, missing timestamps, or empty/fallback selections. |
| U9 | Runtime, fixture, integration, concurrency, and deployed-environment behavior or coverage. |
| U10 | Any continuous provenance chain from database row → snapshot list → selector → classifier/timestamp helper → row mapper → consumer. |

No claim is made that `scoped[0]` is the newest record, that a continuity handoff is genuine/valid, that timestamps are valid/current, or that provenance is continuous across these components.

## 4. Gap register and minimum future evidence

The entries below identify proof boundaries only. They do **not** assign work, authorize source reads, grant database access, or approve tests. Any future evidence collection requires a separate exact architect-approved scope.

| Gap | Why it matters | Smallest evidence that would be needed if later authorized |
|---|---|---|
| ACL / RLS / principal / scope authorization | Project, namespace, and agent-scope string comparisons in a selector are not proof of access control or principal authorization. | An explicitly scoped authoritative policy/grant/RLS review tied to the actual caller principal and the selected data path. |
| Snapshot-list SQL input, filters, order, cap | The meaning of `scoped[0]` depends on upstream vector production; current query audit is STOP-only. | A new architect-authorized, exact-boundary review of the canonical list implementation and any directly delegated query builder, with no assumed runtime result. |
| Input-vector ordering and determinism | First-element session selection can change when upstream order changes. | Proof of the actual producer's ordering contract and deterministic tie-breaking, followed by separately authorized runtime evidence if required. |
| Freshness / revision / currentness | Neither selector nor local classifier proves that a selected event is current, non-stale, or revision-compatible. | Explicitly authorized evidence for the freshness/revision contract and the exact enforcement point(s). |
| `Row::get` / NULL / driver decode semantics | `Option<String>` is only the requested Rust type; database NULL and decode semantics are outside the audited helper body. | A narrowly scoped authoritative driver/type/decode contract, including NULL and error behavior for the relevant column type. |
| Row mapping | The mapper is UNREVIEWED / EXCLUDED; no source-to-output field correspondence is established. | A new specific architect authorization naming the exact mapper and permitted body range; this map does not grant it. |
| Duplicate timestamp-helper selection | Two same-named definition candidates were found; no callsite was inspected to determine which one is used. | A future exact caller/definition disambiguation instruction and the minimum permitted callsite evidence. |
| Consumer behavior | The consequences of selection, classifier output, missing timestamps, or fallback records are not covered. | A separately authorized exact consumer boundary and its input/output contract. |
| Runtime / fixture / integration / concurrency coverage | Static local bodies do not demonstrate deployed ordering, concurrent refresh behavior, data validity, or end-to-end behavior. | A later, explicit authorization defining the permitted fixture/runtime surface and acceptance criteria; none is authorized by this map. |
| End-to-end provenance | No reviewed evidence joins database identity, selector input, classifier fields, timestamp retrieval, row mapping, and consumer output. | A future architect-defined evidence chain with stable record identity across each boundary; no such chain is asserted here. |

## 5. STOP and authority boundary

- The scoped snapshot-list attempt remains **STOP-only**. Query-body findings are **NONE**; query/filter/order/cap/result semantics are **NOT REVIEWED / UNKNOWN**.
- All out-of-bound spill content from that attempt remains excluded: it is not read, reproduced, described, paraphrased, or analyzed in this map.
- The row mapper remains **UNREVIEWED / EXCLUDED** and supplies no content evidence or field linkage.
- The prior accepted P1 matrix and crossbrief remain unchanged and were not opened for this map. The historical matrix identity above is governance-record metadata only.
- Parent P1 remains `IN_PROGRESS`. ODD01–08, ODD05/G12 remain **OPEN / NOT AUTHORIZED / NOT RUN**. D7 and T0–T3 remain **OPEN / NOT AUTHORIZED / NOT RUN**. Option A/B remains **OPEN / NOT DECIDED**.
- `truth_claim=false`; `authoritative=false`; graph is **shadow-only**; ExecCtl is the **sole authority**.
- This document does not close a gate, make a product/owner decision, authorize implementation, authorize further source reads, authorize SQL/DB access, or authorize tests, fixtures, build, proof, benchmark, CLI, runtime, service, or network activity.

## 6. Creation and verification record

- Corrected architect input contract: `639879b5-89e9-4633-ab37-b031a6b4b0c5`.
- All five permitted inputs passed exact pre-write line-count / byte-count / SHA-256 verification.
- Output target was confirmed absent before writing.
- Pre-write lock census showed no active lease on this new output target.
- Exactly one WRITE lease was acquired for this output note; no source or input-note lease was acquired.
- Full output readback completed: 144 lines / 15,586 bytes; SHA-256 `9b6d17329d966dc500bd148bade3a2329249088741a521d7ee63b4635edeb559` before this verification-record update. Final post-update identity is recorded in the delivery checkpoint after the final readback and size/hash check.
- Output WRITE lease is released only after the final readback and size/hash check; post-release lock census is recorded in the delivery checkpoint.

# H1: аудит безопасности PostgreSQL memory-read admission path

**Task:** `AMAI-20261117-ee1dd942`  
**Роль:** H1 — Security / Privacy / Tenant Isolation  
**Дата:** 2026-11-17  
**Результат:** READ-ONLY STATIC AUDIT; no runtime, database, test, build, or implementation evidence.  
**Нормативный статус:** отчёт не является technical acceptance, approval, freeze или разрешением на реализацию.

## 1. Итог

В разрешённом контуре обнаружены сильные статические admission-предикаты для memory cards и raw memory items: активный principal, workspace/project/namespace binding, scope/sensitivity, owner/team, активность role/team grants, cross-project relation для raw items, import packet, truth/temporal и quarantine/trust fences. Поиск карточек, raw evidence, temporal stats и temporal diagnostics в production-facing функциях используют соответствующие общие SQL admission predicates до выдачи payload, подсчёта или LIMIT.

При этом аудит выявил:

1. **P1 — доверенное происхождение principal не доказано внутри разрешённого контура.** Публичные `*_as_agent`/raw-evidence API принимают `principal_code: &str`; локально подтверждается только непустое значение и SQL-проверка существующего активного агента в workspace. Вызов `configured_memory_principal_code()`, registry validation и `ensure_mcp_memory_principal()` перед каждым read не доказан: call sites запрещено читать. Это не доказанный exploit, а критическая неизвестная trust boundary.
2. **P2 — карточный cross-project admission ослаблен при отсутствующем source project.** Для `cross_project_linked` карточек условие явно пропускает relation check при `source_project_code IS NULL`; raw-item predicate, напротив, требует ненулевой source project code. При действующем `can_read` grant карточная запись без source lineage может пройти без подтверждённой project relation.
3. **P2 — latest/current retrieval не проверяет valid-time относительно текущего времени.** В card и item predicates valid-time проверяется только при переданном `at_epoch_ms`; при `NULL` запись допускается по truth/status/consolidation состоянию, даже если её valid-from ещё в будущем или valid-to уже прошёл.
4. **P2 — disputed card verification state не исключается admission predicate.** Для карточек явно запрещён только `quarantined`; `disputed` и другие не-verified состояния не отсекаются этим predicate. Raw-item predicate отдельно запрещает `trust_state IN ('quarantined','disputed')`. Это различие требует явного нормативного решения о допустимости выдачи disputed cards.
5. **P2 — temporal stats/diagnostics не могут корректно показывать часть current-truth exclusions.** Их `matched` CTE уже применяет admission predicate, который при `at_epoch_ms IS NULL` удаляет не-current/не-active карточки и superseded/retracted/pruned/compacted items до расчёта exclusion counters. Вследствие этого соответствующие счётчики/диагностика не видят исключённые строки; item stats также не считают pruned/compacted в отдельной категории.
6. **P3 — nullable-principal bypass присутствует только в тестовой карточной обёртке.** Общие private inner functions используют `principal_code: Option<&str>` и SQL `request.principal_code IS NULL OR admission`, однако единственная видимая обёртка, передающая `None`, помечена `#[cfg(test)]`. Production-facing card wrappers передают `Some(principal_code)`; raw-item функции используют обязательный `&str`. В разрешённом файле production nullable bypass не подтверждён.

## 2. Evidence boundary и exact pins

Использованы только четыре разрешённых source inputs и один разрешённый background note. Все файлы прочитаны последовательно до EOF. PRE и POST SHA-256, line/byte count, mode и inode совпали с TaskCtl pins. **DRIFT не обнаружен.**

| Input | SHA-256 | Lines / bytes | Mode / inode |
|---|---|---:|---|
| `src/postgres/postgres_memory_access.rs` | `4b7d544582cb94a4bb0eb55af1ab98cf87b23bbeedd12799f399092f0df55e32` | 1465 / 65895 | 0664 / 110369156 |
| `src/postgres/postgres_search_runtime.rs` | `758e510b918185149aad06a22b7768fe8d49e6557c081043083704f81383957c` | 1966 / 74104 | 0664 / 110369119 |
| `src/postgres/postgres_memory_access_tests.rs` | `48c5c533d25588d5f00428b7417edea6da342ed540030af8fcd9cb00b37fdebd` | 1981 / 75559 | 0664 / 110369204 |
| `config/client_targets.toml` | `a6486e22723d9a5a774e9b19494dd96a35b3527bdb815cf6e72f2700fbcc6291` | 228 / 6445 | 0664 / 109840033 |
| `architecture-renewal/31_GRAPH_CORE_RUNTIME_AS_BUILT_AUDIT_20261117.md` | `a3898006104b0892ebaa98ae3d94d6991dec156f8e0e3e8feda2b46f9f52cd36` | 133 / 14975 | 0600 / 113123602 |

Source totals: 5,640 lines / 222,003 bytes. Background note: 133 lines / 14,975 bytes. The background note was read as context, not treated as an authoritative security contract.

## 3. Principal origin, registry and workspace binding

### 3.1 Confirmed controls

- `configured_memory_principal_code()` reads `AMAI_AGENT_CODE` from process environment, validates canonical lowercase ASCII letters/digits/underscore/hyphen and length 1–128, and fails when unset or malformed: `postgres_memory_access.rs:7-37`.
- `registered_mcp_display_name()` checks the principal against `[clients]` in `config/client_targets.toml`; configured `agent_code` is used, with a deterministic client-key fallback: `postgres_memory_access.rs:40-78`. The TOML registry explicitly defines the MCP clients and their agent codes; CLI principal is separately declared under `[memory_principals]`: `client_targets.toml:1-228`.
- `ensure_mcp_memory_principal_with_mode()` validates format and registry membership before provisioning; strict mode calls `require_existing_mcp_memory_principal()`: `postgres_memory_access.rs:110-150`.
- Existing-only mode requires an active default workspace, a registered principal row, active status and exact default-workspace binding; it does not provision a missing row: `postgres_memory_access.rs:153-193`.
- Legacy mode can provision a missing *registered* principal into the active default workspace, then rereads and verifies active status and workspace: `postgres_memory_access.rs:218-300`. It does not create arbitrary unregistered principal codes because registry validation precedes provisioning.
- `AMAI_MCP_REQUIRE_EXISTING_PRINCIPAL` accepts only exact `1`, `0`, or absent/empty; absent defaults to legacy provisioning mode: `postgres_memory_access.rs:110-127`.
- `memory_principal_matches_project_workspace()` requires active caller, active project and equality of caller/project workspace: `postgres_memory_access.rs:82-107`.
- The shared card predicate independently requires a matching active `ami.agents` row and caller workspace equal to project workspace; project, namespace and namespace→project relationships are bound in the same predicate: `postgres_memory_access.rs:350-368`.
- The raw-item predicate applies the same active caller/workspace/project/namespace binding: `postgres_memory_access.rs:670-700`.

### 3.2 Critical unresolved trust boundary — P1

The public read entrypoints accept principal identity as a plain string:

- `search_memory_cards_for_namespace_as_agent(..., principal_code: &str)`: `postgres_search_runtime.rs:522-545`;
- `memory_card_search_temporal_stats_for_namespace_as_agent(..., principal_code: &str)`: `postgres_search_runtime.rs:759-779`;
- `memory_card_temporal_exclusion_diagnostics_for_namespace_as_agent(..., principal_code: &str)`: `postgres_search_runtime.rs:914-936`;
- `search_raw_evidence_for_namespace(..., principal_code: &str)`: `postgres_search_runtime.rs:1085-1110`;
- raw-evidence stats and diagnostics likewise accept `&str`: `postgres_search_runtime.rs:1281-1304`, `1418-1445`.

These functions reject empty strings but do not themselves derive the principal from `AMAI_AGENT_CODE`, verify registry membership, or call `ensure_mcp_memory_principal()`. SQL then authorizes whichever active agent row matches the supplied code in the same workspace. The allowed files do not establish whether upstream callers can influence this string or whether all call sites source it exclusively from a trusted launcher configuration.

**Impact:** if an untrusted request can select another active principal code in the same workspace, owner/team/private visibility and sensitivity clearance are evaluated as that principal. SQL workspace binding prevents cross-workspace substitution, but it does not prove same-workspace principal authenticity.

**Invariant:** the read principal must be a server-derived, authenticated principal, not a caller-selectable identifier; registry and active-row binding must be enforced before every read lane.

**Smallest closure:** replace raw string trust with a non-forgeable server-side principal context (or one canonical wrapper that derives the configured principal, validates registry/existing-only policy, and passes only that value into every read/stat/diagnostic entrypoint). Do not rely on uninspected call-site convention.

**DESIGN-ONLY negative oracle:** provide a request attempting to select another active same-workspace principal code; every card/raw-evidence/stat/diagnostic lane must reject it before evaluating owner/team/sensitivity policy. A server-derived legitimate principal must continue to work. No oracle was run.

## 4. Card and raw-item admission semantics

### 4.1 Memory cards

`MEMORY_CARD_POLICY_LATERAL_SQL` resolves top-level, recorded Stage-2 and source-policy visibility/sensitivity, owner IDs/codes, team IDs/codes, source project and import packet: `postgres_memory_access.rs:296-348`.

`MEMORY_CARD_READ_ADMISSION_PREDICATE` requires:

- active principal in same workspace; exact project and namespace; active project; namespace belonging to project: lines 350-368;
- current active truth for non-historical reads; historical reads with explicit `at_epoch_ms` bypass that current-state restriction: lines 365-367;
- non-quarantined verification state and explicit `scope_allowed = true`: lines 368-369;
- recognized visibility and sensitivity classes, consistent top-level/recorded policy fields, no source-sensitivity downgrade and source-visibility narrowing: lines 370-430;
- project visibility compatibility: lines 438-451;
- owner identity for `agent_private`; active team and team/owner binding for `team_shared`: lines 452-510;
- source-project relation for cross-project linked scope only when a source project code is present: lines 511-526;
- import packet identity/target/source binding and status checks: lines 527-555;
- sensitivity clearance for confidential/restricted/secret and explicit `can_read` grant for cross-project/global/imported scopes: lines 556-608.

Role/team-bound policy rows must match the caller's role/team and those referenced role/team rows must remain active. The selected row is ordered by project specificity, number of team/role bindings, precedence and creation time before `LIMIT 1`: `postgres_memory_access.rs:576-607`.

### 4.2 Raw memory items / raw evidence

`MEMORY_ITEM_POLICY_LATERAL_SQL` derives visibility/sensitivity from the item row and metadata, includes source policy, owner/team, source project and import packet: `postgres_memory_access.rs:614-668`.

`MEMORY_ITEM_READ_ADMISSION_PREDICATE` requires:

- active principal/workspace/project/namespace binding and recognized item kind: lines 670-700;
- recognized scope/sensitivity, consistency of metadata projections, no source-sensitivity downgrade and source-policy scope narrowing: lines 701-760;
- derived `extract/summary/merge` items require `scope_allowed = true`; explicit false is rejected for every item: lines 716-723;
- owner/team and active team membership for private/team scopes: lines 761-835;
- for `cross_project_linked`, non-null `source_project_code` and either same-project origin or an active, approved relation with supported access mode: lines 836-866;
- import packet identity, target/source binding and `verified` or `borrowed_unverified` status: lines 867-902;
- sensitivity clearance, current truth/consolidation fences for non-historical reads, quarantine/disputed trust rejection and explicit role/team-aware `can_read` for cross-project/global/imported scopes: lines 903-959.

Raw evidence content is selected only after `__ITEM_ADMISSION__` is expanded to the shared item predicate; the predicate precedes provenance/content matching, ranking and `LIMIT`: `postgres_search_runtime.rs:1085-1260`.

### 4.3 Cross-project lineage divergence — P2

Card predicate:

`memory_policy.visibility_scope <> 'cross_project_linked' OR memory_policy.source_project_code IS NULL OR memory_policy.source_project_code = p.code OR EXISTS(active approved relation)`

Anchor: `postgres_memory_access.rs:511-526`.

Raw-item predicate:

`item_policy.visibility_scope <> 'cross_project_linked' OR (item_policy.source_project_code IS NOT NULL AND (item_policy.source_project_code = p.code OR EXISTS(active approved relation)))`

Anchor: `postgres_memory_access.rs:836-866`.

The card branch explicitly treats missing source-project provenance as sufficient to skip relation validation; the item branch fails closed. A separate role/team-aware `can_read` policy remains required for the card, so this is not an unconditional public read, but a broad or matching grant can authorize a cross-project card whose source lineage/relation cannot be established.

**Impact:** inconsistent cross-project trust boundary and potential acceptance of unlinked/unknown-origin card data.

**Invariant:** every `cross_project_linked` object must have a verifiable source project and an active, approved relation (unless the object is explicitly reclassified as local under a separately defined scope).

**Smallest closure:** make card admission require non-null source project and the same active/approved relation predicate used for raw items; define any legitimate same-project exception explicitly and consistently.

**DESIGN-ONLY negative oracle:** a cross-project card with missing source project, unknown source project, inactive relation, approval-required relation or unsupported access mode must be denied even when a broad `can_read` grant exists; exact source plus active approved relation and matching grant must pass. Not run.

## 5. Temporal, truth, verification and quarantine fences

### 5.1 Latest/current read does not enforce valid-time — P2

Both card and item predicates use the pattern:

`request.at_epoch_ms IS NOT NULL OR (current-state predicates)`

Card anchor: `postgres_memory_access.rs:365-367`.  
Item anchor: `postgres_memory_access.rs:904-909`.

The search SQL applies `valid_from_epoch_ms <= at_epoch_ms` and `valid_to_epoch_ms >= at_epoch_ms` only when the optional historical timestamp is non-null:

- card search: `postgres_search_runtime.rs:620-628`;
- card temporal stats: `postgres_search_runtime.rs:846-856`;
- card temporal diagnostics: `postgres_search_runtime.rs:970-979`;
- raw evidence search: `postgres_search_runtime.rs:1194-1202`;
- raw evidence temporal stats: `postgres_search_runtime.rs:1360-1369`;
- raw evidence temporal diagnostics: `postgres_search_runtime.rs:1492-1501`.

When `at_epoch_ms = NULL`, these valid-time predicates are skipped. A row can therefore remain eligible for “latest/current” retrieval if its truth/status/consolidation state says current, even if its valid-from lies in the future or valid-to is in the past. The allowed files do not establish that another database constraint or write path prevents such combinations.

**Impact:** stale or not-yet-effective content may be surfaced as current; this is a truth/currentness and privacy-policy enforcement gap, not proof of a live exploit.

**Invariant:** current reads must use a defined authoritative current-time cut and enforce the valid interval at that cut; historical reads must use the explicit requested cut.

**Smallest closure:** bind one trusted current-time value into the request and apply the same inclusive/exclusive interval semantics to all current card/raw-item read, stats and diagnostic lanes.

**DESIGN-ONLY negative oracle:** current read denies a current-state row with future valid-from or expired valid-to; accepts a row whose interval contains the current cut; historical read accepts only rows whose interval contains the supplied historical cut. Not run.

### 5.2 Disputed cards remain eligible — P2

Card admission checks only:

`mc.verification_state <> 'quarantined'`

Anchor: `postgres_memory_access.rs:368`.

No additional `verification_state = 'verified'` or disputed-state exclusion appears in the shared card predicate. In contrast, raw-item admission explicitly rejects:

`mi.verification_state <> 'quarantined' AND mi.trust_state NOT IN ('quarantined', 'disputed')`

Anchor: `postgres_memory_access.rs:911-913`.

Thus a card with `verification_state='disputed'` (or other non-quarantined non-verified value) can satisfy this specific trust fence if the other admission conditions pass. The source does not define whether disputed cards are intentionally recallable with an uncertainty label or must be excluded.

**Impact:** disputed memory can be returned through the ordinary card recall path without this predicate requiring an explicit trust-state disclosure/abstention.

**Invariant:** every admitted card trust/verification state must be explicitly classified as recallable, recallable-with-warning, or denied; quarantine and dispute semantics must be consistent across card and raw-item lanes.

**Smallest closure:** encode the approved card verification-state allow/deny set in the shared predicate and add parity tests for disputed/quarantined/raw/proposed states; if disputed is intentionally recallable, enforce a visible trust label downstream.

**DESIGN-ONLY negative oracle:** disputed card is denied or returned only with the contractually required explicit dispute marker; quarantined card is always denied; verified card passes when all other gates pass. Not run.

## 6. Temporal statistics and diagnostic prefilters — P2

The card stats and diagnostics inner queries build `matched` by applying the full `MEMORY_CARD_READ_ADMISSION_PREDICATE` before calculating temporal/truth exclusions:

- stats: `postgres_search_runtime.rs:800-809`, counters at `870-885`;
- diagnostics: `postgres_search_runtime.rs:978-987`, exclusion reason at `945-960`.

For `at_epoch_ms IS NULL`, the admission predicate already requires `mc.status='active' AND mc.truth_state='current'` (`postgres_memory_access.rs:365-367`). The later `excluded_by_current_truth_state` counter tests for non-current truth/status in the already-filtered set, so those rows cannot reach that counter. The diagnostics CASE for `excluded_by_latest_truth_window` is similarly unreachable for those rows. The query is privacy-safe in that denied rows are not returned, but the exclusion counts/diagnostics do not report those exclusions as their names imply.

Raw-item stats and diagnostics have the same prefilter shape:

- raw stats: `postgres_search_runtime.rs:1320-1329`, counter at `1375-1390`;
- raw diagnostics: `postgres_search_runtime.rs:1458-1467`, reason projection at `1428-1444`.

The item admission predicate for latest reads already removes superseded/retracted and pruned/compacted items (`postgres_memory_access.rs:904-909`). The later `excluded_by_current_truth_state` counter only counts superseded/retracted and does not include pruned/compacted; all such rows have already been removed from `matched`.

**Impact:** incorrect or permanently zero current-truth exclusion diagnostics; operators cannot use these values as a faithful explanation of why otherwise matching records were excluded. Do not interpret these counters as a complete policy-denial ledger.

**Invariant:** stats/diagnostic paths must distinguish (a) authorized prefilter matches, (b) temporal/truth exclusions, and (c) policy-denied records without exposing denied identities or counts to unauthorized callers.

**Smallest closure:** compute the exclusion reason from an authorized-but-not-yet-temporally-filtered relation, or define counters strictly over already-admitted rows and rename/remove unreachable categories. Keep policy-denied rows outside user-visible diagnostics.

**DESIGN-ONLY negative oracle:** with authorized fixtures for current, superseded, retracted, future, expired, pruned and compacted states, stats and diagnostics produce the documented category counts while returning no policy-denied card/item IDs or titles. Not run.

## 7. Nullable principal and fallback paths

The card search, card stats and card diagnostics private inner functions accept `Option<&str>` and use:

`request.principal_code IS NULL OR {admission}`

Anchors: `postgres_search_runtime.rs:554-600`, `787-808`, `945-986`.

The sole visible public wrapper that passes `None` is `search_memory_cards_for_namespace()` at `postgres_search_runtime.rs:502-520`, and it is marked `#[cfg(test)]`. The production-facing `search_memory_cards_for_namespace_as_agent()` rejects blank principal and passes `Some(principal_code)`: lines 522-545. Stats and diagnostics public wrappers also reject blank values and pass `Some(...) `: lines 759-779 and 914-936. Raw evidence, raw stats and raw diagnostics take mandatory `&str`, reject blank values and use `MEMORY_ITEM_READ_ADMISSION_PREDICATE`: lines 1085-1110, 1281-1304 and 1418-1445.

**Conclusion:** a nullable-principal bypass exists in the shared test-capable inner SQL, but the allowed source shows its `None` entrypoint is test-only. No production nullable-principal bypass is confirmed in these four files. The test-only helper should remain clearly isolated and must not become a production fallback.

## 8. Test coverage review (source only; tests NOT RUN)

### Covered by test source

- canonical principal syntax/length and malformed values: `postgres_memory_access.rs:1011-1030`;
- registry-only MCP principal provisioning, unknown registered identity rejection and wrong-workspace registered identity rejection: `postgres_memory_access_tests.rs:618-700`;
- disabled principal denial, missing principal denial, cross-workspace write denial: `postgres_memory_access_tests.rs:776-887`;
- owner/private/team scopes, team membership, sensitivity clearance, unknown sensitivity, missing policy metadata and inconsistent top/recorded scope: `postgres_memory_access_tests.rs:889-1400`;
- source sensitivity downgrade, source visibility narrowing/widening and lexical pre-limit filtering: `postgres_memory_access_tests.rs:987-1115`, `1400-1418`;
- role/team-bound grants and disabled role/team rejection for cross-project reads/writes: `postgres_memory_access_tests.rs:792-887`;
- active approved project relation requirement for linked card reads: `postgres_memory_access_tests.rs:1420-1580`;
- raw-item admission predicate textual assertions: `postgres_memory_access_tests.rs:1774-1794`;
- raw stats/search/diagnostics query execution against isolated configuration and bounds on result lengths: `postgres_memory_access_tests.rs:1821-1865`;
- strict existing-only vs legacy provisioning behavior, with explicit `amai_test` database guard and rollback: `postgres_memory_access_tests.rs:1867-1981`.

### Missing or insufficient coverage

- no `import_packet` / `borrowed_unverified` fixture or read-grant test in the allowed test file;
- no raw-evidence cross-tenant, owner/team, source-project relation, import, sensitivity, malformed/missing provenance or denied-item non-leak integration fixture;
- no direct cross-workspace `memory_card_read_allowed` negative case (the existing foreign principal is used for write-scope denial; workspace binding in read SQL is only asserted textually);
- no tests for current valid-from/valid-to behavior with `at_epoch_ms = NULL`, future/expired intervals, or temporal boundary inclusivity;
- no tests for card `disputed` verification state or card/raw-item trust-state parity;
- no behavioral parity tests across card search, card stats, card diagnostics, raw search, raw stats and raw diagnostics;
- no test for principal spoofing at a caller boundary; this requires call-site/authentication context excluded by the task;
- no test that the test-only nullable helper cannot be reached by a production build (the `#[cfg(test)]` attribute is the static evidence).

All test observations above are from source inspection. **No test, build, database query, proof, benchmark or runtime action was executed.**

## 9. Other boundaries and assumptions that remain UNKNOWN

The task deliberately limits inspection to four inputs plus one baseline note. The following cannot be claimed:

- whether every external caller obtains principal identity only from the trusted launcher environment and registry, or whether a user-controlled parameter can reach the `principal_code` argument;
- whether every caller invokes principal registration/existing-only validation before using the public read functions;
- database RLS, grants, row-level policies, views, triggers, constraints, schema-level uniqueness and transaction isolation;
- whether write paths guarantee valid-time/current-truth consistency and immutable provenance;
- whether registry file updates are versioned/revision-pinned, atomically reloaded, or bound to a running MCP process generation;
- whether additional memory read paths exist outside the allowed search module or use different SQL;
- downstream handling/labeling of disputed cards and whether caller-visible diagnostics are additionally filtered;
- real deployment values for `AMAI_AGENT_CODE` and `AMAI_MCP_REQUIRE_EXISTING_PRINCIPAL`.

No database or runtime behavior is inferred from static SQL alone.

## 10. Read-only operations and prohibited actions

Performed:
- read the exact four source inputs sequentially to EOF;
- read the single allowed background note;
- inspected targeted symbols and line anchors within those exact files;
- captured PRE and POST raw SHA-256, line/byte counts, mode and inode.

Not performed:
- no source/config/SQL edits;
- no tests, test helpers, proof scripts, cargo commands, build, benchmark or DB query;
- no Qdrant request, runtime invocation, host/network/service/deployment/indexing action;
- no external research;
- no out-of-allowlist call-site or schema inspection.

**Disposition:** static audit report only. Findings require architect adjudication. This report does not close P1/P2 project obligations, approve D3/D4, pass Gate 3, freeze a contract, or grant implementation authority.

# Code-index project-root availability policy — 2026-11-06

## Intent

A project can remain registered in Amai after its local checkout has been removed. The registered path is still useful provenance: it tells an agent that the project existed and was previously within the automatic-indexing scope. A missing or temporarily inaccessible checkout is therefore a recorded availability condition, not a failure of the indexer.

## Runtime behavior

The automatic index worker probes each active automatic-index project root and records a structured observation in:

`state/maintenance/code-index-inventory.json`

The `project_root_history` entries contain:
- project code and registered filesystem path;
- status: `missing`, `inaccessible`, `not_directory`, `unapproved_symlink_target`, `relocated`, `restored`, `registered_root_changed`, or `no_longer_in_active_registry`;
- first and most recent observation timestamps;
- observation count;
- last OS error kind and message, where available;
- resolution timestamp when the prior issue is no longer current.

Missing and inaccessible roots remain visible review items. They do not prevent a full reconciliation from being marked complete for all currently available and approved roots. The report explicitly distinguishes this from indexing the unavailable project's source files.

A non-directory path, an unapproved symlink target, or a relocated path remains a safety blocker. Those conditions must not be silently reclassified as an ordinary missing checkout.

When a project root becomes available again at the same registered path, the historical record changes to `restored`; the normal filesystem observer and incremental indexer can then catch up. If the project no longer appears in the active automatic-index registry, the record becomes `no_longer_in_active_registry`. The inventory observer does not alter project metadata, delete project registrations, or purge PostgreSQL/Qdrant index data.

## Agent review workflow

The read-only report command is:

`amai index inventory`

It returns the last completed full-scan counts (as `null` until a full scan completes), current registered-root skips, current unavailable roots, current blocked roots, and root history. Agents should use that evidence to:

1. For `missing`, inspect Amai project metadata, available backups, and Git hosting/remotes to determine whether an authoritative repository still exists.
2. If the project is still wanted and a trusted source is found, propose restoring it to the registered root; indexing resumes through the normal worker.
3. If the project is obsolete, propose retiring its automatic-index registration only after confirming ownership and checking retained index references. Do not delete records or vectors automatically.
4. For `inaccessible`, `relocated`, `not_directory`, or symlink issues, report the exact path and cause before proposing a change.

No remote repository is cloned and no project is removed merely because a root is unavailable. Restoration and retirement remain explicit, reviewable actions.

The inventory report's `last_completed_root_scan_epoch_ms` and root-count fields describe the most recent completed full reconciliation, not every five-second catch-up batch. They remain `null` until that full pass finishes. Release `20261107-003004-5649b9646a25` is now installed; the maintenance service was restarted by the release procedure and verified active on the new binary. The live inventory records all three known absent roots as `missing`, keeps them in review history, reports no blocked roots, and does not classify them as indexing failures.

## Completion semantics

`last_full_reconciliation_epoch_ms` means that the full inventory pass finished for every currently available and approved registered root, with no pending changed paths, budget exhaustion, or failed scopes. The structured root history records projects that could not be scanned. This is intentionally **complete for available roots**, not a claim that unavailable repositories' source contents were indexed.

## Validation and deployment — 2026-11-07 00:07 MSK

- `cargo check --all-targets` passed.
- The bounded local indexer/memory-policy unit-test runner passed all allowlisted filters, including the regression that distinguishes unavailable roots from incomplete full scans.
- `rustfmt --check`, shell syntax checks, and `git diff --check` passed.
- Release `20261107-000627-9a898e7fcb6e` was promoted with the explicitly owner-authorized limited test scope. The canonical integration proof manifest remains empty; full/integration validation is not claimed.
- `amai-maintenance.service` and `amai-observe.service` are active after promotion. The automatic code-index job is `running`, with zero consecutive failures and no last error.
- A broader serial, non-DB test run passed 1,476 tests, with 11 ignored and 424 deliberately filtered out (DB-backed tests require the isolated `amai_test` runner and configured test environment). Three environment-dependent tests were excluded because no isolated DB DSN was supplied; production DB access was not attempted.
- Full unfiltered `cargo test --bin amai` was also attempted: most failures were the explicit production-DB safety guard (207 tests); the remaining failures included missing isolated-test environment and fixtures. This result is not reported as a full-suite pass.
- Live inventory: three absent roots recorded as `missing`; zero blocked roots. Full reconciliation counters remain `null` until the current full pass finishes.
- Incremental indexing continues on the Hermes Agent scope; the active cursor advanced from 3,325 to 3,505 of 5,843 changed paths, leaving 2,338 paths. This is catch-up progress, not completion. No PostgreSQL/Qdrant data was manually changed, and no unrelated service was restarted.

## Live checkpoint — 2026-11-07 07:44 MSK

- The deployed binary is `/home/art/.local/share/amai/current/amai`; the maintenance service uses the main workspace launcher and is running on PID `1132362`.
- The Hermes Agent snapshot manifest contains 5,843 changed paths. Its latest durable cursor is 5,565; the just-completed batch processed 10 files, 416 chunks, and 416 vectors in 190,331 ms, leaving 278 changed paths. Fourteen of fifteen persisted scope cursors are complete; only `hermes-agent/default` remains active. The next bounded batch was scheduled automatically after a five-second delay.
- Job state remains `running`, with `consecutive_failures=0` and `last_error=null`. MemoryCurrent was about 3.20 GB, MemoryPeak about 3.80 GB, and OOMKills=0. The last observed log showed active embedding work in Hermes CLI tests and modules.
- The deployed `amai index inventory` command confirms exactly three current unavailable roots (all `missing`), zero blocked roots, and `last_full_reconciliation_status=not_yet_completed`. Root completion counters remain null until the full available-root pass actually completes.
- Read-only recovery review: `/home/art/agent-RegArt` is absent. Its Trash metadata records the move to Trash at `2026-11-06T16:38:09`, but the Trash directory contains no source files. The cold-benchmark directories named `agent_regart` and `agent_regart_local` are not RegArt source checkouts; their Git remotes point to `neo-2022/amai.git`. Existing owner notes identify public `neo-2022/agent-RegArt` as a possible authoritative restoration source; no clone or restoration was performed.
- `/home/art/audit_repro_20260709` remains absent; the prior exact GitHub lookup under the connected owner returned 404, which does not establish global nonexistence. No local source copy was found in the inspected home-directory search.
- `/home/art/amai-proof-workspaces/restore-pack-enrichment.tG4TvF` remains absent. The matching continuity-import directory contains only `live-handoff.md`, which identifies a prior active file path but does not contain the source tree. The inspected backup directory contained a PostgreSQL custom dump, not a source-code archive.
- No registrations, project metadata, PostgreSQL rows, Qdrant points, or source directories were changed during this recovery review. All three roots remain visible as review items and are not treated as indexer failures.

# Client continuity lifecycle — six-role review

Date: 2026-10-22  
Decision: **code remediation is green within the tested scope; task-level sign-off remains BLOCKED**. The six required role conclusions are recorded in `.amai/continuity/specialist-role-decisions.json` and explicitly come from one GPT-6 role-based self-review, as the user instructed when subagents are unavailable. OpenCode now has a bounded native session-created proof; Kimi Code cannot yet be live-certified because its CLI is not installed on this host.

## Review method and independence boundary

The requested architect, senior developer, tester, security engineer, DevOps and independent-critic reviews were performed as six distinct role-based review passes by one agent. This is a real, evidence-grounded self-review, but **not six independent human reviewers** and not a substitute for the project's specialist sign-off gate. No reviewer identities, signatures, or consensus were fabricated.

## Current role decisions for the full required-return workline

| Role | Decision | Basis |
|---|---|---|
| Architect | `CONSENSUS_GREEN` | Lifecycle architecture and ownership model are coherent for the implemented scope. |
| Senior developer | `CONSENSUS_GREEN` | Code compiles; 1750 isolated tests and targeted lifecycle tests pass. |
| Tester | `BLOCKED` | Kimi Code native SessionStart is untested because its CLI is absent; fault-injection coverage remains incomplete. |
| Security engineer | `BLOCKED` | Code-level protections pass, but the actual Kimi session boundary and exhaustive hostile-race behavior are not validated. |
| DevOps | `BLOCKED` | No Kimi CLI is installed, so native end-to-end Kimi startup cannot be exercised on this host. |
| Skeptic | `BLOCKED` | Task-wide sign-off would overclaim while Kimi Tier-1 evidence and lifecycle fault-injection are missing. |

These are six explicit role lenses from one GPT-6 self-review, not six independent agents. The current workline is therefore not eligible for final signed sign-off yet.

## 1. Architect review

**Conclusion: the workspace-identity and ownership model is materially better; remaining recovery semantics still need proof.**

Verified changes:
- The helper checkout is the MCP launch `cwd`; the selected workspace is separately bound through `AMAI_PROJECT_ROOT`.
- A per-client/per-workspace/config install registry records canonical config identity, declared scope, managed-entry fingerprint, runtime artifact paths and connection status.
- A per-workspace lifecycle journal prevents a connect from overtaking an unfinished disconnect and vice versa.
- A user-global MCP config already bound to another active workspace is not silently rebound; `--client-wide` is explicit for disconnecting a shared user-global entry.

Remaining:
- The journal is a resumable forward-progress journal, not a full rollback transaction with a durable snapshot of every prior file. A failure midway must resume the same operation; automatic restoration of every pre-install byte is not implemented.
- Nested Kimi workspaces without their own structural boundary intentionally fail closed; the positive/negative nested-workspace routing matrix is not yet fully tested.

## 2. Senior developer review

**Conclusion: ownership, atomicity and config-merge protections improved; multi-file atomicity is still limited.**

Verified changes:
- Atomic same-directory file replacement, mode preservation, owner/group checks, scoped-root checks, file locking and directory sync are centralized in `src/atomic_file.rs`.
- Managed MCP server entries are fingerprinted independently of unrelated user settings. Edits to the Amai entry fail closed; unrelated user settings survive connect/disconnect.
- OpenCode plugin ownership compares the complete current file to the expected renderer, not merely a self-consistent hash marker.
- Kimi TOML is parsed before and after managed-block merge; ambiguous markers and malformed TOML fail closed.
- Disconnect errors are propagated instead of being silently converted to success.

Remaining:
- A multi-file connect/disconnect is not a single filesystem transaction. Journal phases make retries identifiable and forward-resumable, but do not provide a general rollback snapshot for all artifacts.
- The global legacy install-state file remains for compatibility; the per-workspace registry is authoritative for the continuity clients in this workline.

## 3. Tester review

**Conclusion: broad regression coverage is green, but not every interruption/concurrency branch is covered.**

Evidence:
- `scripts/test_isolated.sh --bin amai`: **1750 passed, 0 failed** after fixing the Continue managed-file removal regression.
- 13 targeted tests passed for atomic file operations, symlink confinement, client config binding/fingerprints, known legacy migration, lifecycle journal identity, workspace preflight, OpenCode ownership and Kimi config/hook behavior.
- `scripts/proof_client_continuity_lifecycle.sh`: synthetic OpenCode connect/reconnect/disconnect, unrelated config preservation, user-edit fail-closed behavior and shared Codex global-config conflict all passed.
- `scripts/proof_client_auto_startup_opencode.sh` and `scripts/proof_client_auto_startup_kimi_code.sh`: isolated synthetic artifact/hook proofs passed.
- `scripts/proof_client_auto_startup_opencode_live.sh`: passed against installed OpenCode 1.17.18. A real OpenCode server session was created through the local API without invoking a model; the returned session ID matched the Amai ExecCtl lease owner, and a disabled-marker negative control prevented a second startup.
- The expanded `scripts/proof_client_continuity_lifecycle.sh` now passes connect/reconnect/disconnect and user-setting preservation for OpenCode, Codex, Continue and Cline, including a second-workspace conflict for the shared Cline config.

Remaining:
- Kimi Code CLI is not installed (`kimi` and `kimi-code` are absent from PATH); its native SessionStart hook cannot be Tier-1-certified on this host without a real client session.
- No fault-injection matrix kills the process after every write/phase for all five clients.
- No stress proof yet exercises simultaneous connects to the same user-global config across independent workspaces.
- The full nested Kimi workspace routing matrix remains a follow-up.

## 4. Security engineer review

**Conclusion: important fail-closed controls exist; this is not an independent penetration test.**

Verified changes:
- Scoped writes reject targets that resolve outside a workspace root; symlinked managed directories/configs and dangling symlinks are rejected in workspace-local paths.
- Existing files with unexpected effective UID/GID are not silently replaced; modes are preserved on replacement and Amai state/lock directories are private.
- Marker and registry parsing rejects malformed/ambiguous ownership state. Kimi dispatcher validates session IDs and uses the most-specific registered workspace boundary, with inactive/disabled/in-progress entries as no-op conditions.
- A changed Amai server entry cannot be removed through the guarded disconnect path.

Remaining:
- No live hostile-user or privilege-boundary test proves resistance to every TOCTOU symlink race; the implementation is path-based rather than a complete `openat`/directory-handle sandbox.
- OpenCode live proof exercises a real session-created event without a model request; it does not certify every interactive UI behavior. Kimi Code live runtime remains untested because the client is absent. No production database probe was run.

## 5. DevOps / operations review

**Conclusion: client-only proof paths and recovery markers are safer; operational rollback and native-client acceptance remain incomplete.**

Verified changes:
- Client-only onboarding skips broad host-level MCP orphan cleanup, avoiding interference with unrelated live client processes.
- Per-workspace locks, lifecycle journals, private registry state and native disabled/in-progress markers make interrupted operations detectable and retryable.
- Proof scripts use disposable workspaces and isolated state roots.
- `agent_preflight`, `maintainability_gate`, status sync and stage-close guard all passed after refreshing the status/gate trace.

Remaining:
- The proofs do not demonstrate automatic startup inside an actual IDE/client session. Reloading a client after config changes remains an explicit operational step.
- A failed operation can leave a journal/marker requiring the same operation to be retried; automatic all-artifact rollback is not implemented.

## 6. Independent critic review

**Conclusion: do not call this complete, Tier-1 or independently approved.**

- The full isolated suite and synthetic artifact proofs establish useful regression evidence, not native client-session evidence.
- OpenCode has bounded native Tier-1 evidence for the headless `session.created` hook, with session ID/lease-owner equality and a disabled-marker negative control; interactive GUI/TUI behavior is not claimed. Kimi Code remains Tier-2 because its CLI is absent. Codex, Continue and Cline remain Tier-2 for native auto-start despite green isolated lifecycle proofs.
- Tier-1 requires fresh real sessions with independent client-side session-ID anchors and a valid negative control, not just instruction files or synthetic hook payloads.
- Six role decisions are materialized in `.amai/continuity/specialist-role-decisions.json`; the current-workflow input materializer correctly refuses finalization while `startup_execution_gate` is blocking on the unresolved required return task. `proof_before_report.sh` / `proof_workflow_before_report.sh` remain blocked; no final signed signoff was generated.

## Final gate snapshot

- `cargo check --locked --all-targets`: pass; one unrelated existing dead-code warning remains in `src/token_budget/token_budget_runtime_support.rs`.
- `cargo fmt --all --check`: pass.
- `bash -n` across `scripts/*.sh`: pass.
- `git diff --check`: pass.
- Isolated suite: **1750/1750 pass**.
- 13 targeted continuity/atomicity tests: pass.
- Synthetic lifecycle, OpenCode and Kimi proofs: pass.
- `scripts/agent_preflight.sh --json`: pass.
- `scripts/maintainability_gate.sh --json`: pass.
- `scripts/implementation_status_sync_guard.sh --json`: pass.
- `scripts/maintainability_stage_close_guard.sh --json`: pass; this does not mean a stage checkbox was closed.
- `proof_before_report.sh` / `proof_workflow_before_report.sh`: blocked by missing genuine specialist sign-off input/consensus.

## Required next steps before acceptance

1. Obtain actual independent specialist reviews and provide the real sign-off input; never synthesize identities or signatures.
2. Add a killpoint/fault-injection matrix covering partial connect/disconnect and retry for all five clients, including recovery after each phase.
3. Add same-global-config concurrency tests and nested Kimi workspace active/inactive/disabled/in-progress negative controls.
4. Capture native client sessions with independent session-ID anchors and a negative control before promoting any client to Tier-1.
5. Re-run the report gates after genuine sign-off arrives. No roadmap checkbox is closed by this review.

# Client continuity lifecycle remediation — handoff

Date: 2026-10-22. Status: remediation in the working tree; **not a roadmap stage close**.

Detailed six-role conclusions: [`CLIENT_CONTINUITY_REVIEW_2026-10-22.md`](CLIENT_CONTINUITY_REVIEW_2026-10-22.md).

## Scope

Codex, Continue, Cline, OpenCode and Kimi Code onboarding/disconnect paths, with particular attention to workspace identity, user-global config sharing, atomic file operations, ownership, and recovery after interrupted changes.

## Materialized changes

- Added `src/atomic_file.rs`: same-directory atomic replace, file/directory sync, owner/group checks, mode preservation, scoped-root confinement, safe removal, and non-blocking advisory locks.
- Split MCP launcher identity from project identity: `cwd` launches from the Amai checkout; `AMAI_PROJECT_ROOT` names the target workspace.
- Added managed MCP-entry fingerprints and guarded config write/remove. Unrelated user settings can change; edits to Amai's own server entry fail closed.
- Added per-workspace/client install registry, transaction journal and lock. Retries may resume the same operation; connect cannot overtake disconnect or vice versa. User-global config sharing is detected, and `--client-wide` is explicit.
- OpenCode ownership checks compare the exact expected rendered plugin. Native `.disabled` / `.in-progress` markers suppress startup during disconnect/recovery.
- Kimi Code uses a tracked, project-neutral SessionStart dispatcher, a private registry of active workspaces, strict boundary selection and fail-closed symlink/marker checks. Kimi TOML is parsed before and after merge and written atomically.
- Continue managed-file removal now deletes the dedicated file only if the full content matches the expected renderer or a verified legacy Amai-only file; otherwise it preserves edits and fails closed.

## Validation evidence

- `cargo check --locked --all-targets`: pass.
- `cargo fmt --all --check`, targeted shell syntax checks and `git diff --check`: pass.
- `scripts/test_isolated.sh --bin amai`: **1750 passed, 0 failed** after the Continue regression fix.
- 13 targeted atomic-file, client-config, lifecycle-journal, workspace-preflight, OpenCode and Kimi tests: pass.
- `scripts/proof_client_continuity_lifecycle.sh`: synthetic isolated lifecycle proof passed.
- `scripts/proof_client_auto_startup_opencode.sh` and `scripts/proof_client_auto_startup_kimi_code.sh`: synthetic artifact/hook proofs passed.
- `scripts/proof_client_auto_startup_opencode_live.sh`: real OpenCode 1.17.18 server session proof passed; native session ID matched the Amai lease owner and disabled-marker negative control passed without sending a model request.
- Expanded `scripts/proof_client_continuity_lifecycle.sh`: OpenCode, Codex, Continue and Cline lifecycle checks passed, including shared Cline config conflict and preservation of unrelated user settings.
- Kimi Code CLI is absent from the host, so Kimi native SessionStart Tier-1 remains blocked. The required return task and final workflow signoff must stay open until a real Kimi Code session can be tested.
- After the latest status/handoff updates, `scripts/agent_preflight.sh --json`, `scripts/maintainability_gate.sh --json`, `scripts/implementation_status_sync_guard.sh --json` and `scripts/maintainability_stage_close_guard.sh --json` all passed; no roadmap checkbox was closed.

## Acceptance boundary and remaining blockers

- Synthetic artifact/hook proofs are **not** proof that an actual IDE session automatically invokes startup. Tier-1 is not claimed for any client; native client sessions plus independent session-ID correlation and a negative control remain required.
- The architect, senior engineer, tester, security, DevOps and independent-critic lenses were completed by one agent. This is a documented role-based self-review, not six independent reviewers.
- `proof_before_report.sh` and `proof_workflow_before_report.sh` remain blocked until a real `specialist-team-signoff-input.json` and genuine independent specialist consensus exist. No signatures, reviewer identities or consensus were fabricated.
- No roadmap checkbox is closed. External benchmark suites remain deferred until product readiness and explicit owner authorization.

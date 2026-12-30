#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
repo_root="$(pwd)"

temp_home="$(mktemp -d)"
export AMAI_INSTALL_STATE_PATH="${temp_home}/install_state.json"
host_home="${HOME}"

RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
snapshot_dir="${temp_home}/repo-snapshots"
mkdir -p "${snapshot_dir}"

snapshot_file() {
  local path="$1"
  local key="$2"
  local state_path="${snapshot_dir}/${key}.state"
  local data_path="${snapshot_dir}/${key}.data"
  if [[ -e "${path}" ]]; then
    printf 'present\n' >"${state_path}"
    cp "${path}" "${data_path}"
  else
    printf 'absent\n' >"${state_path}"
  fi
}

assert_file_matches_snapshot() {
  local path="$1"
  local key="$2"
  local state_path="${snapshot_dir}/${key}.state"
  local data_path="${snapshot_dir}/${key}.data"
  local state
  state="$(cat "${state_path}")"
  if [[ "${state}" == "absent" ]]; then
    if [[ -e "${path}" ]]; then
      echo "proof_client_lifecycle: ${path} should have been removed"
      exit 1
    fi
    return
  fi
  if [[ ! -e "${path}" ]]; then
    echo "proof_client_lifecycle: ${path} disappeared but existed before proof"
    exit 1
  fi
  if ! cmp -s "${path}" "${data_path}"; then
    echo "proof_client_lifecycle: ${path} was not restored to its pre-proof state"
    exit 1
  fi
}

restore_file_from_snapshot() {
  local path="$1"
  local key="$2"
  local state_path="${snapshot_dir}/${key}.state"
  local data_path="${snapshot_dir}/${key}.data"
  [[ -f "${state_path}" ]] || return
  if [[ "$(cat "${state_path}")" == "absent" ]]; then
    rm -f "${path}"
    return
  fi
  mkdir -p "$(dirname "${path}")"
  cp "${data_path}" "${path}"
}

resolve_openclaw_cli_from_home() {
  local base_home="$1"
  local candidate
  candidate="$(find "${base_home}/.openclaw/tools" -maxdepth 3 -path '*/node-v*/bin/openclaw' -type f 2>/dev/null | sort -Vr | head -n 1)"
  if [[ -n "${candidate}" ]]; then
    printf '%s\n' "${candidate}"
    return 0
  fi
  if [[ -x "${base_home}/.openclaw/tools/node/bin/openclaw" ]]; then
    printf '%s\n' "${base_home}/.openclaw/tools/node/bin/openclaw"
    return 0
  fi
  if command -v openclaw >/dev/null 2>&1; then
    command -v openclaw
    return 0
  fi
  return 1
}

sanitize_path_without_openclaw_cli() {
  local openclaw_cli="$1"
  local filtered=""
  local path_entry
  IFS=':' read -r -a path_parts <<<"${PATH}"
  for path_entry in "${path_parts[@]}"; do
    if [[ "${path_entry}" == "$(dirname "${openclaw_cli}")" ]]; then
      continue
    fi
    if [[ -n "${host_home}" ]] && [[ "${path_entry}" == "${host_home}/.openclaw/tools/"*/bin ]]; then
      continue
    fi
    if [[ -z "${filtered}" ]]; then
      filtered="${path_entry}"
    else
      filtered="${filtered}:${path_entry}"
    fi
  done
  printf '%s\n' "${filtered}"
}

seed_temp_home_openclaw_cli() {
  local host_cli
  host_cli="$(resolve_openclaw_cli_from_home "${host_home}" || true)"
  if [[ -z "${host_cli}" ]]; then
    return 0
  fi
  local relative_cli="${host_cli#"${host_home}/"}"
  if [[ "${relative_cli}" == "${host_cli}" ]]; then
    relative_cli=".openclaw/tools/node/bin/openclaw"
  fi
  mkdir -p "${temp_home}/$(dirname "${relative_cli}")"
  ln -sf "${host_cli}" "${temp_home}/${relative_cli}"
  export OPENCLAW_PROOF_PATH
  OPENCLAW_PROOF_PATH="$(sanitize_path_without_openclaw_cli "${host_cli}")"
}

resolve_temp_home_openclaw_cli() {
  resolve_openclaw_cli_from_home "${temp_home}"
}

assert_startup_contract() {
  local path="$1"
  jq -e '
    .artifact_version == "workspace-startup-contract-v1" and
    .startup_contract_sha256_scope == "startup_contract object only" and
    (.startup_contract_sha256 | type == "string" and length > 0) and
    .startup_contract.artifact_enforcement.missing_or_unreadable_fail_closed == true and
    .startup_contract.artifact_enforcement.sha256_mismatch_fail_closed == true and
    .startup_contract.runtime_state_artifact.workspace_runtime_state_artifact_version == "workspace-startup-runtime-state-v4" and
    .startup_contract.runtime_state_artifact.workspace_runtime_state_relative_path == ".amai/continuity/project-chat-startup-state.json" and
    .startup_contract.runtime_state_artifact.startup_execution_gate_field == "startup_execution_gate" and
    .startup_contract.runtime_state_artifact.gate_semantics_consistent_field == "gate_semantics_consistent" and
    .startup_contract.runtime_state_artifact.gate_semantics_consistent_true_required == true and
    .startup_contract.startup_execution_gate_enforcement.must_follow_field == "must_follow_startup_next_action" and
    .startup_contract.startup_execution_gate_enforcement.unrelated_work_allowed_field == "unrelated_work_allowed" and
    .startup_contract.startup_execution_gate_enforcement.must_read_prompt_text_before_reply_field == "must_read_prompt_text_before_reply" and
    .startup_contract.startup_execution_gate_enforcement.required_action_kind_field == "required_action_kind_when_resume_required" and
    .startup_contract.startup_execution_gate_enforcement.no_silent_drop_field == "no_silent_drop" and
    .startup_contract.startup_execution_gate_enforcement.required_action_kind_resume_required_value == "resume_required_return_task" and
    .startup_contract.startup_execution_gate_enforcement.required_task_set_nonempty_when_resume_required == true and
    .startup_contract.runtime_state_artifact.inspection_fallback_cli.command == "continuity startup-state" and
    .startup_contract.runtime_state_artifact.inspection_fallback_cli.shell_command == "./scripts/continuity_startup_state.sh" and
    (.startup_contract.required_summary_fields | index("required_task_set") != null) and
    (.startup_contract.required_summary_fields | index("required_task_set_summary") != null) and
    (.startup_contract.required_summary_fields | index("project_task_tree") == null) and
    (.startup_contract.required_summary_fields | index("project_task_ledger") == null) and
    (.startup_contract.required_summary_fields | index("task_graph_projection_validation") == null) and
    (.startup_contract.required_summary_fields | index("required_task_refs_summary") == null) and
    (.startup_contract.runtime_state_artifact.private_runtime_summary_fields == ["required_task_refs_summary.count", "required_task_refs_summary.integrity_status", "required_task_refs_summary.graph_validation_status"]) and
    (.startup_contract.restored_obligations | index("required_task_set") != null) and
    (.startup_contract.restored_obligations | index("required_task_set_summary") != null)
  ' "${path}" >/dev/null
}

assert_startup_surface_sha() {
  local path="$1"
  local sha
  sha="$(jq -r '.startup_contract_sha256 // empty' .amai/onboarding/project-chat-startup-contract.json)"
  if [[ ! "${sha}" =~ ^[0-9a-f]{64}$ ]]; then
    echo "proof_client_lifecycle: startup contract sha is missing or invalid"
    exit 1
  fi
  grep -Fq "startup_contract_sha256 = \"${sha}\"" "${path}"
}

assert_contains_all() {
  local path="$1"
  shift
  local needle
  for needle in "$@"; do
    grep -Fq "${needle}" "${path}"
  done
}

assert_hermes_compact_startup() {
  local path="$1"
  local max_bytes="$2"
  assert_contains_all "${path}" \
    'AMAI MANAGED STARTUP INSTRUCTIONS v2' \
    'compact contract-pointer' \
    'до любого другого Amai шага.' \
    './scripts/reconnect_local.sh --client hermes' \
    './scripts/amai_exec.sh bootstrap reconnect --client hermes --yes'
  local bytes
  bytes="$(wc -c <"${path}")"
  if (( bytes > max_bytes )); then
    echo "proof_client_lifecycle: ${path} is too large for compact Hermes startup (${bytes} > ${max_bytes})"
    exit 1
  fi
}

snapshot_file "AGENTS.md" "AGENTS.md"
snapshot_file ".cursor/rules/amai-continuity-startup.mdc" "cursor-rule"
snapshot_file "CLAUDE.md" "CLAUDE.md"
snapshot_file ".mcp.json" "repo-mcp-json"
snapshot_file ".hermes.md" "hermes-startup"
snapshot_file ".openclaw/AGENTS.md" "openclaw-startup"

cleanup() {
  restore_file_from_snapshot "AGENTS.md" "AGENTS.md"
  restore_file_from_snapshot ".cursor/rules/amai-continuity-startup.mdc" "cursor-rule"
  restore_file_from_snapshot "CLAUDE.md" "CLAUDE.md"
  restore_file_from_snapshot ".mcp.json" "repo-mcp-json"
  restore_file_from_snapshot ".hermes.md" "hermes-startup"
  restore_file_from_snapshot ".openclaw/AGENTS.md" "openclaw-startup"
  rm -rf "${temp_home}"
}

trap cleanup EXIT

HOME="${temp_home}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/onboard_local.sh --client codex --yes --skip-stack --skip-release-build
test -f "${temp_home}/.codex/config.toml"
grep -q '\[mcp_servers.amai\]' "${temp_home}/.codex/config.toml"
test -f AGENTS.md
test -f .amai/onboarding/project-chat-startup-contract.json
assert_startup_contract .amai/onboarding/project-chat-startup-contract.json
assert_startup_surface_sha AGENTS.md
assert_contains_all AGENTS.md \
  'AMAI MANAGED STARTUP INSTRUCTIONS v2' \
  'project `AGENTS.md`' \
  'execctl_resume_contract_summary' \
  'execctl_resume_obligation' \
  'startup_next_action' \
  'execctl_active_lease' \
  'lease_owner_state' \
  'previous_session_owner' \
  'resume_required_return_task' \
  'required_return_task' \
  'required_task_set' \
  'required_task_set_summary' \
  'startup_contract_sha256 = "' \
  'workspace_contract_required_before_tool_call = true' \
  'missing_or_unreadable_fail_closed = true' \
  'sha256_mismatch_fail_closed = true' \
  '.amai/continuity/project-chat-startup-state.json' \
  'workspace-startup-runtime-state-v4' \
  'must_follow_startup_next_action' \
  'unrelated_work_allowed' \
  'must_read_prompt_text_before_reply' \
  'required_action_kind_when_resume_required' \
  'no_silent_drop' \
  'gate_semantics_consistent' \
  'gate_semantics_consistent_true_required = true' \
  './scripts/continuity_startup_state.sh --repo-root' \
  'project_task_tree' \
  'project_task_tree_summary' \
  'project_task_ledger' \
  'project_task_ledger_summary'

HOME="${temp_home}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/disconnect_local.sh --client codex
if [[ -f "${temp_home}/.codex/config.toml" ]] && grep -q '\[mcp_servers.amai\]' "${temp_home}/.codex/config.toml"; then
  echo "proof_client_lifecycle: codex server entry still present after disconnect"
  exit 1
fi
if grep -Fq 'AMAI MANAGED STARTUP INSTRUCTIONS v2' AGENTS.md; then
  echo "proof_client_lifecycle: codex managed startup block still present after disconnect"
  exit 1
fi
restore_file_from_snapshot "AGENTS.md" "AGENTS.md"

HOME="${temp_home}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/onboard_local.sh --client cursor --yes --skip-stack --skip-release-build
test -f "${temp_home}/.cursor/mcp.json"
grep -q '"amai"' "${temp_home}/.cursor/mcp.json"
test -f .amai/onboarding/project-chat-startup-contract.json
assert_startup_contract .amai/onboarding/project-chat-startup-contract.json
test -f .cursor/rules/amai-continuity-startup.mdc
assert_startup_surface_sha .cursor/rules/amai-continuity-startup.mdc
assert_contains_all .cursor/rules/amai-continuity-startup.mdc \
  'amai_continuity_startup' \
  'execctl_resume_contract_summary' \
  'execctl_resume_obligation' \
  'startup_next_action' \
  'execctl_active_lease' \
  'lease_owner_state' \
  'previous_session_owner' \
  'resume_required_return_task' \
  'required_return_task' \
  'required_task_set' \
  'required_task_set_summary' \
  'startup_contract_sha256 = "' \
  'workspace_contract_required_before_tool_call = true' \
  'missing_or_unreadable_fail_closed = true' \
  'sha256_mismatch_fail_closed = true' \
  '.amai/continuity/project-chat-startup-state.json' \
  'workspace-startup-runtime-state-v4' \
  'must_follow_startup_next_action' \
  'unrelated_work_allowed' \
  'must_read_prompt_text_before_reply' \
  'required_action_kind_when_resume_required' \
  'no_silent_drop' \
  'gate_semantics_consistent' \
  'gate_semantics_consistent_true_required = true' \
  './scripts/continuity_startup_state.sh --repo-root' \
  'project_task_tree' \
  'project_task_tree_summary' \
  'project_task_ledger' \
  'project_task_ledger_summary'

HOME="${temp_home}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/disconnect_local.sh --client cursor
if [[ -f "${temp_home}/.cursor/mcp.json" ]] && grep -q '"amai"' "${temp_home}/.cursor/mcp.json"; then
  echo "proof_client_lifecycle: cursor server entry still present after disconnect"
  exit 1
fi
if [[ -f .cursor/rules/amai-continuity-startup.mdc ]]; then
  echo "proof_client_lifecycle: cursor startup instructions still present after disconnect"
  exit 1
fi

./scripts/onboard_local.sh --client claude-code --yes --skip-stack --skip-release-build
test -f .mcp.json
grep -q '"amai"' .mcp.json
test -f .amai/onboarding/project-chat-startup-contract.json
assert_startup_contract .amai/onboarding/project-chat-startup-contract.json
test -f CLAUDE.md
assert_startup_surface_sha CLAUDE.md
assert_contains_all CLAUDE.md \
  'AMAI MANAGED STARTUP INSTRUCTIONS v2' \
  'amai_continuity_startup' \
  'execctl_resume_contract_summary' \
  'execctl_resume_obligation' \
  'startup_next_action' \
  'execctl_active_lease' \
  'lease_owner_state' \
  'previous_session_owner' \
  'resume_required_return_task' \
  'required_return_task' \
  'required_task_set' \
  'required_task_set_summary' \
  'startup_contract_sha256 = "' \
  'workspace_contract_required_before_tool_call = true' \
  'missing_or_unreadable_fail_closed = true' \
  'sha256_mismatch_fail_closed = true' \
  '.amai/continuity/project-chat-startup-state.json' \
  'workspace-startup-runtime-state-v4' \
  'must_follow_startup_next_action' \
  'unrelated_work_allowed' \
  'must_read_prompt_text_before_reply' \
  'required_action_kind_when_resume_required' \
  'no_silent_drop' \
  'gate_semantics_consistent' \
  'gate_semantics_consistent_true_required = true' \
  './scripts/continuity_startup_state.sh --repo-root' \
  'project_task_tree' \
  'project_task_tree_summary' \
  'project_task_ledger' \
  'project_task_ledger_summary'

./scripts/disconnect_local.sh --client claude-code
if [[ -f .mcp.json ]] && grep -q '"amai"' .mcp.json; then
  echo "proof_client_lifecycle: claude-code server entry still present after disconnect"
  exit 1
fi
if [[ -f CLAUDE.md ]] && grep -Fq 'AMAI MANAGED STARTUP INSTRUCTIONS v2' CLAUDE.md; then
  echo "proof_client_lifecycle: claude-code managed startup block still present after disconnect"
  exit 1
fi

HOME="${temp_home}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/onboard_local.sh --client hermes --yes --skip-stack --skip-release-build
test -f "${temp_home}/.hermes/config.yaml"
grep -q '^mcp_servers:' "${temp_home}/.hermes/config.yaml"
grep -q '^  amai:' "${temp_home}/.hermes/config.yaml"
test -f .amai/onboarding/project-chat-startup-contract.json
assert_startup_contract .amai/onboarding/project-chat-startup-contract.json
test -f .hermes.md
assert_startup_surface_sha .hermes.md
assert_hermes_compact_startup .hermes.md 4000
test -f "${temp_home}/.hermes/active_profile"
hermes_profile_name="$(cat "${temp_home}/.hermes/active_profile" | tr -d '\n')"
if [[ "${hermes_profile_name}" != amai-* ]]; then
  echo "proof_client_lifecycle: hermes active_profile is not a managed Amai profile"
  exit 1
fi
test -f "${temp_home}/.hermes/profiles/${hermes_profile_name}/config.yaml"
test -f "${temp_home}/.hermes/profiles/${hermes_profile_name}/SOUL.md"
grep -q "^  cwd: '${repo_root}'\$" "${temp_home}/.hermes/profiles/${hermes_profile_name}/config.yaml"
assert_startup_surface_sha "${temp_home}/.hermes/profiles/${hermes_profile_name}/SOUL.md"
assert_contains_all "${temp_home}/.hermes/profiles/${hermes_profile_name}/SOUL.md" \
  'AMAI MANAGED HERMES PROFILE STARTUP v1'
assert_hermes_compact_startup "${temp_home}/.hermes/profiles/${hermes_profile_name}/SOUL.md" 5000
test -f .amai/onboarding/hermes-profile-runtime.json

HOME="${temp_home}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/disconnect_local.sh --client hermes
if [[ -f "${temp_home}/.hermes/config.yaml" ]] && grep -q '^  amai:' "${temp_home}/.hermes/config.yaml"; then
  echo "proof_client_lifecycle: hermes server entry still present after disconnect"
  exit 1
fi
if [[ -f .hermes.md ]]; then
  echo "proof_client_lifecycle: hermes startup file still present after disconnect"
  exit 1
fi
if [[ -d "${temp_home}/.hermes/profiles/${hermes_profile_name}" ]]; then
  echo "proof_client_lifecycle: hermes managed profile still present after disconnect"
  exit 1
fi
if [[ -f .amai/onboarding/hermes-profile-runtime.json ]]; then
  echo "proof_client_lifecycle: hermes runtime artifact still present after disconnect"
  exit 1
fi
if [[ -f "${temp_home}/.hermes/active_profile" ]] && [[ "$(cat "${temp_home}/.hermes/active_profile" | tr -d '\n')" == "${hermes_profile_name}" ]]; then
  echo "proof_client_lifecycle: hermes active_profile still points to removed managed profile"
  exit 1
fi

mkdir -p "${temp_home}/.openclaw"
cat > "${temp_home}/.openclaw/openclaw.json" <<'EOF'
{
  // existing JSON5 comment must not break OpenClaw onboarding
  gateway: {
    mode: 'local',
  },
}
EOF
seed_temp_home_openclaw_cli

HOME="${temp_home}" PATH="${OPENCLAW_PROOF_PATH:-${PATH}}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/onboard_local.sh --client openclaw --yes --skip-stack --skip-release-build
test -f "${temp_home}/.openclaw/openclaw.json"
grep -q '"gateway"' "${temp_home}/.openclaw/openclaw.json"
test -f .amai/onboarding/project-chat-startup-contract.json
assert_startup_contract .amai/onboarding/project-chat-startup-contract.json
test -f .openclaw/AGENTS.md
assert_startup_surface_sha .openclaw/AGENTS.md
assert_contains_all .openclaw/AGENTS.md \
  'AMAI MANAGED STARTUP INSTRUCTIONS v2' \
  'amai_continuity_startup' \
  './scripts/reconnect_local.sh --client openclaw' \
  './scripts/amai_exec.sh bootstrap reconnect --client openclaw --yes'
if openclaw_cli="$(resolve_temp_home_openclaw_cli)"; then
  HOME="${temp_home}" "${openclaw_cli}" mcp list | grep -q 'amai'
  HOME="${temp_home}" "${openclaw_cli}" mcp show amai --json | grep -q 'run_mcp_stdio'
  HOME="${temp_home}" "${openclaw_cli}" agents list --json | jq -e --arg workspace "$(pwd)/.openclaw" '.[] | select(.workspace == $workspace)' >/dev/null
else
  echo "proof_client_lifecycle: OpenClaw CLI missing; skipping CLI-backed registration checks"
fi

HOME="${temp_home}" PATH="${OPENCLAW_PROOF_PATH:-${PATH}}" RUSTUP_HOME="${RUSTUP_HOME}" CARGO_HOME="${CARGO_HOME}" ./scripts/disconnect_local.sh --client openclaw
if openclaw_cli="$(resolve_temp_home_openclaw_cli)"; then
  if HOME="${temp_home}" "${openclaw_cli}" mcp show amai --json >/dev/null 2>&1; then
    echo "proof_client_lifecycle: openclaw server entry still present after disconnect"
    exit 1
  fi
  if HOME="${temp_home}" "${openclaw_cli}" agents list --json | jq -e --arg workspace "$(pwd)/.openclaw" '.[] | select(.workspace == $workspace)' >/dev/null; then
    echo "proof_client_lifecycle: openclaw project agent still present after disconnect"
    exit 1
  fi
fi
if [[ -f .openclaw/AGENTS.md ]]; then
  echo "proof_client_lifecycle: openclaw startup workspace still present after disconnect"
  exit 1
fi

echo "proof_client_lifecycle: ok"

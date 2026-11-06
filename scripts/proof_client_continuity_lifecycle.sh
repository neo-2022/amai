#!/usr/bin/env bash
set -euo pipefail

# Synthetic client lifecycle proof. It exercises ownership, atomic config merge,
# connect/disconnect recovery and workspace binding without launching a real client.
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "${repo_root}"
temp_root="$(mktemp -d /tmp/amai-client-lifecycle-proof-XXXXXX)"
temp_home="${temp_root}/home"
workspace="${temp_root}/workspace"
state_root="${temp_root}/lifecycle-state"
mkdir -p "${temp_home}" "${workspace}"
# Keep the real Rust toolchain/cache available while HOME is redirected for isolation.
real_home="${HOME}"
export CARGO_HOME="${CARGO_HOME:-${real_home}/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-${real_home}/.rustup}"
export HOME="${temp_home}"
export XDG_STATE_HOME="${temp_home}/.local/state"
export AMAI_INSTALL_STATE_PATH="${temp_home}/install_state.json"
export AMAI_CLIENT_LIFECYCLE_HOME="${state_root}"

cleanup() {
  rm -rf "${temp_root}"
}
trap cleanup EXIT

run_connect() {
  cargo run --quiet -- bootstrap onboarding \
    --client opencode \
    --workspace-root "${workspace}" \
    --yes --skip-stack --skip-release-build --client-only >/dev/null
}
run_disconnect() {
  cargo run --quiet -- bootstrap disconnect \
    --client opencode \
    --workspace-root "${workspace}" >/dev/null
}

run_connect
config="${workspace}/opencode.json"
plugin="${workspace}/.opencode/plugins/amai-continuity.js"
registry="${state_root}/client-installs.json"
test -f "${config}"
test -f "${plugin}"
jq -e '.mcp.amai.environment.AMAI_PROJECT_ROOT == "'"${workspace}"'"' "${config}" >/dev/null
jq -e '.installs | length == 1 and .[0].status == "connected" and .[0].workspace_root == "'"${workspace}"'"' "${registry}" >/dev/null

# An unrelated user setting must survive a reconnect without invalidating ownership.
jq '.user_setting = {"preserve": true}' "${config}" > "${config}.tmp"
mv "${config}.tmp" "${config}"
run_connect
jq -e '.user_setting.preserve == true' "${config}" >/dev/null

run_disconnect
jq -e '.user_setting.preserve == true and (.mcp.amai == null)' "${config}" >/dev/null
test ! -e "${plugin}"
test -e "${workspace}/.opencode/plugins/amai-continuity.disabled"
test ! -e "${workspace}/.opencode/plugins/amai-continuity.in-progress"
jq -e '.installs | length == 1 and .[0].status == "disconnected"' "${registry}" >/dev/null

# Reconnect removes the tombstone only after all managed artifacts are restored.
run_connect
test -f "${plugin}"
test ! -e "${workspace}/.opencode/plugins/amai-continuity.disabled"
test ! -e "${workspace}/.opencode/plugins/amai-continuity.in-progress"
jq -e '.user_setting.preserve == true and .mcp.amai.environment.AMAI_PROJECT_ROOT == "'"${workspace}"'"' "${config}" >/dev/null

# A user edit to the managed Amai entry must fail closed and preserve exact bytes.
jq '.mcp.amai.command = ["user-edited-command"]' "${config}" > "${config}.tmp"
mv "${config}.tmp" "${config}"
cp "${config}" "${temp_root}/config.before"
if run_connect > "${temp_root}/expected-failure.log" 2>&1; then
  echo "proof_client_continuity_lifecycle: edited Amai entry was overwritten" >&2
  exit 1
fi
cmp -s "${config}" "${temp_root}/config.before"
grep -q 'differs from the recorded managed entry' "${temp_root}/expected-failure.log"

# A user-global Codex config may bind only one active workspace at a time.
workspace_a="${temp_root}/codex-a"
workspace_b="${temp_root}/codex-b"
mkdir -p "${workspace_a}" "${workspace_b}"
run_codex_connect() {
  local root="$1"
  cargo run --quiet -- bootstrap onboarding \
    --client codex \
    --workspace-root "${root}" \
    --yes --skip-stack --skip-release-build --client-only >/dev/null
}
run_codex_disconnect() {
  local root="$1"
  cargo run --quiet -- bootstrap disconnect \
    --client codex \
    --workspace-root "${root}" >/dev/null
}
run_codex_connect "${workspace_a}"
codex_config="${temp_home}/.codex/config.toml"
test -f "${codex_config}"
grep -Fq "AMAI_PROJECT_ROOT = \"${workspace_a}\"" "${codex_config}"
cp "${codex_config}" "${temp_root}/codex.before"
if run_codex_connect "${workspace_b}" > "${temp_root}/codex-conflict.log" 2>&1; then
  echo "proof_client_continuity_lifecycle: second active Codex workspace was silently rebound" >&2
  exit 1
fi
cmp -s "${codex_config}" "${temp_root}/codex.before"
grep -q 'already bound to another active workspace' "${temp_root}/codex-conflict.log"
run_codex_disconnect "${workspace_a}"
run_codex_connect "${workspace_b}"
grep -Fq "AMAI_PROJECT_ROOT = \"${workspace_b}\"" "${codex_config}"
run_codex_disconnect "${workspace_b}"
test ! -e "${codex_config}"


# Continue uses a workspace-local MCP config and a dedicated always-apply rule.
continue_workspace="${temp_root}/continue-workspace"
mkdir -p "${continue_workspace}/.continue/rules"
printf 'keep Continue rule\n' > "${continue_workspace}/.continue/rules/custom.md"
run_continue_connect() {
  local root="$1"
  cargo run --quiet -- bootstrap onboarding \
    --client continue --workspace-root "${root}" \
    --yes --skip-stack --skip-release-build --client-only >/dev/null
}
run_continue_disconnect() {
  local root="$1"
  cargo run --quiet -- bootstrap disconnect \
    --client continue --workspace-root "${root}" >/dev/null
}
run_continue_connect "${continue_workspace}"
continue_config="${continue_workspace}/.continue/mcpServers/amai.json"
continue_rule="${continue_workspace}/.continue/rules/amai-continuity-startup.md"
test -f "${continue_config}"
test -f "${continue_rule}"
jq -e '.mcpServers.amai.env.AMAI_PROJECT_ROOT == "'"${continue_workspace}"'"' "${continue_config}" >/dev/null
grep -Fq 'alwaysApply: true' "${continue_rule}"
grep -Fq 'amai_continuity_startup' "${continue_rule}"
jq '.user_setting = {"preserve": true}' "${continue_config}" > "${continue_config}.tmp"
mv "${continue_config}.tmp" "${continue_config}"
run_continue_connect "${continue_workspace}"
jq -e '.user_setting.preserve == true and .mcpServers.amai.env.AMAI_PROJECT_ROOT == "'"${continue_workspace}"'"' "${continue_config}" >/dev/null
run_continue_disconnect "${continue_workspace}"
jq -e '.user_setting.preserve == true and (.mcpServers.amai == null)' "${continue_config}" >/dev/null
test ! -e "${continue_rule}"
test "$(cat "${continue_workspace}/.continue/rules/custom.md")" = 'keep Continue rule'
run_continue_connect "${continue_workspace}"
test -f "${continue_rule}"
run_continue_disconnect "${continue_workspace}"

# Cline shares one user-global config across workspaces; it must not silently rebind it.
cline_workspace_a="${temp_root}/cline-a"
cline_workspace_b="${temp_root}/cline-b"
mkdir -p "${cline_workspace_a}/.clinerules" "${cline_workspace_b}/.clinerules"
printf 'keep Cline rule\n' > "${cline_workspace_a}/.clinerules/custom.md"
run_cline_connect() {
  local root="$1"
  cargo run --quiet -- bootstrap onboarding \
    --client cline --workspace-root "${root}" \
    --yes --skip-stack --skip-release-build --client-only >/dev/null
}
run_cline_disconnect() {
  local root="$1"
  cargo run --quiet -- bootstrap disconnect \
    --client cline --workspace-root "${root}" >/dev/null
}
run_cline_connect "${cline_workspace_a}"
cline_config="${temp_home}/.cline/data/settings/cline_mcp_settings.json"
cline_rule_a="${cline_workspace_a}/.clinerules/amai-continuity-startup.md"
test -f "${cline_config}"
test -f "${cline_rule_a}"
jq -e '.mcpServers.amai.env.AMAI_PROJECT_ROOT == "'"${cline_workspace_a}"'"' "${cline_config}" >/dev/null
grep -Fq 'amai_continuity_startup' "${cline_rule_a}"
jq '.user_setting = {"preserve": true}' "${cline_config}" > "${cline_config}.tmp"
mv "${cline_config}.tmp" "${cline_config}"
cp "${cline_config}" "${temp_root}/cline.before"
if run_cline_connect "${cline_workspace_b}" > "${temp_root}/cline-conflict.log" 2>&1; then
  echo "proof_client_continuity_lifecycle: second active Cline workspace was silently rebound" >&2
  exit 1
fi
cmp -s "${cline_config}" "${temp_root}/cline.before"
grep -q 'already bound to another active workspace' "${temp_root}/cline-conflict.log"
run_cline_disconnect "${cline_workspace_a}"
jq -e '.user_setting.preserve == true and (.mcpServers.amai == null)' "${cline_config}" >/dev/null
test ! -e "${cline_rule_a}"
test "$(cat "${cline_workspace_a}/.clinerules/custom.md")" = 'keep Cline rule'
run_cline_connect "${cline_workspace_b}"
jq -e '.user_setting.preserve == true and .mcpServers.amai.env.AMAI_PROJECT_ROOT == "'"${cline_workspace_b}"'"' "${cline_config}" >/dev/null
run_cline_disconnect "${cline_workspace_b}"
jq -e '.user_setting.preserve == true and (.mcpServers.amai == null)' "${cline_config}" >/dev/null
echo "proof_client_continuity_lifecycle: ok"

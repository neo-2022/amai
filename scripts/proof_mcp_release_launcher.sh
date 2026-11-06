#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp_root="$(mktemp -d /tmp/amai-release-launcher-proof.XXXXXX)"
cleanup() { rm -rf "${tmp_root}"; }
trap cleanup EXIT

mkdir -p "${tmp_root}/home/.local/share/amai/current" "${tmp_root}/repo/scripts"
cp "${repo_root}/scripts/run_mcp_release_stdio.sh" "${tmp_root}/repo/scripts/run_mcp_release_stdio.sh"
chmod +x "${tmp_root}/repo/scripts/run_mcp_release_stdio.sh"
cat >"${tmp_root}/repo/scripts/load_env.sh" <<'EOF'
export AMAI_TEST_LOADER_RAN=1
EOF
cat >"${tmp_root}/home/.local/share/amai/current/amai" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
printf 'pwd=%s\nargs=%s\nagent=%s\nproject=%s\nloader=%s\n' \
  "$PWD" "$*" "${AMAI_AGENT_CODE:-}" "${AMAI_PROJECT_ROOT:-}" "${AMAI_TEST_LOADER_RAN:-}" \
  >"${AMAI_TEST_MARKER:?}"
EOF
chmod +x "${tmp_root}/home/.local/share/amai/current/amai"

marker="${tmp_root}/result.txt"
HOME="${tmp_root}/home" \
AMAI_TEST_MARKER="${marker}" \
AMAI_AGENT_CODE="amai-mcp-v1-codex" \
AMAI_PROJECT_ROOT="${tmp_root}/repo" \
  "${tmp_root}/repo/scripts/run_mcp_release_stdio.sh"

grep -Fxq "pwd=${tmp_root}/repo" "${marker}"
grep -Fxq 'args=mcp serve' "${marker}"
grep -Fxq 'agent=amai-mcp-v1-codex' "${marker}"
grep -Fxq "project=${tmp_root}/repo" "${marker}"
grep -Fxq 'loader=1' "${marker}"

rm -f "${tmp_root}/home/.local/share/amai/current/amai"
if HOME="${tmp_root}/home" \
  "${tmp_root}/repo/scripts/run_mcp_release_stdio.sh" \
  >"${tmp_root}/missing.out" 2>&1; then
  echo 'FAIL: launcher accepted a missing release binary' >&2
  exit 1
fi
grep -q 'verified release binary is unavailable' "${tmp_root}/missing.out"

echo 'PASS: release launcher preserves client identity/project scope, loads the selected repo env, invokes only <verified-binary> mcp serve, and fails closed when release is absent.'

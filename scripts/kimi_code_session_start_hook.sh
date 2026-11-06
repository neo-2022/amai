#!/usr/bin/env bash
# Stable, project-neutral Amai Kimi Code SessionStart dispatcher.
# Fail-open for the client; ambiguous/unregistered projects are a no-op.
set -u
payload="$(cat)"
command -v jq >/dev/null 2>&1 || exit 0
command -v realpath >/dev/null 2>&1 || exit 0
session_id="$(printf '%s' "$payload" | jq -er '.session_id | strings | select(test("^[A-Za-z0-9._:-]{1,200}$"))' 2>/dev/null)" || exit 0
cwd="$(printf '%s' "$payload" | jq -er '.cwd | strings | select(startswith("/"))' 2>/dev/null)" || exit 0
[ -d "$cwd" ] || exit 0
cwd="$(realpath -e -- "$cwd" 2>/dev/null)" || exit 0

kimi_home="${KIMI_CODE_HOME:-${HOME:-}/.kimi-code}"
[ -n "$kimi_home" ] || exit 0
[ -d "$kimi_home" ] || exit 0
[ ! -L "$kimi_home" ] || exit 0
for global_marker in "$kimi_home/amai-session-hook.disabled" "$kimi_home/amai-continuity.disabled" "$kimi_home/amai-continuity.in-progress"; do
  [ ! -L "$global_marker" ] || exit 0
  [ ! -e "$global_marker" ] || exit 0
done
registry="$kimi_home/amai-workspaces.json"
[ -f "$registry" ] || exit 0
[ ! -L "$registry" ] || exit 0
jq -e '(.schema_version == 1) and (.workspaces | type == "array")' "$registry" >/dev/null 2>&1 || exit 0

# Find the closest structural boundary, if one still exists on disk.
fs_boundary=""
probe="$cwd"
while :; do
  if [ -d "$probe/.kimi-code" ] || [ -e "$probe/.git" ]; then
    fs_boundary="$probe"
    break
  fi
  parent="$(dirname -- "$probe")"
  [ "$parent" != "$probe" ] || break
  probe="$parent"
done

# Also find the closest registered workspace, including inactive entries. This
# preserves a deleted non-Git workspace boundary and prevents parent fallthrough.
registered_record="$(jq -c --arg cwd "$cwd" '
  [.workspaces[]? | select(.workspace_root | type == "string")
    | select(.workspace_root as $root | ($cwd == $root or ($cwd | startswith($root + "/"))))]
  | sort_by(.workspace_root | length) | last // empty
' "$registry" 2>/dev/null)" || exit 0
registered_root="$(printf '%s' "$registered_record" | jq -er '.workspace_root | strings | select(startswith("/"))' 2>/dev/null)" || registered_root=""

selected_root="$registered_root"
if [ -n "$fs_boundary" ]; then
  if [ -z "$registered_root" ] || [ "${#fs_boundary}" -gt "${#registered_root}" ]; then
    selected_root="$fs_boundary"
  fi
fi
[ -n "$selected_root" ] || exit 0
[ ! -L "$selected_root/.kimi-code" ] || exit 0
selected_root="$(realpath -e -- "$selected_root" 2>/dev/null)" || exit 0
case "$cwd" in
  "$selected_root"|"$selected_root"/*) ;;
  *) exit 0 ;;
esac

# Exactly one registry record must own the selected boundary.
records="$(jq -c --arg root "$selected_root" '[.workspaces[]? | select(.workspace_root == $root)]' "$registry" 2>/dev/null)" || exit 0
[ "$(printf '%s' "$records" | jq -r 'length' 2>/dev/null)" = "1" ] || exit 0
record="$(printf '%s' "$records" | jq -c '.[0]')" || exit 0
[ "$(printf '%s' "$record" | jq -r '.active == true')" = "true" ] || exit 0
for workspace_marker in "$selected_root/.kimi-code/amai-continuity.disabled" "$selected_root/.kimi-code/amai-continuity.in-progress"; do
  [ ! -L "$workspace_marker" ] || exit 0
  [ ! -e "$workspace_marker" ] || exit 0
done

config="$selected_root/.kimi-code/mcp.json"
[ -f "$config" ] || exit 0
[ ! -L "$config" ] || exit 0
jq -e '(.mcpServers | type == "object") and (.mcpServers.amai | type == "object")' "$config" >/dev/null 2>&1 || exit 0
script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)" || exit 0
startup="$script_dir/continuity_startup.sh"
[ -x "$startup" ] || exit 0
AMAI_PLATFORM_THREAD_ID="$session_id" "$startup" --repo-root "$selected_root" --namespace continuity --token-source-kind live_continuity_startup --json >/dev/null 2>&1 || true
exit 0

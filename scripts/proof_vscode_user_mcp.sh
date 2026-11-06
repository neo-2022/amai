#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
tmp_home="$(mktemp -d)"
trap 'rm -rf "$tmp_home"' EXIT
mkdir -p "$tmp_home/.config/Code/User" "$tmp_home/.config/VSCodium/User"

cat >"$tmp_home/.config/Code/User/mcp.json" <<'JSON'
{
  "servers": {
    "other-server": {
      "type": "stdio",
      "command": "/usr/bin/example",
      "args": []
    }
  }
}
JSON

HOME="$tmp_home" AMAI_FORCE_VSCODE_MCP_CONFIG=1 "$repo_root/scripts/install_vscode_user_mcp.sh" >"$tmp_home/install.log" 2>&1
python3 - "$tmp_home/.config/Code/User/mcp.json" "$repo_root" <<'PY'
import json
import pathlib
import sys

payload = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
assert "other-server" in payload["servers"], "existing MCP server was not preserved"
amai = payload["servers"]["amai"]
assert amai["command"] == str(pathlib.Path(sys.argv[2]) / "scripts/run_mcp_stdio.sh")
assert amai["cwd"] == sys.argv[2]
assert amai["env"]["AMAI_AGENT_CODE"]
PY

printf '{invalid-json\n' >"$tmp_home/.config/Code/User/mcp.json"
if HOME="$tmp_home" AMAI_FORCE_VSCODE_MCP_CONFIG=1 "$repo_root/scripts/install_vscode_user_mcp.sh" >"$tmp_home/invalid.log" 2>&1; then
  echo "installer unexpectedly overwrote invalid user MCP JSON" >&2
  exit 1
fi
grep -q "refusing to overwrite invalid user MCP config" "$tmp_home/invalid.log"
grep -q '^{invalid-json$' "$tmp_home/.config/Code/User/mcp.json"

echo "proof_vscode_user_mcp: ok"

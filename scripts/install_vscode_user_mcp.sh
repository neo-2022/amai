#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
command_path="$repo_root/scripts/run_mcp_stdio.sh"
force_vscode="$(printenv AMAI_FORCE_VSCODE_MCP_CONFIG 2>/dev/null || echo 0)"
installed_any=0

write_mcp() {
  local output="$1"
  local agent_key="$2"
  mkdir -p "$(dirname "$output")"
  python3 - "$output" "$command_path" "$repo_root" "$agent_key" <<'PY'
import json
import os
import pathlib
import re
import sys
import tempfile

output = pathlib.Path(sys.argv[1])
command_path = sys.argv[2]
repo_root = pathlib.Path(sys.argv[3])
agent_key = sys.argv[4]
manifest_text = (repo_root / "config/client_targets.toml").read_text(encoding="utf-8")
client_section = re.search(r"(?ms)^\[clients\." + re.escape(agent_key) + r"\]\s*(.*?)(?=^\[|\Z)", manifest_text)
if client_section is None:
    raise SystemExit(f"config/client_targets.toml is missing [clients.{agent_key}]")
agent_match = re.search(r'(?m)^agent_code\s*=\s*"([^"]+)"\s*$', client_section.group(1))
if agent_match is None:
    raise SystemExit(f"config/client_targets.toml is missing clients.{agent_key}.agent_code")
agent_code = agent_match.group(1)

payload = {"servers": {}}
if output.exists():
    try:
        payload = json.loads(output.read_text(encoding="utf-8"))
    except Exception as error:
        raise SystemExit(f"refusing to overwrite invalid user MCP config {output}: {error}")
if not isinstance(payload, dict):
    raise SystemExit(f"refusing to overwrite non-object user MCP config {output}")
servers = payload.get("servers", {})
if not isinstance(servers, dict):
    raise SystemExit(f"refusing to overwrite user MCP config with non-object 'servers': {output}")

servers["amai"] = {
    "type": "stdio",
    "command": command_path,
    "args": [],
    "cwd": str(repo_root),
    "env": {"AMAI_AGENT_CODE": agent_code},
}
payload["servers"] = servers

output.parent.mkdir(parents=True, exist_ok=True)
fd, temp_name = tempfile.mkstemp(prefix=output.name + ".tmp-", dir=output.parent)
try:
    with os.fdopen(fd, "w", encoding="utf-8") as handle:
        json.dump(payload, handle, ensure_ascii=False, indent=2)
        handle.write("\n")
        handle.flush()
        os.fsync(handle.fileno())
    os.replace(temp_name, output)
    directory_fd = os.open(output.parent, os.O_RDONLY)
    try:
        os.fsync(directory_fd)
    finally:
        os.close(directory_fd)
except Exception:
    try:
        os.unlink(temp_name)
    except OSError:
        pass
    raise
print(f"Amai MCP user config ensured: {output}")
PY
}

if [[ "$force_vscode" == "1" || -x "$(command -v code 2>/dev/null || true)" || -d "$HOME/.config/Code/User" ]]; then
  write_mcp "$HOME/.config/Code/User/mcp.json" vscode
  installed_any=1
fi
if [[ -x "$(command -v codium 2>/dev/null || true)" || -d "$HOME/.config/VSCodium/User" ]]; then
  write_mcp "$HOME/.config/VSCodium/User/mcp.json" vscode
  installed_any=1
fi
if [[ -x "$(command -v code-oss 2>/dev/null || true)" || -d "$HOME/.vscode-oss/User" ]]; then
  write_mcp "$HOME/.vscode-oss/User/mcp.json" vscode
  installed_any=1
fi

if [[ "$installed_any" == "0" ]]; then
  echo "No VS Code-compatible client detected; no user MCP config was changed"
fi

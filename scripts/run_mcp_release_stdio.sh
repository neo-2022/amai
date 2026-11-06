#!/usr/bin/env bash
set -euo pipefail

# Release-bound local MCP launcher for installed clients.
# Keep run_mcp_stdio.sh as the development launcher; this one deliberately fails closed
# instead of compiling or falling back to an old checkout when the verified release is absent.
script_repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
repo_root="${script_repo_root}"
release_binary="${HOME}/.local/share/amai/current/amai"

if [[ ! -d "${repo_root}" || ! -r "${repo_root}/scripts/load_env.sh" ]]; then
  printf 'Amai release MCP launcher: invalid repository root: %s\n' "${repo_root}" >&2
  exit 2
fi
if [[ ! -x "${release_binary}" ]]; then
  printf 'Amai release MCP launcher: verified release binary is unavailable: %s\n' "${release_binary}" >&2
  exit 127
fi

cd "${repo_root}"
source "${repo_root}/scripts/load_env.sh"
exec "${release_binary}" mcp serve

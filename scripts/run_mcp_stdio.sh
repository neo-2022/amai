#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${repo_root}"
unset AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY
log_file="${AMAI_MCP_DEBUG_LOG:-/tmp/amai_mcp_debug.log}"
printf '[%s] --- MCP STARTUP DEBUG ---\n' "$(date)" >>"${log_file}" 2>/dev/null || true
source ./scripts/load_env.sh

# Allow a one-shot, explicitly selected binary for controlled native-session
# recovery. If this override is present but invalid, fail closed rather than
# falling back to cargo run or an older binary.
if [[ -n "${AMAI_EXEC_BINARY_PATH:-}" ]]; then
  if [[ "${AMAI_EXEC_BINARY_PATH}" != /* || ! -f "${AMAI_EXEC_BINARY_PATH}" || ! -x "${AMAI_EXEC_BINARY_PATH}" ]]; then
    printf 'AMAI_EXEC_BINARY_PATH must be an absolute path to an executable file: %s\n' "${AMAI_EXEC_BINARY_PATH}" >&2
    exit 127
  fi
  exec "${AMAI_EXEC_BINARY_PATH}" mcp serve
fi

./scripts/cleanup_mcp_orphans.sh "${repo_root}" >/dev/null 2>&1 || true

if command -v cargo >/dev/null 2>&1; then
  exec cargo run --release --quiet -- mcp serve
fi

if [[ -x ./target/release/amai ]]; then
  exec ./target/release/amai mcp serve
fi

printf 'Amai MCP runner requires cargo or ./target/release/amai binary\n' >&2
exit 1

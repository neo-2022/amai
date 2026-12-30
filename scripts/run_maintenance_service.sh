#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"
unset AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY
source ./scripts/load_env.sh

if [[ "${AMI_REQUIRE_QDRANT_API_KEY:-0}" == "1" ]]; then
  bash ./scripts/verify_qdrant_authenticated_runtime.sh
fi

export PATH="$HOME/.local/bin:$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:$PATH"

# The release symlink is the single deployment pointer shared with the observe service.
# This makes release rollback effective for maintenance too, rather than leaving it on a stale
# target/release binary after the observe process has been switched.
release_binary="$HOME/.local/share/amai/current/amai"
if [[ -x "$release_binary" ]]; then
  exec "$release_binary" maintenance serve
fi
exec ./scripts/amai_exec.sh maintenance serve

#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"
source ./scripts/load_env.sh

export PATH="$HOME/.local/bin:$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:$PATH"

# The release symlink is the single deployment pointer shared with the observe service.
# This makes release rollback effective for maintenance too, rather than leaving it on a stale
# target/release binary after the observe process has been switched.
release_binary="$HOME/.local/share/amai/current/amai"
if [[ -x "$release_binary" ]]; then
  exec "$release_binary" maintenance serve
fi
exec ./scripts/amai_exec.sh maintenance serve

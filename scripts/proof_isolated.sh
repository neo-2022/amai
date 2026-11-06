#!/usr/bin/env bash
# Canonical, fail-closed entrypoint for explicitly registered Amai proof scripts only.
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ $# -ne 1 || ! "$1" =~ ^[a-zA-Z0-9][a-zA-Z0-9_.-]{0,79}$ ]]; then
  echo "BLOCKED: usage: scripts/proof_isolated.sh <registered-proof-entry-name>" >&2
  exit 78
fi

# Caller supplies only a manifest identifier, never a path or an arbitrary command.
exec /usr/bin/python3 scripts/canonical_proof_runner.py --kind proof_script --entry "$1"

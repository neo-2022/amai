#!/usr/bin/env bash
# Canonical, fail-closed entrypoint for registered Amai Cargo test suites only.
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ $# -ne 1 || ! "$1" =~ ^[a-zA-Z0-9][a-zA-Z0-9_.-]{0,79}$ ]]; then
  echo "BLOCKED: usage: scripts/test_isolated.sh <registered-cargo-entry-name>" >&2
  exit 78
fi

# Caller supplies only a manifest identifier; Cargo args, DSNs and child commands
# can never be passed through this compatibility wrapper.
exec /usr/bin/python3 scripts/canonical_proof_runner.py --kind cargo_test --entry "$1"

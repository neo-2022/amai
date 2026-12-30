#!/usr/bin/env bash
# Owner-authorized local-only unit checks for indexer, Edge Cache and retrieval helpers.
# This is NOT an integration/proof runner and must never be used for DB/service tests.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OWNER_HOME="${HOME:?HOME must identify the invoking OS user}"
CARGO_HOME_DIR="${CARGO_HOME:-$OWNER_HOME/.cargo}"
RUSTUP_HOME_DIR="${RUSTUP_HOME:-$OWNER_HOME/.rustup}"
CARGO="$CARGO_HOME_DIR/bin/cargo"
RUSTUP="$CARGO_HOME_DIR/bin/rustup"
SYSTEMD_RUN="$(command -v systemd-run || true)"
ENV_BIN="$(command -v env || true)"
SED_BIN="$(command -v sed || true)"
AWK_BIN="$(command -v awk || true)"

[[ -x "$CARGO" && -x "$RUSTUP" ]] || { echo "BLOCKED: pinned Cargo/Rustup executables are missing" >&2; exit 78; }
[[ -n "$SYSTEMD_RUN" && -n "$ENV_BIN" && -n "$SED_BIN" && -n "$AWK_BIN" ]] || {
  echo "BLOCKED: systemd-run/env/sed are required for local resource and environment isolation" >&2
  exit 78
}

RUSTUP_TOOLCHAIN_NAME="$(cd "$ROOT" && "$RUSTUP" show active-toolchain | "$AWK_BIN" 'NR == 1 {print $1}')"
[[ "$RUSTUP_TOOLCHAIN_NAME" =~ ^[A-Za-z0-9._+-]+$ ]] || { echo "BLOCKED: active Rust toolchain name is invalid" >&2; exit 78; }
ORT_REL="$("$SED_BIN" -nE 's/.*ORT_LIB_LOCATION[[:space:]]*=[[:space:]]*\{[[:space:]]*value[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' "$ROOT/.cargo/config.toml" | head -n 1)"
[[ "$ORT_REL" == third_party/onnxruntime/* ]] || {
  echo "BLOCKED: Cargo config does not pin the expected in-repository ONNX Runtime path" >&2
  exit 78
}
ORT_LIB="$ROOT/$ORT_REL"
[[ -d "$ORT_LIB" ]] || { echo "BLOCKED: pinned ONNX Runtime directory is missing" >&2; exit 78; }

TMP_HOME="$(mktemp -d /tmp/amai-indexer-unit-home.XXXXXX)"
mkdir -p "$TMP_HOME/tmp"
trap 'rm -rf "$TMP_HOME"' EXIT
cd /tmp

run_filter() {
  local filter="$1"
  "$SYSTEMD_RUN" --user --scope --quiet \
    -p CPUQuota=300% \
    -p MemoryHigh=6442450944 \
    -p MemoryMax=8589934592 \
    -p MemorySwapMax=0 \
    "$ENV_BIN" -i \
      HOME="$TMP_HOME" \
      PATH="$CARGO_HOME_DIR/bin:/usr/bin:/bin" \
      CARGO_HOME="$CARGO_HOME_DIR" \
      RUSTUP_HOME="$RUSTUP_HOME_DIR" \
      RUSTUP_TOOLCHAIN="$RUSTUP_TOOLCHAIN_NAME" \
      CARGO_TARGET_DIR="$ROOT/target" \
      CARGO_BUILD_JOBS=1 \
      CARGO_NET_OFFLINE=true \
      TMPDIR="$TMP_HOME/tmp" \
      ORT_LIB_LOCATION="$ORT_LIB" \
      "$CARGO" \
        --offline \
        --config "source.crates-io.replace-with=\"vendored-sources\"" \
        --config "source.vendored-sources.directory=\"$ROOT/vendor\"" \
        test --quiet --locked --manifest-path "$ROOT/Cargo.toml" --bin amai "$filter"
}

# Fixed allowlist: every selected test is a pure function/temporary-filesystem test.
# No DB, Qdrant, network, project store, or production credentials are available.
run_filter "embedding_thread_budget_tests"
run_filter "embedding_batches_are_bounded_by_chunk_count_and_bytes"
run_filter "embedding_token_budget_splits_chunks_on_utf8_boundaries_and_keeps_source_spans"
run_filter "embedding_byte_budget_splits_large_ast_chunks_before_tokenization"
run_filter "edge_cache::tests"
run_filter "semantic_qdrant_candidate_limit_uses_bounded_geometric_overfetch"
run_filter "unchanged_source_repairs_edge_cache_revision_without_reindexing"
run_filter "source_hash_rejects_files_larger_than_analysis_budget"
run_filter "snapshot_inventory_has_a_hard_metadata_budget"
run_filter "atomic_json_state_write_streams_and_syncs_replacements"
run_filter "automatic_maintenance_schedule_loads_validated_defaults"
run_filter "protected_context_pack_payload_cache_is_disabled_for_all_callers"

echo "PASS: all allowlisted indexer/Edge Cache/retrieval/maintenance pure unit-test filters"

#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
bash ./scripts/ensure_runtime_credentials.sh
unset AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY
source ./scripts/load_env.sh
docker_bin="./scripts/docker_wrapper.sh"

export PATH="${HOME}/.local/bin:${HOME}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:${PATH:-}"

resolve_cargo_bin() {
  if [[ -x "./scripts/resolve_cargo.sh" ]]; then
    ./scripts/resolve_cargo.sh
    return 0
  fi
  printf 'cargo\n'
}

resolve_rustc_bin() {
  if [[ -x "./scripts/resolve_rustc.sh" ]]; then
    ./scripts/resolve_rustc.sh
    return 0
  fi
  printf 'rustc\n'
}

binary_is_fresh() {
  local binary="$1"
  [[ -x "$binary" ]] || return 1
  local candidate
  for candidate in Cargo.toml Cargo.lock; do
    if [[ -f "$candidate" && "$candidate" -nt "$binary" ]]; then
      return 1
    fi
  done
  local path newer_path
  for path in src sql; do
    [[ -e "$path" ]] || continue
    # A failed freshness scan must never make a stale binary look current.
    if ! newer_path="$(find "$path" -type f -newer "$binary" -print -quit 2>/dev/null)"; then
      printf 'Amai could not verify binary freshness under %s; refusing to trust the existing binary\n' "$path" >&2
      return 1
    fi
    [[ -z "$newer_path" ]] || return 1
  done
  return 0
}

compact_release_binary_is_fresh() {
  binary_is_fresh "./target/release/amai-bootstrap"
}

compact_debug_binary_is_fresh() {
  binary_is_fresh "./target/debug/amai-bootstrap"
}

release_binary_is_fresh() {
  binary_is_fresh "./target/release/amai"
}

debug_binary_is_fresh() {
  binary_is_fresh "./target/debug/amai"
}

run_bootstrap_stack() {
  local cargo_bin
  cargo_bin="$(resolve_cargo_bin)"
  local rustc_bin
  rustc_bin="$(resolve_rustc_bin)"

  if compact_release_binary_is_fresh; then
    exec ./target/release/amai-bootstrap stack
  fi
  if compact_debug_binary_is_fresh; then
    exec ./target/debug/amai-bootstrap stack
  fi
  if release_binary_is_fresh; then
    exec ./target/release/amai bootstrap stack
  fi
  if debug_binary_is_fresh; then
    exec ./target/debug/amai bootstrap stack
  fi

  exec env RUSTC="${rustc_bin}" "${cargo_bin}" run --quiet --bin amai-bootstrap -- stack
}

if command -v systemctl >/dev/null 2>&1 && systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
  echo "BLOCKED: maintenance/indexing is active; the authenticated stack transition is reserved for the guarded release cutover" >&2
  exit 1
fi
./scripts/prepare_stack_runtime.sh
if [[ "${AMI_REQUIRE_QDRANT_API_KEY:-0}" == "1" ]]; then
  "${docker_bin}" compose --env-file .env -f compose.yaml -f compose.qdrant-auth.yaml up -d --remove-orphans
else
  "${docker_bin}" compose --env-file .env -f compose.yaml up -d --remove-orphans
fi
run_bootstrap_stack
if [[ "${AMI_REQUIRE_QDRANT_API_KEY:-0}" == "1" ]]; then
  bash ./scripts/verify_qdrant_authenticated_runtime.sh
fi

#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
# Proof helpers execute local Python probes. Do not let their bytecode caches mutate
# the source-tree fingerprint after the manifest has been sealed.
export PYTHONDONTWRITEBYTECODE=1
# Never allow an isolated proof process to inherit production PostgreSQL/Qdrant credentials.
unset AMI_POSTGRES_DSN AMI_APP_POSTGRES_DSN AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY DATABASE_URL PGPASSWORD
export PATH="$HOME/.cargo/bin:/usr/bin:/bin"

for command_name in docker ss pg_isready psql curl sha256sum flock socat; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'ERROR: required command not found: %s\n' "$command_name" >&2
    exit 2
  }
done

PG_NAME="amai-point-id-proof-postgres"
QDRANT_NAME="amai-point-id-proof-qdrant"
PG_PORT=5432
PG_HOST_PORT=55433
QDRANT_GRPC_PORT=6334
QDRANT_HTTP_PORT=6333
QDRANT_GRPC_HOST_PORT=56335
QDRANT_HTTP_HOST_PORT=56336
FAILURE_PORT=56337
CANCEL_PORT=56338
PASSWORD='amai-point-id-proof-only'
APP_USER='ami_app'
APP_PASSWORD='amai-point-id-proof-app-only'
TEST_REPO_ROOT=""
RUN_ID="$(date -u +%Y%m%dT%H%M%S%N)"
NETWORK="amai-point-id-proof-network-${RUN_ID}"
PG_IMAGE_ID="$(docker image inspect --format '{{.Id}}' postgres:16)"
QDRANT_IMAGE_ID="$(docker image inspect --format '{{.Id}}' qdrant/qdrant:v1.17.0)"
PG_IMAGE_DIGEST="$(docker image inspect --format '{{join .RepoDigests ","}}' postgres:16)"
QDRANT_IMAGE_DIGEST="$(docker image inspect --format '{{join .RepoDigests ","}}' qdrant/qdrant:v1.17.0)"
DSN=""
APP_DSN=""
QDRANT_URL=""
PG_IP=""
QDRANT_IP=""
ARTIFACT_DIR="$ROOT/target/qdrant-point-id-proof/$RUN_ID"
mkdir -p "$ARTIFACT_DIR"
TEST_REPO_ROOT="$ARTIFACT_DIR/test-repo-root"
CREATED_PG=0
CREATED_QDRANT=0
CREATED_NETWORK=0
PG_PROXY_PID=""
QDRANT_GRPC_PROXY_PID=""
QDRANT_HTTP_PROXY_PID=""

cleanup() {
  for pid in "$PG_PROXY_PID" "$QDRANT_GRPC_PROXY_PID" "$QDRANT_HTTP_PROXY_PID"; do
    if [[ -n "$pid" ]]; then
      kill "$pid" >/dev/null 2>&1 || true
      wait "$pid" 2>/dev/null || true
    fi
  done
  for container in "$PG_NAME" "$QDRANT_NAME"; do
    if [[ "$container" == "$PG_NAME" && "$CREATED_PG" != 1 ]] ||
       [[ "$container" == "$QDRANT_NAME" && "$CREATED_QDRANT" != 1 ]]; then
      continue
    fi
    if docker inspect "$container" >/dev/null 2>&1; then
      docker inspect --format 'name={{.Name}} status={{.State.Status}} exit_code={{.State.ExitCode}} oom_killed={{.State.OOMKilled}} error={{.State.Error}} restart_count={{.RestartCount}} finished_at={{.State.FinishedAt}} memory_limit={{.HostConfig.Memory}} nano_cpus={{.HostConfig.NanoCpus}}' "$container" \
        >> "$ARTIFACT_DIR/container-diagnostics.txt" 2>&1 || true
      docker logs --timestamps "$container" > "$ARTIFACT_DIR/${container}.log" 2>&1 || true
      docker stats --no-stream --format 'container={{.Name}} cpu={{.CPUPerc}} memory={{.MemUsage}} memory_pct={{.MemPerc}} net={{.NetIO}} block={{.BlockIO}} pids={{.PIDs}}' "$container" \
        >> "$ARTIFACT_DIR/container-diagnostics.txt" 2>&1 || true
    fi
  done
  [[ "$CREATED_PG" == 1 ]] && docker rm -f "$PG_NAME" >/dev/null 2>&1 || true
  [[ "$CREATED_QDRANT" == 1 ]] && docker rm -f "$QDRANT_NAME" >/dev/null 2>&1 || true
  [[ "$CREATED_NETWORK" == 1 ]] && docker network rm "$NETWORK" >/dev/null 2>&1 || true
}
trap cleanup EXIT INT TERM

if docker ps -a --format '{{.Names}}' | grep -Fxq "$PG_NAME" ||
   docker ps -a --format '{{.Names}}' | grep -Fxq "$QDRANT_NAME"; then
  printf 'ERROR: refusing to reuse an existing proof container name\n' >&2
  exit 2
fi
if docker network inspect "$NETWORK" >/dev/null 2>&1; then
  printf 'ERROR: refusing to reuse an existing proof network\n' >&2
  exit 2
fi
for port in "$FAILURE_PORT" "$CANCEL_PORT"; do
  if ss -ltnH "sport = :$port" | grep -q .; then
    printf 'ERROR: proof port %s is already listening; refusing to interfere\n' "$port" >&2
    exit 2
  fi
done
for port in "$PG_HOST_PORT" "$QDRANT_GRPC_HOST_PORT" "$QDRANT_HTTP_HOST_PORT"; do
  if ss -ltnH "sport = :$port" | grep -q .; then
    printf 'ERROR: dedicated disposable loopback proxy port %s is already listening; refusing to interfere\n' "$port" >&2
    exit 2
  fi
done

start_loopback_proxy() {
  local local_port="$1" target_ip="$2" target_port="$3" label="$4" pid=""
  socat "TCP-LISTEN:${local_port},bind=127.0.0.1,reuseaddr,fork" "TCP:${target_ip}:${target_port}" \
    > "$ARTIFACT_DIR/${label}-loopback-proxy.log" 2>&1 &
  pid=$!
  for _ in $(seq 1 30); do
    if ss -ltnH "sport = :$local_port" | grep -q .; then
      case "$label" in
        postgres) PG_PROXY_PID="$pid" ;;
        qdrant-grpc) QDRANT_GRPC_PROXY_PID="$pid" ;;
        qdrant-http) QDRANT_HTTP_PROXY_PID="$pid" ;;
      esac
      return 0
    fi
    if ! kill -0 "$pid" 2>/dev/null; then
      printf 'ERROR: %s loopback proxy exited before listening on %s\n' "$label" "$local_port" >&2
      return 1
    fi
    sleep 0.1
  done
  kill "$pid" >/dev/null 2>&1 || true
  wait "$pid" 2>/dev/null || true
  printf 'ERROR: %s loopback proxy did not bind %s\n' "$label" "$local_port" >&2
  return 1
}

{
  printf 'run_id=%s\n' "$RUN_ID"
  printf 'started_utc=%s\n' "$(date -u -Is)"
  source_tree_sha256="$( { git rev-parse HEAD && git diff --binary HEAD -- src sql config scripts vendor .cargo Cargo.toml Cargo.lock build.rs .env.example && git ls-files -z -o --exclude-standard -- src sql config scripts vendor .cargo build.rs .env.example | xargs -0 -r sha256sum; } | sha256sum | awk '{print $1}')"
  printf 'source_tree_sha256=%s\n' "$source_tree_sha256"
  printf 'postgres_image_id=%s\npostgres_repo_digest=%s\n' "$PG_IMAGE_ID" "$PG_IMAGE_DIGEST"
  printf 'qdrant_image_id=%s\nqdrant_repo_digest=%s\n' "$QDRANT_IMAGE_ID" "$QDRANT_IMAGE_DIGEST"
  printf 'network=%s\nnetwork_internal=true\nexternal_route=none\n' "$NETWORK"
  printf 'postgres_container_port=%s host_loopback_proxy=127.0.0.1:%s\n' "$PG_PORT" "$PG_HOST_PORT"
  printf 'qdrant_grpc_container_port=%s host_loopback_proxy=127.0.0.1:%s\n' "$QDRANT_GRPC_PORT" "$QDRANT_GRPC_HOST_PORT"
  printf 'qdrant_http_container_port=%s host_loopback_proxy=127.0.0.1:%s\n' "$QDRANT_HTTP_PORT" "$QDRANT_HTTP_HOST_PORT"
  printf 'container_limits=cpu:2,memory:3g,swap:0,pids:512\n'
  printf 'failure_injection_port=%s (must remain closed)\n' "$FAILURE_PORT"
  printf 'cancellation_stub_port=%s (bound only during test)\n' "$CANCEL_PORT"
  printf '\n--- rust ---\n'
  rustc -Vv
  cargo -V
  printf '\n--- host ---\n'
  uname -a
  lscpu 2>/dev/null || true
  free -b 2>/dev/null || true
  printf 'cgroup_memory_max='
  cat /sys/fs/cgroup/memory.max 2>/dev/null || true
  printf 'cgroup_cpu_max='
  cat /sys/fs/cgroup/cpu.max 2>/dev/null || true
  printf '\n--- source hashes ---\n'
  sha256sum Cargo.toml Cargo.lock vendor/qdrant-client-1.17.0/Cargo.toml vendor/qdrant-client-1.17.0/proto/points.proto vendor/qdrant-client-1.17.0/src/builders/upsert_points_builder.rs vendor/qdrant-client-1.17.0/src/builders/get_points_builder.rs src/config.rs src/indexer.rs src/qdrant.rs src/memory_vectors.rs src/postgres.rs src/postgres/postgres_project_support.rs src/postgres/postgres_bootstrap_runtime.rs sql/000_bootstrap.sql config/observability.toml scripts/proof_qdrant_point_id_integrity.sh scripts/test_local_indexer_unit.sh scripts/verify_qdrant_point_id_writer_deployment.sh scripts/amai_release.sh
  printf 'git_head=%s\n' "$(git rev-parse HEAD)"
  printf 'source_sha256=%s\n' "$( { git rev-parse HEAD && git diff --binary HEAD -- src sql config scripts vendor .cargo Cargo.toml Cargo.lock build.rs .env.example && git ls-files -z -o --exclude-standard -- src sql config scripts vendor .cargo build.rs .env.example | xargs -0 -r sha256sum; } | sha256sum | cut -d' ' -f1)"
} > "$ARTIFACT_DIR/proof-manifest.txt"

printf 'Starting disposable PostgreSQL and Qdrant containers on an internal-only network...\n'
docker network create --internal "$NETWORK" >/dev/null
CREATED_NETWORK=1
[[ "$(docker network inspect --format '{{.Internal}}' "$NETWORK")" == "true" ]] || {
  printf 'ERROR: Docker did not create an internal-only proof network\n' >&2
  exit 1
}
docker run -d --name "$PG_NAME" --network "$NETWORK" \
  --cpus 2 --memory 3g --memory-swap 3g --pids-limit 512 \
  --tmpfs /var/lib/postgresql/data:rw,size=1g \
  -e POSTGRES_DB=amai_test -e POSTGRES_USER=amai_test -e POSTGRES_PASSWORD="$PASSWORD" \
  "$PG_IMAGE_ID" >/dev/null
CREATED_PG=1
docker run -d --name "$QDRANT_NAME" --network "$NETWORK" \
  --cpus 2 --memory 3g --memory-swap 3g --pids-limit 512 \
  --tmpfs /qdrant/storage:rw,size=1g \
  "$QDRANT_IMAGE_ID" >/dev/null
CREATED_QDRANT=1

PG_IP="$(docker inspect --format '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$PG_NAME")"
QDRANT_IP="$(docker inspect --format '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$QDRANT_NAME")"
[[ "$PG_IP" =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ && "$QDRANT_IP" =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  printf 'ERROR: proof containers did not receive valid internal IPv4 addresses\n' >&2
  exit 1
}
start_loopback_proxy "$PG_HOST_PORT" "$PG_IP" "$PG_PORT" postgres
start_loopback_proxy "$QDRANT_GRPC_HOST_PORT" "$QDRANT_IP" "$QDRANT_GRPC_PORT" qdrant-grpc
start_loopback_proxy "$QDRANT_HTTP_HOST_PORT" "$QDRANT_IP" "$QDRANT_HTTP_PORT" qdrant-http
DSN="postgres://amai_test:${PASSWORD}@127.0.0.1:${PG_HOST_PORT}/amai_test"
APP_DSN="postgres://${APP_USER}:${APP_PASSWORD}@127.0.0.1:${PG_HOST_PORT}/amai_test"
QDRANT_URL="http://127.0.0.1:${QDRANT_GRPC_HOST_PORT}"

{
  printf 'postgres_image_id=%s\n' "$(docker inspect --format '{{.Image}}' "$PG_NAME")"
  printf 'qdrant_image_id=%s\n' "$(docker inspect --format '{{.Image}}' "$QDRANT_NAME")"
  printf 'postgres_internal_ip=%s\nqdrant_internal_ip=%s\n' "$PG_IP" "$QDRANT_IP"
  printf 'postgres_host_loopback=127.0.0.1:%s\nqdrant_grpc_host_loopback=127.0.0.1:%s\nqdrant_http_host_loopback=127.0.0.1:%s\n' \
    "$PG_HOST_PORT" "$QDRANT_GRPC_HOST_PORT" "$QDRANT_HTTP_HOST_PORT"
  printf 'postgres_networks=%s\nqdrant_networks=%s\n' \
    "$(docker inspect --format '{{range $name, $_ := .NetworkSettings.Networks}}{{$name}} {{end}}' "$PG_NAME")" \
    "$(docker inspect --format '{{range $name, $_ := .NetworkSettings.Networks}}{{$name}} {{end}}' "$QDRANT_NAME")"
  printf 'postgres_published_ports=%s\nqdrant_published_ports=%s\n' \
    "$(docker inspect --format '{{json .NetworkSettings.Ports}}' "$PG_NAME")" \
    "$(docker inspect --format '{{json .NetworkSettings.Ports}}' "$QDRANT_NAME")"
} >> "$ARTIFACT_DIR/proof-manifest.txt"

ready=0
for _ in $(seq 1 60); do
  if pg_isready -h 127.0.0.1 -p "$PG_HOST_PORT" -U amai_test -d amai_test >/dev/null 2>&1 &&
     curl -fsS "http://127.0.0.1:${QDRANT_HTTP_HOST_PORT}/readyz" >/dev/null 2>&1; then
    curl -fsS "http://127.0.0.1:${QDRANT_HTTP_HOST_PORT}/" > "$ARTIFACT_DIR/qdrant-health.json"
    printf 'qdrant_health_response=%s\n' "$(cat "$ARTIFACT_DIR/qdrant-health.json")" >> "$ARTIFACT_DIR/proof-manifest.txt"
    ready=1
    break
  fi
  sleep 1
done
if [[ "$ready" != 1 ]]; then
  printf 'ERROR: isolated proof services did not become ready\n' >&2
  docker logs "$PG_NAME" > "$ARTIFACT_DIR/postgres-container.log" 2>&1 || true
  docker logs "$QDRANT_NAME" > "$ARTIFACT_DIR/qdrant-container.log" 2>&1 || true
  exit 1
fi
psql "$DSN" -X -v ON_ERROR_STOP=1 -Atc 'SELECT current_database() || chr(124) || current_user' > "$ARTIFACT_DIR/postgres-connectivity-preflight.txt"
PG_ADMIN_SUPERUSER="$(psql "$DSN" -X -v ON_ERROR_STOP=1 -Atc "SELECT rolsuper FROM pg_roles WHERE rolname = current_user")"
[[ "$PG_ADMIN_SUPERUSER" == "t" ]] || { printf 'ERROR: disposable PostgreSQL bootstrap user must be superuser for role-provisioning proofs\n' >&2; exit 1; }
[[ "$APP_USER" != "amai_test" ]] || { printf 'ERROR: application role must be distinct from disposable bootstrap user\n' >&2; exit 1; }
printf 'postgres_connectivity_preflight=%s\npostgres_admin_superuser=true\npostgres_app_role=%s\n' "$(cat "$ARTIFACT_DIR/postgres-connectivity-preflight.txt")" "$APP_USER" >> "$ARTIFACT_DIR/proof-manifest.txt"

# The production maintenance worker holds the real repository workload lock.
# Proof projects/DB/Qdrant are disposable, so give their repo-root lock and
# global path-policy source an isolated minimal repo instead of contending with
# or weakening the live worker's lock.
mkdir -p "$TEST_REPO_ROOT/config" "$TEST_REPO_ROOT/scripts"
cp "$ROOT/Cargo.toml" "$TEST_REPO_ROOT/Cargo.toml"
cp "$ROOT/compose.yaml" "$TEST_REPO_ROOT/compose.yaml"
cp "$ROOT/scripts/run_mcp_stdio.sh" "$TEST_REPO_ROOT/scripts/run_mcp_stdio.sh"
cp -a "$ROOT/config/." "$TEST_REPO_ROOT/config/"
printf 'test_repo_root=%s\n' "$TEST_REPO_ROOT" >> "$ARTIFACT_DIR/proof-manifest.txt"

export AMAI_TEST_POSTGRES_DSN="$DSN"
export AMAI_TEST_QDRANT_URL="$QDRANT_URL"
export AMAI_TEST_POINT_ID_SEED="amai-point-id-proof-${RUN_ID}"
export AMAI_TEST_POINT_ID_POOL_SIZE="${AMAI_TEST_POINT_ID_POOL_SIZE:-8}"
export AMAI_TEST_POINT_ID_ARTIFACT_DIR="$ARTIFACT_DIR/latency-samples"
printf 'point_id_seed=%s\npoint_id_seed_sha256=%s\npoint_id_db_pool_size=%s\nlatency_samples_dir=%s\n' \
  "$AMAI_TEST_POINT_ID_SEED" "$(printf '%s' "$AMAI_TEST_POINT_ID_SEED" | sha256sum | awk '{print $1}')" \
  "$AMAI_TEST_POINT_ID_POOL_SIZE" "$AMAI_TEST_POINT_ID_ARTIFACT_DIR" >> "$ARTIFACT_DIR/proof-manifest.txt"

run_test() {
  local filter="$1"
  local code_collection="${2:-amai_point_id_proof_code}"
  local code_alias="${3:-amai_point_id_proof_alias}"
  local code_dimension="${4:-2}"
  local code_model="${5:-proof-only}"
  local retrieval_mode="${6:-lexical}"
  printf '\n=== %s ===\n' "$filter"
  env -i \
    HOME="$HOME" \
    PATH="$HOME/.cargo/bin:/usr/bin:/bin" \
    CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" \
    RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" \
    CARGO_NET_OFFLINE=true \
    CARGO_BUILD_JOBS=1 \
    CARGO_TARGET_DIR="$ROOT/target" \
    RUST_MIN_STACK="${RUST_MIN_STACK:-16777216}" \
    AMAI_REPO_ROOT="$TEST_REPO_ROOT" \
    AMAI_TEST_POSTGRES_DSN="$DSN" \
    AMAI_TEST_QDRANT_URL="$QDRANT_URL" \
    AMAI_TEST_TEMP_ROOT="$ARTIFACT_DIR/test-temp-root" \
    AMAI_TEST_POINT_ID_SEED="$AMAI_TEST_POINT_ID_SEED" \
    AMAI_TEST_POINT_ID_POOL_SIZE="$AMAI_TEST_POINT_ID_POOL_SIZE" \
    AMAI_TEST_POINT_ID_ARTIFACT_DIR="$AMAI_TEST_POINT_ID_ARTIFACT_DIR" \
    AMI_STACK_NAME="amai-point-id-proof" \
    AMI_PG_DB="amai_test" \
    AMI_APP_DB_USER="$APP_USER" \
    AMI_APP_DB_PASSWORD="$APP_PASSWORD" \
    AMI_POSTGRES_DSN="$DSN" \
    AMI_APP_POSTGRES_DSN="$APP_DSN" \
    AMI_QDRANT_URL="$QDRANT_URL" \
     AMI_QDRANT_HTTP_URL="http://127.0.0.1:${QDRANT_HTTP_HOST_PORT}" \
    AMI_QDRANT_COLLECTION_CODE="$code_collection" \
    AMI_QDRANT_ALIAS_CODE="$code_alias" \
    AMI_QDRANT_COLLECTION_MEMORY="amai_point_id_proof_memory" \
    AMI_QDRANT_ALIAS_MEMORY="amai_point_id_proof_memory_alias" \
    AMI_QDRANT_CODE_DIM="$code_dimension" \
    AMI_QDRANT_MEMORY_DIM="2" \
    AMI_QDRANT_DISTANCE="Cosine" \
    AMI_S3_ENDPOINT="http://127.0.0.1:1" \
    AMI_S3_REGION="local" \
    AMI_S3_ACCESS_KEY="proof-only" \
    AMI_S3_SECRET_KEY="proof-only" \
    AMI_S3_BUCKET_ARTIFACTS="proof-artifacts" \
    AMI_S3_BUCKET_TRANSCRIPTS="proof-transcripts" \
    AMI_S3_BUCKET_CONTEXT="proof-context" \
    AMI_NATS_URL="nats://127.0.0.1:1" \
    AMI_NATS_HTTP_URL="http://127.0.0.1:1" \
    AMI_CODE_EMBED_MODEL="$code_model" \
    AMI_MEMORY_EMBED_MODEL="proof-only" \
    AMI_CHUNK_MAX_BYTES="3200" \
    AMI_FALLBACK_CHUNK_LINES="20" \
    AMI_FALLBACK_CHUNK_OVERLAP_LINES="2" \
    AMI_EDGE_CACHE_PATH="$ARTIFACT_DIR/test-temp-root/edge-cache.sqlite" \
    AMI_DEFAULT_RETRIEVAL_MODE="$retrieval_mode" \
    AMI_LOCAL_FAST_CACHE_TTL_MS="0" \
    "$HOME/.cargo/bin/cargo" test --offline --locked --bin amai-indexer-proof "$filter" -- --ignored --nocapture \
    2>&1 | tee "$ARTIFACT_DIR/${filter}.log"
}

run_queue_age_test() {
  local filter="$1"
  printf '\n=== %s (automatic queue age) ===\n' "$filter"
  env -i \
    HOME="$HOME" \
    PATH="$HOME/.cargo/bin:/usr/bin:/bin" \
    CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" \
    RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" \
    CARGO_NET_OFFLINE=true \
    CARGO_BUILD_JOBS=1 \
    CARGO_TARGET_DIR="$ROOT/target" \
    RUST_MIN_STACK="${RUST_MIN_STACK:-16777216}" \
    AMAI_REPO_ROOT="$TEST_REPO_ROOT" \
    AMAI_TEST_QUEUE_AGE_ARTIFACT_DIR="$ARTIFACT_DIR/queue-age" \
    "$HOME/.cargo/bin/cargo" test --offline --locked --bin amai \
      "maintenance::tests::$filter" -- --exact --nocapture \
    2>&1 | tee "$ARTIFACT_DIR/${filter}.log"
}

run_test unique_point_id_index_rejects_duplicate_mappings_and_upgrade_is_idempotent
run_test failed_global_index_build_preserves_legacy_alias_guard_until_retry_succeeds
run_test staged_upsert_refuses_to_overwrite_an_existing_point_id
run_test concurrent_insert_only_staged_writers_cannot_overwrite_after_both_preflights_pass
run_test concurrent_insert_only_identical_owner_writers_are_idempotent_after_both_preflights_pass
run_test concurrent_same_point_id_writers_cannot_overwrite_qdrant_owner
run_test point_id_reservation_is_alias_independent_for_aliases_of_one_physical_collection
run_test point_id_reservation_and_global_owner_insert_work_without_superuser
run_test dedicated_indexer_writer_captures_code_evidence_without_graph_table_privileges
run_test point_id_reservation_rolls_back_and_releases_lock_when_qdrant_is_unavailable
run_test point_id_reservation_cancellation_releases_lock_during_inflight_qdrant_request
run_test post_qdrant_ack_crash_leaves_durable_orphan_marker_and_recovery_removes_only_orphan_points
run_test durable_cleanup_replay_survives_qdrant_failure_and_serializes_retries
run_test durable_replay_resolves_real_commit_ack_loss_and_precommit_backend_termination
run_test prune_filter_preserves_exact_live_points_in_a_large_document_generation
run_test ordered_filter_cleanup_removes_a_prior_acknowledged_insert
run_test ordered_stale_document_clear_removes_a_prior_acknowledged_insert
run_test memory_writer_alias_guard_and_owner_filtered_deletion_preserve_code_points
run_test scoped_qdrant_candidate_hydration_enforces_pointer_hash_and_duplicate_rules
run_test manual_full_incremental_index_batches_and_publishes_real_vectors amai_full_lifecycle_code amai_full_lifecycle_alias 768 jina_base_code local_strict

TIME_TO_VISIBLE_DIR="$AMAI_TEST_POINT_ID_ARTIFACT_DIR/source-to-searchable-visible"
TIME_TO_VISIBLE_SUMMARY="$TIME_TO_VISIBLE_DIR/summary.json"
TIME_TO_VISIBLE_RAW="$TIME_TO_VISIBLE_DIR/raw-samples.csv"
if [[ ! -s "$TIME_TO_VISIBLE_SUMMARY" || ! -s "$TIME_TO_VISIBLE_RAW" ]]; then
  printf 'ERROR: full lifecycle test did not materialize the source-to-searchable-visible evidence bundle\n' >&2
  exit 1
fi
time_to_visible_raw_samples="$(awk 'END { print NR - 1 }' "$TIME_TO_VISIBLE_RAW")"
if [[ "$time_to_visible_raw_samples" != "100" ]]; then
  printf 'ERROR: source-to-searchable-visible raw sample count is %s; expected 100\n' "$time_to_visible_raw_samples" >&2
  exit 1
fi
jq -e '
  .artifact_version == "amai_manual_incremental_source_to_searchable_visible_v1"
  and .profile == "manual_single_file_incremental_warm_jina"
  and .sample_count == 100
  and .concurrency == 1
  and .queue_age_measured == false
  and .latency_maturity == false
  and .query_kind == "stored_current_generation_vector_self_query_canary"
  and .p50_ms >= 0
  and .p50_ms <= .p95_ms
  and .p95_ms <= .p99_ms
  and .p99_ms <= .max_ms
' "$TIME_TO_VISIBLE_SUMMARY" >/dev/null
run_queue_age_test filesystem_observer_worker_queue_age_100_samples
QUEUE_AGE_DIR="$ARTIFACT_DIR/queue-age"
QUEUE_AGE_SUMMARY="$QUEUE_AGE_DIR/summary.json"
QUEUE_AGE_RAW="$QUEUE_AGE_DIR/raw-samples.csv"
if [[ ! -s "$QUEUE_AGE_SUMMARY" || ! -s "$QUEUE_AGE_RAW" ]]; then
  printf 'ERROR: automatic observer queue-age proof did not materialize its evidence bundle\n' >&2
  exit 1
fi
queue_age_raw_samples="$(awk 'END { print NR - 1 }' "$QUEUE_AGE_RAW")"
if [[ "$queue_age_raw_samples" != "100" ]]; then
  printf 'ERROR: automatic queue-age raw sample count is %s; expected 100\n' "$queue_age_raw_samples" >&2
  exit 1
fi
jq -e '
  .artifact_version == "amai_automatic_code_index_queue_age_v1"
  and .sample_count == 100
  and .observer_poll_interval_ms == 10
  and .normal_worker_interval_seconds == 60
  and .p95_target_met == true
  and .p99_target_met == true
  and .p95_ms <= 10000
  and .p99_ms <= 30000
  and .workload_lock_acquisition_measured == true
  and .workload_lock_contention == false
  and .resource_governor_enforced == false
  and .time_to_visible_measured == false
  and .production == false
' "$QUEUE_AGE_SUMMARY" >/dev/null
printf 'automatic_queue_age_profile=PASS\nautomatic_queue_age_samples=%s\n' "$queue_age_raw_samples" >> "$ARTIFACT_DIR/proof-manifest.txt"
for percentile in p50 p95 p99 max; do
  value="$(jq -r --arg percentile "$percentile" '.[$percentile + "_ms"]' "$QUEUE_AGE_SUMMARY")"
  printf 'automatic_queue_age_%s_ms=%s\n' "$percentile" "$value" >> "$ARTIFACT_DIR/proof-manifest.txt"
done
printf 'automatic_queue_age_p95_target_ms=10000\nautomatic_queue_age_p99_target_ms=30000\nautomatic_queue_age_scope=observer_enqueue_to_worker_start_marker_only\n' >> "$ARTIFACT_DIR/proof-manifest.txt"

printf 'full_lifecycle_real_vectors=PASS\n' >> "$ARTIFACT_DIR/proof-manifest.txt"
printf 'manual_source_to_searchable_profile=PASS\nmanual_source_to_searchable_samples=%s\n' "$time_to_visible_raw_samples" >> "$ARTIFACT_DIR/proof-manifest.txt"
for percentile in p50 p95 p99 max; do
  value="$(jq -r --arg percentile "$percentile" '.[$percentile + "_ms"]' "$TIME_TO_VISIBLE_SUMMARY")"
  printf 'manual_source_to_searchable_%s_ms=%s\n' "$percentile" "$value" >> "$ARTIFACT_DIR/proof-manifest.txt"
done
printf 'manual_source_to_searchable_queue_age_measured=false\nmanual_source_to_searchable_latency_maturity=false\n' >> "$ARTIFACT_DIR/proof-manifest.txt"
proof_status=PASS
if [[ "${AMAI_SKIP_QDRANT_LATENCY_BENCHMARK:-0}" == "1" ]]; then
  proof_status=PARTIAL_LATENCY_BENCHMARK_SKIPPED
  printf 'latency_benchmark=SKIPPED_BY_EXPLICIT_ENV\n' >> "$ARTIFACT_DIR/proof-manifest.txt"
else
  run_test qdrant_insert_only_preflight_parallelism_latency_comparison
fi
if [[ "${AMAI_SKIP_QDRANT_LOAD_PROFILES:-0}" == "1" ]]; then
  proof_status=PARTIAL_OPTIONAL_LOAD_PROFILES_SKIPPED
  printf 'synthetic_load_profiles=SKIPPED_BY_EXPLICIT_ENV\n' >> "$ARTIFACT_DIR/proof-manifest.txt"
else
  run_test synthetic_point_id_contention_and_distinct_id_load_profiles
fi

if [[ "${AMAI_SKIP_QDRANT_CLUSTER_PROOF:-0}" == "1" ]]; then
  [[ "$proof_status" == "PASS" ]] && proof_status=PARTIAL_CLUSTER_SKIPPED || proof_status=PARTIAL_OPTIONAL_PROOFS_SKIPPED
  printf 'cluster_proof=SKIPPED_BY_EXPLICIT_ENV\n' >> "$ARTIFACT_DIR/proof-manifest.txt"
else
  bash scripts/proof_qdrant_cluster_consistency.sh "$ARTIFACT_DIR/qdrant-cluster" \
    > "$ARTIFACT_DIR/qdrant-cluster-proof.log" 2>&1 || {
      tail -120 "$ARTIFACT_DIR/qdrant-cluster-proof.log"
      exit 1
    }
  tail -35 "$ARTIFACT_DIR/qdrant-cluster-proof.log"
fi

bash scripts/proof_app_role_least_privilege.sh \
  > "$ARTIFACT_DIR/app-role-least-privilege-proof.log" 2>&1 || {
    tail -120 "$ARTIFACT_DIR/app-role-least-privilege-proof.log"
    exit 1
  }
tail -18 "$ARTIFACT_DIR/app-role-least-privilege-proof.log"

docker stats --no-stream --format 'container={{.Name}} cpu={{.CPUPerc}} memory={{.MemUsage}} memory_pct={{.MemPerc}} net={{.NetIO}} block={{.BlockIO}} pids={{.PIDs}}' "$PG_NAME" "$QDRANT_NAME" >> "$ARTIFACT_DIR/proof-manifest.txt"
printf 'finished_utc=%s\nstatus=%s\n' "$(date -u -Is)" "$proof_status" >> "$ARTIFACT_DIR/proof-manifest.txt"
if [[ "$proof_status" == "PASS" ]]; then
  printf '\nPASS: Qdrant point-ID integrity proof completed.\nArtifacts: %s\n' "$ARTIFACT_DIR"
else
  printf '\nPARTIAL: point-ID/PG proof completed with explicitly skipped optional proof layer(s): %s.\nArtifacts: %s\n' "$proof_status" "$ARTIFACT_DIR"
fi

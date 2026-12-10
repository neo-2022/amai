#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"
for cmd in docker ss pg_isready sha256sum; do
  command -v "$cmd" >/dev/null 2>&1 || { echo "ERROR: required command not found: $cmd" >&2; exit 2; }
done

NAME="amai-app-role-proof-pg"
PORT=55439
RUN_ID="$(date -u +%Y%m%dT%H%M%S%N)"
ARTIFACT_DIR="$ROOT/target/qdrant-point-id-proof/app-role-$RUN_ID"
mkdir -p "$ARTIFACT_DIR"
CREATED=0
cleanup() {
  if [[ "$CREATED" == 1 ]] && docker inspect "$NAME" >/dev/null 2>&1; then
    docker inspect --format 'name={{.Name}} status={{.State.Status}} exit_code={{.State.ExitCode}} oom_killed={{.State.OOMKilled}}' "$NAME" > "$ARTIFACT_DIR/container-diagnostics.txt" 2>&1 || true
    docker logs --timestamps "$NAME" > "$ARTIFACT_DIR/postgres.log" 2>&1 || true
    docker rm -f "$NAME" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT INT TERM
if docker ps -a --format '{{.Names}}' | grep -Fxq "$NAME"; then
  echo "ERROR: refusing to reuse existing container $NAME" >&2; exit 2
fi
if ss -ltnH "sport = :$PORT" | grep -q .; then
  echo "ERROR: refusing occupied proof port $PORT" >&2; exit 2
fi
{
  printf 'run_id=%s\nstarted_utc=%s\n' "$RUN_ID" "$(date -u -Is)"
  printf 'postgres_image=postgres:16\npostgres_port=127.0.0.1:%s\n' "$PORT"
  printf 'source_tree_sha256=%s\n' "$( { git rev-parse HEAD; git diff --binary HEAD -- src sql config scripts Cargo.toml Cargo.lock; git ls-files -z -o --exclude-standard -- src sql config scripts | xargs -0 -r sha256sum; } | sha256sum | awk '{print $1}')"
  printf 'postgres_image_id=%s\n' "$(docker image inspect --format '{{.Id}}' postgres:16)"
} > "$ARTIFACT_DIR/manifest.txt"
docker run -d --name "$NAME" --tmpfs /var/lib/postgresql/data:rw,size=1g \
  -e POSTGRES_DB=amai_test -e POSTGRES_USER=amai_test -e POSTGRES_PASSWORD=amai_test_only \
  -p "127.0.0.1:$PORT:5432" postgres:16 >/dev/null
CREATED=1
ready=0
for _ in $(seq 1 60); do
  if pg_isready -h 127.0.0.1 -p "$PORT" -U amai_test -d amai_test >/dev/null 2>&1; then ready=1; break; fi
  sleep 1
done
[[ "$ready" == 1 ]] || { echo 'ERROR: isolated PostgreSQL did not become ready' >&2; exit 1; }
export AMI_STACK_NAME=amai AMI_PG_DB=amai_test AMI_APP_DB_USER=amai_app AMI_APP_DB_PASSWORD=amai_app_test_only
export AMI_POSTGRES_DSN="postgresql://amai_test:amai_test_only@127.0.0.1:$PORT/amai_test"
export AMI_APP_POSTGRES_DSN="postgresql://amai_app:amai_app_test_only@127.0.0.1:$PORT/amai_test"
export AMI_QDRANT_URL=http://127.0.0.1:1 AMI_QDRANT_HTTP_URL=http://127.0.0.1:1
export AMI_QDRANT_COLLECTION_CODE=code_chunks_v1 AMI_QDRANT_ALIAS_CODE=code_chunks_active
export AMI_QDRANT_COLLECTION_MEMORY=memory_cards_v1 AMI_QDRANT_ALIAS_MEMORY=memory_cards_active
export AMI_QDRANT_CODE_DIM=768 AMI_QDRANT_MEMORY_DIM=384 AMI_QDRANT_DISTANCE=cosine
export AMI_S3_ENDPOINT=http://127.0.0.1:1 AMI_S3_REGION=us-east-1 AMI_S3_ACCESS_KEY=test AMI_S3_SECRET_KEY=test
export AMI_S3_BUCKET_ARTIFACTS=artifacts AMI_S3_BUCKET_TRANSCRIPTS=transcripts AMI_S3_BUCKET_CONTEXT=context
export AMI_NATS_URL=nats://127.0.0.1:1 AMI_NATS_HTTP_URL=http://127.0.0.1:1
export AMI_CODE_EMBED_MODEL=jina_base_code AMI_MEMORY_EMBED_MODEL=multilingual_e5_small
export AMI_CHUNK_MAX_BYTES=3200 AMI_FALLBACK_CHUNK_LINES=120 AMI_FALLBACK_CHUNK_OVERLAP_LINES=20
export AMI_EDGE_CACHE_PATH=/tmp/amai-app-role-proof-edge-cache.sqlite3
export AMI_DEFAULT_RETRIEVAL_MODE=local_strict AMI_LOCAL_FAST_CACHE_TTL_MS=86400000
if ! "$HOME/.cargo/bin/cargo" test --offline --locked --bin amai-indexer-proof \
  bootstrap_schema_marks_app_role_grants_current -- --nocapture \
  > "$ARTIFACT_DIR/bootstrap-app-role-test.log" 2>&1; then
  tail -120 "$ARTIFACT_DIR/bootstrap-app-role-test.log" >&2
  exit 1
fi
tail -18 "$ARTIFACT_DIR/bootstrap-app-role-test.log"
printf 'finished_utc=%s\nstatus=PASS\n' "$(date -u -Is)" >> "$ARTIFACT_DIR/manifest.txt"
printf 'PASS: isolated app-role privilege drift detection and repair. Artifacts: %s\n' "$ARTIFACT_DIR"

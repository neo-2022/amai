#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

for command_name in docker ss openssl curl; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'ERROR: required command not found: %s\n' "$command_name" >&2
    exit 2
  }
done

NAME="amai-qdrant-api-key-proof"
GRPC_PORT=56339
HTTP_PORT=56338
KEY="$(openssl rand -hex 32)"
CREATED=0
ARTIFACT_DIR="$ROOT/target/qdrant-api-key-proof/$(date -u +%Y%m%dT%H%M%S%N)"
mkdir -p "$ARTIFACT_DIR"
cleanup() {
  if [[ "$CREATED" == 1 ]]; then
    docker logs --timestamps "$NAME" > "$ARTIFACT_DIR/qdrant.log" 2>&1 || true
    docker rm -f "$NAME" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT INT TERM

if docker ps -a --format '{{.Names}}' | grep -Fxq "$NAME"; then
  echo "ERROR: refusing to reuse existing proof container $NAME" >&2
  exit 2
fi
if ss -ltnH "sport = :$GRPC_PORT" | grep -q . || ss -ltnH "sport = :$HTTP_PORT" | grep -q .; then
  echo "ERROR: API-key proof ports $GRPC_PORT/$HTTP_PORT are already listening" >&2
  exit 2
fi
[[ -f .env ]] || { echo 'ERROR: .env is required to construct AppConfig for the proof' >&2; exit 2; }

docker run -d --name "$NAME" \
  --tmpfs /qdrant/storage:rw,size=256m \
  -e "QDRANT__SERVICE__API_KEY=$KEY" \
  -p "127.0.0.1:$GRPC_PORT:6334" \
  -p "127.0.0.1:$HTTP_PORT:6333" \
  qdrant/qdrant:v1.17.0 >/dev/null
CREATED=1

ready=0
for _ in $(seq 1 45); do
  if docker logs "$NAME" 2>&1 | grep -q 'Qdrant gRPC listening on 6334'; then
    ready=1
    break
  fi
  sleep 1
done
[[ "$ready" == 1 ]] || { docker logs "$NAME" >&2; echo 'ERROR: authenticated Qdrant did not become ready' >&2; exit 1; }

set -a
# shellcheck disable=SC1091
source ./.env
set +a
# The isolated Qdrant API-key proof must never inherit production PostgreSQL identities.
unset AMI_POSTGRES_DSN AMI_APP_POSTGRES_DSN AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN DATABASE_URL PGPASSWORD
# AppConfig requires a PostgreSQL DSN even though this focused Qdrant client-auth test
# never opens a database connection. Use an intentionally unreachable disposable identity;
# never fall back to the production DSN or credentials.
export AMI_POSTGRES_DSN='postgresql://amai_test:proof-only@127.0.0.1:55434/amai_test'
export AMI_APP_POSTGRES_DSN='postgresql://amai_test:proof-only@127.0.0.1:55434/amai_test'
export AMI_PG_DB='amai_test'
export AMI_QDRANT_URL="http://127.0.0.1:$GRPC_PORT"
export AMI_QDRANT_HTTP_URL="http://127.0.0.1:$HTTP_PORT"
export AMI_QDRANT_API_KEY="$KEY"
export AMI_REQUIRE_QDRANT_API_KEY=1

"$HOME/.cargo/bin/cargo" test --offline --locked --bin amai-indexer-proof \
  qdrant_api_key_authentication_is_applied_to_cached_client -- --ignored --nocapture \
  2>&1 | tee "$ARTIFACT_DIR/qdrant-api-key-authentication.log"

{
  printf 'status=PASS\n'
  printf 'git_head=%s\n' "$(git rev-parse HEAD)"
  printf 'source_sha256=%s\n' "$( {
    git rev-parse HEAD
    git diff --binary HEAD -- src vendor Cargo.toml Cargo.lock scripts/proof_qdrant_api_key.sh
    git ls-files -z -o --exclude-standard -- src vendor scripts/proof_qdrant_api_key.sh | xargs -0 -r sha256sum
  } | sha256sum | awk '{print $1}')"
  printf 'qdrant_image_id=%s\n' "$(docker inspect --format '{{.Image}}' "$NAME")"
  printf 'qdrant_image_digest=%s\n' "$(docker image inspect --format '{{join .RepoDigests ","}}' qdrant/qdrant:v1.17.0)"
  printf 'rustc=%s\n' "$(rustc -V)"
  printf 'cargo=%s\n' "$(cargo -V)"
  printf 'proof_runner_sha256=%s\n' "$(sha256sum scripts/proof_qdrant_api_key.sh | awk '{print $1}')"
} > "$ARTIFACT_DIR/manifest.txt"
printf 'PASS: Qdrant API-key authentication proof. Artifacts: %s\n' "$ARTIFACT_DIR"

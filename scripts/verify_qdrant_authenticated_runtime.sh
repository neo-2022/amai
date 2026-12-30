#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
unset AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY AMI_QDRANT_HTTP_URL
source ./scripts/load_env.sh

block() {
  printf 'BLOCKED: %s\n' "$1" >&2
  exit 1
}

[[ "$AMI_REQUIRE_QDRANT_API_KEY" == "1" ]] || block "AMI_REQUIRE_QDRANT_API_KEY must be 1 in .env before release activation"
[[ -n "$AMI_QDRANT_API_KEY" && "$AMI_QDRANT_API_KEY" != replace-with-* ]] || block "AMI_QDRANT_API_KEY is missing or is still a template placeholder"
python3 -c 'import os,sys; sys.exit(0 if len(os.environ.get("AMI_QDRANT_API_KEY","")) >= 32 else 1)' || block "AMI_QDRANT_API_KEY must contain at least 32 bytes"
[[ "$(stat -c '%a' .env)" == "600" ]] || block ".env must have owner-only mode 0600"

# These checks validate the prepared authenticated Compose and the live private-network
# boundary. They are read-only with respect to running services.
./scripts/render_monitoring_config.sh
bash ./scripts/check_qdrant_authenticated_compose.sh
bash ./scripts/check_qdrant_network_isolation.sh --runtime
export ROOT

python3 - <<'PY'
import json
import os
import subprocess
import urllib.parse
import sys

sys.path.insert(0, os.path.join(os.environ["ROOT"], "scripts"))
from qdrant_http_probe import request_status

expected_key = os.environ["AMI_QDRANT_API_KEY"]
http_url = os.environ["AMI_QDRANT_HTTP_URL"].rstrip("/")
parsed = urllib.parse.urlparse(http_url)
if parsed.scheme != "http" or parsed.hostname not in {"127.0.0.1", "localhost", "::1"}:
    raise SystemExit("BLOCKED: AMI_QDRANT_HTTP_URL must use the local loopback endpoint")

inspect = subprocess.run(
    ["docker", "inspect", "ami-qdrant"],
    check=True,
    capture_output=True,
    text=True,
)
container = json.loads(inspect.stdout)[0]
if not container.get("State", {}).get("Running"):
    raise SystemExit("BLOCKED: Qdrant container is not running")
container_env = container.get("Config", {}).get("Env", [])
container_key = next(
    (entry.split("=", 1)[1] for entry in container_env
     if entry.startswith("QDRANT__SERVICE__API_KEY=")),
    "",
)
if container_key != expected_key:
    raise SystemExit("BLOCKED: running Qdrant API key does not match the protected .env key")
expected_storage = os.path.realpath(os.path.join(os.environ["ROOT"], "state", "qdrant"))
if not any(
    mount.get("Destination") == "/qdrant/storage"
    and os.path.realpath(mount.get("Source", "")) == expected_storage
    for mount in container.get("Mounts", [])
):
    raise SystemExit("BLOCKED: Qdrant persistent state/qdrant mount is missing or changed")

def status(headers):
    try:
        return request_status(
            http_url + "/collections",
            headers,
            timeout_seconds=5,
            retry_seconds=45,
            retry_interval_seconds=0.5,
        )
    except RuntimeError as error:
        raise SystemExit(f"BLOCKED: Qdrant startup/readiness probe failed: {error}") from error

unauthenticated_status = status({})
authenticated_status = status({"api-key": expected_key})
if unauthenticated_status != 401:
    raise SystemExit(
        "BLOCKED: Qdrant must reject unauthenticated requests; "
        f"received HTTP {unauthenticated_status}"
    )
if authenticated_status != 200:
    raise SystemExit(
        "BLOCKED: Qdrant did not accept the configured API key; "
        f"received HTTP {authenticated_status}"
    )

print("PASS: running Qdrant server key matches the protected .env key")
print("PASS: unauthenticated Qdrant request rejected (HTTP 401)")
print("PASS: authenticated Qdrant request accepted (HTTP 200)")
PY

echo "PASS: Qdrant authenticated runtime is ready for a guarded Amai release."

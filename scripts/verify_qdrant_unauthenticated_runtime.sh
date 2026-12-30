#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
unset AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY AMI_QDRANT_HTTP_URL
source ./scripts/load_env.sh

[[ "${AMI_REQUIRE_QDRANT_API_KEY:-0}" == "0" ]] || {
  echo "BLOCKED: .env does not describe an unauthenticated Qdrant rollback target" >&2
  exit 1
}

python3 - <<'PY'
import json
import os
import subprocess
import urllib.parse
import sys

sys.path.insert(0, os.path.join(os.getcwd(), "scripts"))
from qdrant_http_probe import request_status

def inspect(*args):
    return subprocess.check_output(["./scripts/docker_wrapper.sh", *args], text=True)

env = json.loads(inspect("inspect", "ami-qdrant", "--format", "{{json .Config.Env}}"))
key = next((item.split("=", 1)[1] for item in env if item.startswith("QDRANT__SERVICE__API_KEY=")), "")
if key:
    raise SystemExit("BLOCKED: Qdrant rollback target still has server-side API authentication")

url = os.environ.get("AMI_QDRANT_HTTP_URL", "").rstrip("/")
parsed = urllib.parse.urlparse(url)
if parsed.scheme != "http" or parsed.hostname not in {"127.0.0.1", "localhost", "::1"}:
    raise SystemExit("BLOCKED: Qdrant rollback verification requires a loopback HTTP endpoint")
try:
    status = request_status(
        url + "/collections",
        timeout_seconds=5,
        retry_seconds=45,
        retry_interval_seconds=0.5,
    )
except RuntimeError as error:
    raise SystemExit(f"BLOCKED: Qdrant rollback readiness probe failed: {error}") from error
if status != 200:
    raise SystemExit(f"BLOCKED: unauthenticated Qdrant request returned HTTP {status}, expected 200")

networks = json.loads(inspect("inspect", "ami-qdrant", "--format", "{{json .NetworkSettings.Networks}}"))
private_name = "agent-memory-index_qdrant_private"
if private_name not in networks or "agent-memory-index_default" in networks:
    raise SystemExit("BLOCKED: Qdrant is not isolated on its private network")
endpoints = json.loads(inspect("network", "inspect", private_name, "--format", "{{json .Containers}}"))
endpoint_names = {entry.get("Name", "") for entry in endpoints.values()}
allowed = {"ami-qdrant"}
if "ami-prometheus" in endpoint_names:
    allowed.add("ami-prometheus")
if endpoint_names != allowed:
    raise SystemExit(f"BLOCKED: unexpected private-network endpoints {sorted(endpoint_names)}")
ports = json.loads(inspect("inspect", "ami-qdrant", "--format", "{{json .NetworkSettings.Ports}}"))
for port in ("6333/tcp", "6334/tcp"):
    for binding in ports.get(port) or []:
        if binding.get("HostIp") not in ("127.0.0.1", "::1"):
            raise SystemExit(f"BLOCKED: Qdrant {port} is published beyond loopback")
print("PASS: Qdrant server has no API key and accepts unauthenticated requests (HTTP 200)")
print("PASS: Qdrant remains isolated on the private Docker network")
print("PASS: Qdrant REST/gRPC ports are loopback-only")
PY

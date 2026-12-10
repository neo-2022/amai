#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
source ./scripts/load_env.sh
command -v docker >/dev/null 2>&1 || { echo 'docker is required' >&2; exit 2; }
command -v python3 >/dev/null 2>&1 || { echo 'python3 is required' >&2; exit 2; }

normal="$(docker compose config --format json)"
monitoring="$(docker compose --profile monitoring config --format json)"

python3 - "$normal" "$monitoring" <<'PY'
import json
import sys

normal, monitoring = (json.loads(value) for value in sys.argv[1:])
expected_network_name = "agent-memory-index_qdrant_private"


def validate(config, profile):
    networks = config.get("networks", {})
    services = config.get("services", {})
    private = networks.get("qdrant_private")
    if not isinstance(private, dict) or private.get("name") != expected_network_name:
        raise SystemExit(f"{profile}: private Qdrant network name mismatch")
    members = {
        name: (service.get("networks") or {})
        for name, service in services.items()
        if "qdrant_private" in (service.get("networks") or {})
    }
    expected_members = {"qdrant"} if profile == "normal" else {"qdrant", "prometheus"}
    if set(members) != expected_members:
        raise SystemExit(
            f"{profile}: unexpected private-network members: {sorted(members)}; "
            f"expected {sorted(expected_members)}"
        )
    qdrant_network = members["qdrant"].get("qdrant_private")
    aliases = qdrant_network.get("aliases", []) if isinstance(qdrant_network, dict) else []
    if "qdrant" not in aliases:
        raise SystemExit(f"{profile}: qdrant DNS alias is missing on private network")
    if "default" in (services["qdrant"].get("networks") or {}):
        raise SystemExit(f"{profile}: Qdrant must not join the default application network")
    if profile == "monitoring":
        prometheus_networks = services["prometheus"].get("networks") or {}
        if "default" not in prometheus_networks:
            raise SystemExit("monitoring: Prometheus must retain default network for other scrape targets")
    print(f"PASS: {profile} profile private-network members={','.join(sorted(members))}")


validate(normal, "normal")
validate(monitoring, "monitoring")
PY

if [[ "${1:-}" == "--runtime" ]]; then
  docker network inspect agent-memory-index_qdrant_private >/dev/null 2>&1 || {
    echo 'BLOCKED: runtime private Qdrant network is not present; compose configuration is prepared but not deployed' >&2
    exit 1
  }
  qdrant_networks="$(docker inspect ami-qdrant --format '{{json .NetworkSettings.Networks}}')"
  prometheus_networks="$(docker inspect ami-prometheus --format '{{json .NetworkSettings.Networks}}' 2>/dev/null || echo '{}')"
  private_endpoints="$(docker network inspect agent-memory-index_qdrant_private --format '{{json .Containers}}')"
  qdrant_ports="$(docker inspect ami-qdrant --format '{{json .NetworkSettings.Ports}}')"
  qdrant_env="$(docker inspect ami-qdrant --format '{{json .Config.Env}}')"
  python3 - "$qdrant_networks" "$prometheus_networks" "$private_endpoints" "$qdrant_ports" "$qdrant_env" <<'PYRUNTIME'
import json
import sys

qdrant, prometheus, endpoints, ports = (json.loads(value) for value in sys.argv[1:5])
env = sys.argv[5]
if isinstance(env, str):
    env = json.loads(env)
qdrant_api_key = next((item.split('=', 1)[1] for item in env if item.startswith('QDRANT__SERVICE__API_KEY=')), '')
if len(qdrant_api_key.encode()) < 32:
    raise SystemExit('BLOCKED: running Qdrant does not have a configured API key of at least 32 bytes')
private = "agent-memory-index_qdrant_private"
if private not in qdrant:
    raise SystemExit("BLOCKED: running Qdrant container is not attached to the private network")
if "agent-memory-index_default" in qdrant:
    raise SystemExit("BLOCKED: running Qdrant container still shares the default application network")
endpoint_names = {entry.get("Name", "") for entry in endpoints.values()}
allowed = {"ami-qdrant"}
if private in prometheus:
    allowed.add("ami-prometheus")
if endpoint_names != allowed:
    raise SystemExit(f"BLOCKED: unexpected private-network endpoints {sorted(endpoint_names)}; expected {sorted(allowed)}")
for port in ("6333/tcp", "6334/tcp"):
    bindings = ports.get(port) or []
    if any(binding.get("HostIp") not in ("127.0.0.1", "::1") for binding in bindings):
        raise SystemExit(f"BLOCKED: Qdrant {port} is published beyond loopback")
print("PASS: runtime private-network endpoints=" + ",".join(sorted(endpoint_names)))
print("PASS: Qdrant runtime networks=" + ",".join(sorted(qdrant)))
print("PASS: Qdrant REST/gRPC published only on loopback")
PYRUNTIME
fi

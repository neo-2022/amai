#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
unset AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY
command -v docker >/dev/null 2>&1 || { echo 'docker is required' >&2; exit 2; }
command -v python3 >/dev/null 2>&1 || { echo 'python3 is required' >&2; exit 2; }
[[ -f .env ]] || { echo 'BLOCKED: .env is required for Qdrant API-key configuration' >&2; exit 1; }
strict_mode="${AMI_REQUIRE_QDRANT_API_KEY:-$(awk -F= '$1 == "AMI_REQUIRE_QDRANT_API_KEY" { value=$2 } END { print value }' .env)}"
[[ "$strict_mode" == 1 ]] || {
  echo 'BLOCKED: set AMI_REQUIRE_QDRANT_API_KEY=1 before enabling the authenticated Qdrant Compose override' >&2
  exit 1
}
if [[ ! -f tmp/monitoring/qdrant-api-key || ! -f tmp/monitoring/prometheus.qdrant-auth.yml ]]; then
  echo 'BLOCKED: run scripts/render_monitoring_config.sh with strict Qdrant auth enabled before checking the monitoring override' >&2
  exit 1
fi
[[ "$(stat -c '%a' tmp/monitoring/qdrant-api-key)" == 600 ]] || {
  echo 'BLOCKED: generated Qdrant API-key file must have mode 0600' >&2
  exit 1
}
[[ "$(wc -c < tmp/monitoring/qdrant-api-key)" -ge 32 ]] || {
  echo 'BLOCKED: generated Qdrant API-key file is shorter than 32 bytes' >&2
  exit 1
}
grep -Fq 'credentials_file: /run/secrets/qdrant-api-key' tmp/monitoring/prometheus.qdrant-auth.yml || {
  echo 'BLOCKED: generated Prometheus config does not authenticate Qdrant scrapes' >&2
  exit 1
}

normal="$(docker compose --env-file .env -f compose.yaml -f compose.qdrant-auth.yaml config --format json)"
monitoring="$(docker compose --env-file .env --profile monitoring -f compose.yaml -f compose.qdrant-auth.yaml config --format json)"

python3 - "$normal" "$monitoring" <<'PY'
import json
from pathlib import Path
import sys

for profile, raw in zip(("normal", "monitoring"), sys.argv[1:]):
    config = json.loads(raw)
    qdrant = config.get("services", {}).get("qdrant", {})
    key = (qdrant.get("environment") or {}).get("QDRANT__SERVICE__API_KEY")
    if not isinstance(key, str) or len(key.encode()) < 32:
        raise SystemExit(f"BLOCKED: {profile} profile must pass a Qdrant API key of at least 32 bytes")
    if key != Path("tmp/monitoring/qdrant-api-key").read_text():
        raise SystemExit(f"BLOCKED: {profile} Compose Qdrant key differs from the Prometheus mounted key")
    networks = qdrant.get("networks") or {}
    if "qdrant_private" not in networks or "default" in networks:
        raise SystemExit(f"BLOCKED: {profile} profile must keep Qdrant exclusively on qdrant_private")
    if profile == "monitoring":
        prometheus = config.get("services", {}).get("prometheus", {})
        command = prometheus.get("command") or []
        volumes = prometheus.get("volumes") or []
        if "--config.file=/etc/prometheus/prometheus.qdrant-auth.yml" not in command:
            raise SystemExit("BLOCKED: monitoring profile must load the authenticated Prometheus config")
        if not any(
            isinstance(volume, dict)
            and volume.get("target") == "/run/secrets/qdrant-api-key"
            and volume.get("read_only") is True
            for volume in volumes
        ):
            raise SystemExit("BLOCKED: monitoring profile must mount the Qdrant API key read-only for Prometheus")
    print(f"PASS: {profile} profile configures Qdrant API authentication and private-network membership")
PY

echo 'PASS: authenticated Qdrant Compose override is internally consistent; no service was changed.'

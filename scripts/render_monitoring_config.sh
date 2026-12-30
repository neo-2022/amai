#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
unset AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY
source ./scripts/load_env.sh

mkdir -p tmp/monitoring/grafana/provisioning/datasources

sed \
  -e "s|__AMI_PROMETHEUS_SCRAPE_TARGET__|${AMI_PROMETHEUS_SCRAPE_TARGET}|g" \
  -e "s|__AMI_QDRANT_SCRAPE_TARGET__|${AMI_QDRANT_SCRAPE_TARGET}|g" \
  config/prometheus/prometheus.yml > tmp/monitoring/prometheus.yml

if [[ "${AMI_REQUIRE_QDRANT_API_KEY:-0}" == "1" ]]; then
  qdrant_key="${AMI_QDRANT_API_KEY:-}"
  if [[ "${#qdrant_key}" -lt 32 || "$qdrant_key" == replace-with-* ]]; then
    echo 'ERROR: strict Qdrant authentication requires a real API key of at least 32 characters in .env' >&2
    exit 1
  fi
  umask 077
  printf '%s' "$qdrant_key" > tmp/monitoring/qdrant-api-key
  python3 - tmp/monitoring/prometheus.yml tmp/monitoring/prometheus.qdrant-auth.yml <<'PY'
from pathlib import Path
import sys

source, destination = map(Path, sys.argv[1:])
text = source.read_text()
marker = "  - job_name: qdrant\n    metrics_path: /metrics\n"
if text.count(marker) != 1:
    raise SystemExit("ERROR: Prometheus Qdrant scrape job template is ambiguous")
auth = (
    marker
    + "    authorization:\n"
    + "      type: Bearer\n"
    + "      credentials_file: /run/secrets/qdrant-api-key\n"
)
destination.write_text(text.replace(marker, auth, 1))
destination.chmod(0o600)
PY
  chmod 600 tmp/monitoring/qdrant-api-key
else
  rm -f tmp/monitoring/qdrant-api-key tmp/monitoring/prometheus.qdrant-auth.yml
fi

sed \
  -e "s|__AMI_GRAFANA_PROMETHEUS_URL__|${AMI_GRAFANA_PROMETHEUS_URL}|g" \
  config/grafana/provisioning/datasources/prometheus.yaml > tmp/monitoring/grafana/provisioning/datasources/prometheus.yaml

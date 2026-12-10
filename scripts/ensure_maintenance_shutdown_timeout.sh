#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

required_seconds="$(python3 - <<'PY'
import tomllib
from pathlib import Path
config = tomllib.loads(Path("config/maintenance.toml").read_text())
# Every in-flight job deadline is a top-level *_max_runtime_seconds setting.
# Startup is excluded: no periodic worker or cross-store publication exists before startup completes.
values = [
    value for key, value in config.items()
    if key.endswith("_max_runtime_seconds") and key != "startup_max_runtime_seconds"
]
if not values or any(type(value) is not int or value <= 0 for value in values):
    raise SystemExit("BLOCKED: maintenance code-index/periodic job runtime bounds are missing/invalid")
print(max(values) + 300)
PY
)"
[[ "$required_seconds" =~ ^[0-9]+$ ]] || {
  echo "BLOCKED: could not compute maintenance graceful-stop timeout" >&2
  exit 1
}

write_dropin() {
  local unit="$1"
  local timeout_seconds="$2"
  local unit_dir="$HOME/.config/systemd/user/${unit}.d"
  local dropin="$unit_dir/60-graceful-shutdown.conf"
  install -d -m 700 "$unit_dir"
  local tmp
  tmp="$(mktemp "$unit_dir/.60-graceful-shutdown.XXXXXX")"
  cat >"$tmp" <<EOF
[Service]
KillSignal=SIGINT
TimeoutStopSec=${timeout_seconds}s
EOF
  chmod 644 "$tmp"
  if [[ ! -f "$dropin" ]] || ! cmp -s "$tmp" "$dropin"; then
    mv -f "$tmp" "$dropin"
  else
    rm -f "$tmp"
  fi
}

maintenance_configured=0
if systemctl --user is-enabled --quiet amai-maintenance.service 2>/dev/null \
  || systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
  write_dropin "amai-maintenance.service" "$required_seconds"
  maintenance_configured=1
fi
observe_configured=0
if systemctl --user is-enabled --quiet amai-observe.service 2>/dev/null \
  || systemctl --user is-active --quiet amai-observe.service 2>/dev/null; then
  write_dropin "amai-observe.service" 300
  observe_configured=1
fi
if [[ "$maintenance_configured" == 0 && "$observe_configured" == 0 ]]; then
  echo "BLOCKED: neither Amai maintenance nor observe service is enabled/active" >&2
  exit 1
fi
systemctl --user daemon-reload

verify_timeout() {
  local unit="$1"
  local required="$2"
  local timeout_usec
  timeout_usec="$(systemctl --user show --property=TimeoutStopUSec --value "$unit")"
  if [[ ! "$timeout_usec" =~ ^[0-9]+$ ]]; then
    # systemd --value emits its human-readable timespan (for example "2h 5min"),
    # not the raw microsecond count. Normalize it with systemd's own parser.
    timeout_usec="$(LC_ALL=C systemd-analyze timespan "$timeout_usec" 2>/dev/null | awk '$1 == "us:" { print $2; exit }')"
  fi
  [[ "$timeout_usec" =~ ^[0-9]+$ ]] || {
    echo "BLOCKED: systemd TimeoutStopUSec could not be parsed into microseconds for $unit" >&2
    return 1
  }
  local required_usec=$((required * 1000000))
  (( timeout_usec >= required_usec )) || {
    echo "BLOCKED: $unit TimeoutStopSec is shorter than its in-flight drain bound" >&2
    return 1
  }
}

if [[ "$maintenance_configured" == 1 ]]; then
  verify_timeout "amai-maintenance.service" "$required_seconds"
  echo "PASS: amai-maintenance.service graceful stop timeout is ${required_seconds}s (max code-index/periodic job runtime + 300s)"
fi
if [[ "$observe_configured" == 1 ]]; then
  verify_timeout "amai-observe.service" 300
  echo "PASS: amai-observe.service graceful HTTP drain timeout is 300s"
fi

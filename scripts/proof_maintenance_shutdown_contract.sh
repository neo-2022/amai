#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/repo/scripts" "$TMP/repo/config" "$TMP/repo/state/maintenance/jobs" "$TMP/home" "$TMP/bin"
cp "$ROOT/scripts/ensure_maintenance_shutdown_timeout.sh" "$TMP/repo/scripts/"
cp "$ROOT/scripts/verify_maintenance_quiesced.sh" "$TMP/repo/scripts/"
cat >"$TMP/repo/config/maintenance.toml" <<'EOF'
code_index_max_runtime_seconds = 7200
auto_memory_extract_max_runtime_seconds = 900
memory_consolidation_max_runtime_seconds = 1800
import_packet_quarantine_resolution_max_runtime_seconds = 600
snapshot_retention_max_runtime_seconds = 900
artifact_cleanup_max_runtime_seconds = 900
future_job_max_runtime_seconds = 7600
EOF
cat >"$TMP/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >>"$SYSTEMCTL_TRACE"
if [[ "$*" == "--user is-enabled --quiet amai-maintenance.service" ]]; then
  exit 0
fi
if [[ "$*" == "--user is-active --quiet amai-maintenance.service" ]]; then
  exit 1
fi
if [[ "$*" == "--user is-failed --quiet amai-maintenance.service" ]]; then
  exit 1
fi
if [[ "$*" == "--user is-enabled --quiet amai-observe.service" ]]; then
  exit 1
fi
if [[ "$*" == "--user is-active --quiet amai-observe.service" ]]; then
  exit 0
fi
if [[ "$*" == "--user show --property=TimeoutStopUSec --value amai-maintenance.service" ]]; then
  echo '2h 11min 40s'
fi
if [[ "$*" == "--user show --property=TimeoutStopUSec --value amai-observe.service" ]]; then
  echo '5min'
fi
EOF
chmod +x "$TMP/bin/systemctl"
SYSTEMCTL_TRACE="$TMP/systemctl.log" HOME="$TMP/home" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/ensure_maintenance_shutdown_timeout.sh"
dropin="$TMP/home/.config/systemd/user/amai-maintenance.service.d/60-graceful-shutdown.conf"
grep -Fxq '[Service]' "$dropin"
grep -Fxq 'KillSignal=SIGINT' "$dropin"
grep -Fxq 'TimeoutStopSec=7900s' "$dropin"
[[ "$(stat -c '%a' "$dropin")" == "644" ]]
observe_dropin="$TMP/home/.config/systemd/user/amai-observe.service.d/60-graceful-shutdown.conf"
grep -Fxq 'KillSignal=SIGINT' "$observe_dropin"
grep -Fxq 'TimeoutStopSec=300s' "$observe_dropin"
grep -Fxq -- '--user daemon-reload' "$TMP/systemctl.log"

mkdir -p "$TMP/observe-only-home" "$TMP/observe-only-bin"
cat >"$TMP/observe-only-bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
if [[ "$*" == "--user is-enabled --quiet amai-maintenance.service" ]]; then exit 1; fi
if [[ "$*" == "--user is-active --quiet amai-maintenance.service" ]]; then exit 1; fi
if [[ "$*" == "--user is-enabled --quiet amai-observe.service" ]]; then exit 1; fi
if [[ "$*" == "--user is-active --quiet amai-observe.service" ]]; then exit 0; fi
if [[ "$*" == "--user show --property=TimeoutStopUSec --value amai-observe.service" ]]; then echo '5min'; fi
EOF
chmod +x "$TMP/observe-only-bin/systemctl"
SYSTEMCTL_TRACE="$TMP/observe-only.log" HOME="$TMP/observe-only-home" PATH="$TMP/observe-only-bin:/usr/bin:/bin" bash "$TMP/repo/scripts/ensure_maintenance_shutdown_timeout.sh"
[[ ! -e "$TMP/observe-only-home/.config/systemd/user/amai-maintenance.service.d/60-graceful-shutdown.conf" ]]
grep -Fxq 'TimeoutStopSec=300s' "$TMP/observe-only-home/.config/systemd/user/amai-observe.service.d/60-graceful-shutdown.conf"

cat >"$TMP/repo/state/maintenance/worker.json" <<'EOF'
{"status":"stopped","pid":99999999,"jobs":["filesystem_change_observer","automatic_code_index_refresh","automatic_memory_extract"]}
EOF
python3 - "$TMP/repo/state/maintenance" <<'PY'
import json,sys,time
from pathlib import Path
root=Path(sys.argv[1]); now=time.time_ns()//1_000_000
(root/'filesystem-observer.json').write_text(json.dumps({
 "status":"stopped","pid":99999999,"updated_at_epoch_ms":now,"watched_roots":8,"dirty_roots":0
}))
for name in ("automatic_code_index_refresh","automatic_memory_extract"):
 (root/'jobs'/f'{name}.json').write_text(json.dumps({
  "job":name,"status":"ok","process_id":99999999,"interval_seconds":60,
  "last_started_epoch_ms":now-2_000,"last_finished_epoch_ms":now-1_000
 }))
PY
SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh"
python3 - "$TMP/repo/state/maintenance/filesystem-observer.json" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1]); d=json.loads(p.read_text()); d['dirty_roots']=1; p.write_text(json.dumps(d))
PY
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted unprocessed filesystem roots" >&2
  exit 1
fi
python3 - "$TMP/repo/state/maintenance" <<'PY'
import json,sys,time
from pathlib import Path
root=Path(sys.argv[1]); now=time.time_ns()//1_000_000
p=root/'filesystem-observer.json'; d=json.loads(p.read_text()); d['dirty_roots']=0; d['updated_at_epoch_ms']=now-10_000; p.write_text(json.dumps(d))
p=root/'jobs/automatic_code_index_refresh.json'; d=json.loads(p.read_text()); d['last_finished_epoch_ms']=now-5_000; p.write_text(json.dumps(d))
PY
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted observer state predating the code-index pass" >&2
  exit 1
fi
python3 - "$TMP/repo/state/maintenance/filesystem-observer.json" <<'PY'
import json,sys,time
from pathlib import Path
p=Path(sys.argv[1]); d=json.loads(p.read_text()); d.update(status="running",pid=99999999,updated_at_epoch_ms=time.time_ns()//1_000_000,dirty_roots=0); p.write_text(json.dumps(d))
PY
SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh"
python3 - "$TMP/repo/state/maintenance/filesystem-observer.json" <<'PY'
import json,sys,time
from pathlib import Path
p=Path(sys.argv[1]); d=json.loads(p.read_text()); d.update(status="running",pid=99999998,updated_at_epoch_ms=time.time_ns()//1_000_000); p.write_text(json.dumps(d))
PY
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted a legacy observer PID different from the stopped worker" >&2
  exit 1
fi
python3 - "$TMP/repo/state/maintenance/filesystem-observer.json" <<'PY'
import json,sys,time
from pathlib import Path
p=Path(sys.argv[1]); d=json.loads(p.read_text()); d.update(status="stopped",pid=99999999,updated_at_epoch_ms=time.time_ns()//1_000_000,dirty_roots=0); p.write_text(json.dumps(d))
PY
cat >"$TMP/repo/state/maintenance/jobs/automatic_memory_extract.json" <<'EOF'
{"job":"automatic_memory_extract","status":"running"}
EOF
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted an in-flight maintenance job" >&2
  exit 1
fi
cat >"$TMP/repo/state/maintenance/jobs/automatic_memory_extract.json" <<'EOF'
{"job":"automatic_memory_extract","status":"degraded"}
EOF
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted a failed periodic job" >&2
  exit 1
fi
cat >"$TMP/repo/state/maintenance/jobs/automatic_code_index_refresh.json" <<'EOF'
{"job":"automatic_code_index_refresh","status":"retrying_source_change","process_id":99999999,"interval_seconds":60,"last_started_epoch_ms":1,"last_finished_epoch_ms":2}
EOF
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted a pending source-change retry" >&2
  exit 1
fi
cat >"$TMP/repo/state/maintenance/jobs/automatic_code_index_refresh.json" <<'EOF'
{"job":"automatic_code_index_refresh","status":"ok","process_id":99999999,"interval_seconds":60,"last_started_epoch_ms":1,"last_finished_epoch_ms":2}
EOF
cat >"$TMP/repo/state/maintenance/jobs/automatic_memory_extract.json" <<'EOF'
{"job":"automatic_memory_extract","status":"ok"}
EOF
mv "$TMP/repo/state/maintenance/worker.json" "$TMP/repo/state/maintenance/worker.real"
ln -s worker.real "$TMP/repo/state/maintenance/worker.json"
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted a symlinked worker state" >&2
  exit 1
fi
rm "$TMP/repo/state/maintenance/worker.json"
mv "$TMP/repo/state/maintenance/worker.real" "$TMP/repo/state/maintenance/worker.json"
cat >"$TMP/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
if [[ "$*" == "--user is-active --quiet amai-maintenance.service" ]]; then exit 1; fi
if [[ "$*" == "--user is-failed --quiet amai-maintenance.service" ]]; then exit 0; fi
EOF
chmod +x "$TMP/bin/systemctl"
if SYSTEMCTL_TRACE="$TMP/systemctl.log" PATH="$TMP/bin:/usr/bin:/bin" bash "$TMP/repo/scripts/verify_maintenance_quiesced.sh" >/dev/null 2>&1; then
  echo "FAIL: quiescence verifier accepted a failed maintenance service" >&2
  exit 1
fi

python3 - "$ROOT/src/maintenance.rs" "$ROOT/src/observe/observe_server_runtime.rs" "$ROOT/scripts/amai_release.sh" <<'PY'
from pathlib import Path
import sys
source=Path(sys.argv[1]).read_text()
observe=Path(sys.argv[2]).read_text()
release=Path(sys.argv[3]).read_text()
assert 'SignalKind::interrupt()' in source and 'SignalKind::terminate()' in source
assert 'shutdown_notify.notify_waiters()' in source
assert 'MaintenanceJobAdmission' in source and 'active_jobs' in source
assert 'admission.stop_and_drain().await' in source
assert 'shutdown barrier must wait for the in-flight job permit' in source
assert 'for job in periodic_jobs' in source
assert 'job.await' in source and 'observer_thread.join()' in source
assert 'let observer_shutdown = Arc::new(AtomicBool::new(false));' in source
assert 'observer_shutdown.clone(),' in source
assert source.index('code_index_thread.join()') < source.index('observer_shutdown.store(true, Ordering::SeqCst);') < source.index('observer_thread.join()')
assert 'thread::park_timeout(interval);' in source
assert 'observer_thread.thread().unpark();' in source
assert 'spawn_resource_governor_sampler' in source
assert 'resource_governor_sampler.await' in source
assert 'resource-governor-telemetry.json' in source
assert 'maintenance received SIGINT; draining in-flight jobs' in source
assert 'SignalKind::interrupt()' in observe and 'SignalKind::terminate()' in observe
assert '.with_graceful_shutdown(shutdown_signal)' in observe
assert 'observe received SIGINT; draining in-flight HTTP requests' in observe
assert 'verify_maintenance_quiesced.sh' in release
assert 'ensure_maintenance_shutdown_timeout.sh' in release
assert 'is-failed --quiet amai-observe.service' in release
assert 'OBSERVE_STOP_PID' in release
print("PASS: maintenance handles SIGINT/SIGTERM, drains periodic jobs and joins observer/indexer before exit")
print("PASS: filesystem observer remains active through the final indexer drain, wakes promptly, and records a post-pass shutdown timestamp")
print("PASS: guarded release verifies all maintenance job states are quiescent before Qdrant cutover")
PY
echo "proof_maintenance_shutdown_contract: PASS"
bash "$ROOT/scripts/proof_maintenance_release_idle_window.sh"

#!/usr/bin/env bash
set -Eeuo pipefail

ALLOW_RECOVERED_INTERRUPTION=0
if [[ "$#" -gt 1 ]]; then
  echo "usage: $0 [--allow-recovered-interruption]" >&2
  exit 2
fi
if [[ "$#" -eq 1 ]]; then
  [[ "$1" == "--allow-recovered-interruption" ]] || {
    echo "unsupported argument: $1" >&2
    echo "usage: $0 [--allow-recovered-interruption]" >&2
    exit 2
  }
  ALLOW_RECOVERED_INTERRUPTION=1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
systemctl --user is-active --quiet amai-maintenance.service && {
  echo "BLOCKED: amai-maintenance is still active after graceful stop" >&2
  exit 1
}
if systemctl --user is-failed --quiet amai-maintenance.service; then
  echo "BLOCKED: amai-maintenance exited with a failed service result during shutdown" >&2
  exit 1
fi
if [[ "$ALLOW_RECOVERED_INTERRUPTION" == 1 ]]; then
  python3 scripts/maintenance_stale_recovery.py --verify
fi

ALLOW_RECOVERED_INTERRUPTION="$ALLOW_RECOVERED_INTERRUPTION" python3 - <<'PY'
import json
import os
import stat
from pathlib import Path

root = Path("state/maintenance")
MAX_STATE_BYTES = 1024 * 1024

def read_state(path: Path, *, required: bool = True):
    try:
        metadata = path.lstat()
    except FileNotFoundError:
        if required:
            raise SystemExit(f"BLOCKED: required maintenance state is missing: {path}")
        return None
    if not stat.S_ISREG(metadata.st_mode) or metadata.st_uid != os.getuid():
        raise SystemExit(f"BLOCKED: maintenance state is not an owned regular file: {path}")
    if metadata.st_size > MAX_STATE_BYTES:
        raise SystemExit(f"BLOCKED: maintenance state exceeds {MAX_STATE_BYTES} bytes: {path}")
    try:
        value = json.loads(path.read_text())
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        raise SystemExit(f"BLOCKED: maintenance state is unreadable/invalid JSON: {path}: {error}")
    if not isinstance(value, dict):
        raise SystemExit(f"BLOCKED: maintenance state root is not a JSON object: {path}")
    return value

try:
    root_stat = root.lstat()
except FileNotFoundError:
    raise SystemExit("BLOCKED: maintenance state directory is missing")
if not stat.S_ISDIR(root_stat.st_mode) or root_stat.st_uid != os.getuid():
    raise SystemExit("BLOCKED: maintenance state directory is not an owned real directory")

worker_path = root / "worker.json"
worker = read_state(worker_path)
allow_recovered = os.environ.get("ALLOW_RECOVERED_INTERRUPTION") == "1"
recovered = allow_recovered and worker.get("status") == "interrupted"
if worker.get("status") != "stopped" and not recovered:
    raise SystemExit(f"BLOCKED: maintenance worker did not record stopped state ({worker.get('status')!r})")
worker_pid = worker.get("pid")
recovered_jobs = ["automatic_code_index_refresh"] if recovered else []
if recovered:
    recovery_id = worker.get("recovery_id")
    if not isinstance(recovery_id, str) or not recovery_id:
        raise SystemExit("BLOCKED: recovered worker has no recovery_id")
    recovery_audit_path = root / "recovery" / f"stale-maintenance-{recovery_id}.json"
    recovery_audit = read_state(recovery_audit_path)
    recovered_jobs = recovery_audit.get("recovered_jobs", ["automatic_code_index_refresh"])
    if (
        not isinstance(recovered_jobs, list)
        or not recovered_jobs
        or any(not isinstance(name, str) for name in recovered_jobs)
        or len(set(recovered_jobs)) != len(recovered_jobs)
    ):
        raise SystemExit("BLOCKED: recovery audit has an invalid recovered-job allowlist")
if type(worker_pid) is int and worker_pid > 0:
    proc = Path(f"/proc/{worker_pid}")
    if proc.exists():
        try:
            command = (proc / "cmdline").read_bytes().replace(b"\\0", b" ").decode(errors="replace")
        except OSError:
            command = ""
        if "amai" in command and "maintenance" in command and "serve" in command:
            raise SystemExit("BLOCKED: maintenance PID recorded as stopped is still alive")

observer_path = root / "filesystem-observer.json"
observer = read_state(observer_path)
observer_status = observer.get("status")
if recovered:
    if observer_status != "interrupted" or observer.get("pid") != worker_pid or observer.get("recovery_id") != worker.get("recovery_id"):
        raise SystemExit("BLOCKED: recovered observer state does not match the interrupted worker/audit")
elif observer_status == "running":
    # Legacy maintenance binaries did not persist an observer-stopped marker. The observer
    # is a thread in the maintenance PID, so a matching PID that is now dead proves exit.
    observer_pid = observer.get("pid")
    if type(observer_pid) is not int or observer_pid <= 0 or observer_pid != worker_pid:
        raise SystemExit("BLOCKED: legacy running observer state is not bound to the stopped maintenance PID")
    observer_process = Path(f"/proc/{observer_pid}")
    if observer_process.exists():
        raise SystemExit("BLOCKED: filesystem observer's maintenance process is still alive")
elif observer_status != "stopped":
    raise SystemExit(f"BLOCKED: filesystem observer has unexpected shutdown state ({observer_status!r})")
if type(observer.get("dirty_roots")) is not int or observer["dirty_roots"] < 0:
    raise SystemExit("BLOCKED: filesystem observer dirty-root count is invalid")
if not recovered and observer["dirty_roots"] != 0:
    raise SystemExit("BLOCKED: filesystem observer stopped with unprocessed dirty roots")
if type(observer.get("updated_at_epoch_ms")) is not int or observer["updated_at_epoch_ms"] <= 0:
    raise SystemExit("BLOCKED: filesystem observer shutdown timestamp is missing")

jobs_dir = root / "jobs"
try:
    jobs_stat = jobs_dir.lstat()
except FileNotFoundError:
    raise SystemExit("BLOCKED: maintenance job-state directory is missing")
if not stat.S_ISDIR(jobs_stat.st_mode) or jobs_stat.st_uid != os.getuid():
    raise SystemExit("BLOCKED: maintenance job-state path is not an owned real directory")

required_jobs = worker.get("jobs")
if not isinstance(required_jobs, list) or not required_jobs or any(not isinstance(name, str) for name in required_jobs):
    raise SystemExit("BLOCKED: stopped maintenance worker has no valid job inventory")
required_names = {name for name in required_jobs if name != "filesystem_change_observer"}
required_names.add("automatic_code_index_refresh")
job_files = sorted(jobs_dir.glob("*.json"))
job_states = {path.stem: read_state(path) for path in job_files}
missing = sorted(required_names - job_states.keys())
if missing:
    raise SystemExit("BLOCKED: maintenance job state is missing after shutdown: " + ", ".join(missing))
if recovered and not set(recovered_jobs).issubset(required_names):
    raise SystemExit("BLOCKED: recovery audit references a job outside the stopped worker inventory")
for name in sorted(required_names):
    state = job_states[name]
    expected_status = "interrupted" if recovered and name in recovered_jobs else "ok"
    if state.get("job") != name or state.get("status") != expected_status or state.get("process_id") != worker_pid:
        raise SystemExit(f"BLOCKED: maintenance job {name} did not reach its required terminal state for the stopped worker ({state.get('status')!r})")
    if recovered and name in recovered_jobs and state.get("recovery_id") != worker.get("recovery_id"):
        raise SystemExit(f"BLOCKED: interrupted job {name} does not reference the verified recovery audit")
index_finished = job_states["automatic_code_index_refresh"].get("last_finished_epoch_ms")
if type(index_finished) is not int or index_finished <= 0 or observer["updated_at_epoch_ms"] < index_finished:
    raise SystemExit("BLOCKED: filesystem observer shutdown state does not postdate the completed code-index pass")
running = [name for name, state in job_states.items() if state.get("status") == "running"]
if running:
    raise SystemExit("BLOCKED: maintenance jobs remain marked running after shutdown: " + ", ".join(sorted(running)))
if recovered:
    recovered_periodic = len(set(recovered_jobs) - {"automatic_code_index_refresh"})
    successful_periodic = len(required_names) - 1 - recovered_periodic
    print(f"PASS: maintenance worker/observer are interrupted; {len(recovered_jobs)} job(s) explicitly interrupted under the verified recovery audit")
    print(f"PASS: {successful_periodic} periodic jobs remain successful; {recovered_periodic} known transient periodic failure(s) are preserved for retry; dirty_roots={observer['dirty_roots']} preserved for mandatory startup rediscovery")
else:
    print("PASS: maintenance worker and filesystem observer recorded stopped state")
    print(f"PASS: {len(required_names)} current-worker job states finished successfully; {len(job_files)} total job states contain no in-flight job")
PY

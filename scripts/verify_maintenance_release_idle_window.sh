#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

CHECKPOINTED=0
if [[ "$#" -gt 1 ]]; then
  echo "usage: $0 [--checkpointed]" >&2
  exit 2
fi
if [[ "$#" -eq 1 ]]; then
  [[ "$1" == "--checkpointed" ]] || { echo "unsupported argument: $1" >&2; exit 2; }
  CHECKPOINTED=1
fi

CHECKPOINTED="$CHECKPOINTED" python3 - <<'PY'
import fcntl
import json
import os
import stat
import time
import tomllib
from pathlib import Path

root = Path("state/maintenance")
jobs_dir = root / "jobs"
margin_ms = 30_000
now_ms = time.time_ns() // 1_000_000
max_bytes = 1024 * 1024

def read_object(path: Path):
    try:
        metadata = path.lstat()
    except FileNotFoundError:
        raise SystemExit(f"BLOCKED: required idle-window state is missing: {path}")
    if not stat.S_ISREG(metadata.st_mode) or metadata.st_uid != os.getuid():
        raise SystemExit(f"BLOCKED: idle-window state is not an owned regular file: {path}")
    if metadata.st_size > max_bytes:
        raise SystemExit(f"BLOCKED: idle-window state exceeds {max_bytes} bytes: {path}")
    try:
        value = json.loads(path.read_text())
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        raise SystemExit(f"BLOCKED: idle-window state is unreadable/invalid JSON: {path}: {error}")
    if not isinstance(value, dict):
        raise SystemExit(f"BLOCKED: idle-window state root is not a JSON object: {path}")
    return value

try:
    metadata = root.lstat()
except FileNotFoundError:
    raise SystemExit("BLOCKED: maintenance state directory is missing")
if not stat.S_ISDIR(metadata.st_mode) or metadata.st_uid != os.getuid():
    raise SystemExit("BLOCKED: maintenance state path is not an owned real directory")
try:
    jobs_metadata = jobs_dir.lstat()
except FileNotFoundError:
    raise SystemExit("BLOCKED: maintenance job-state directory is missing")
if not stat.S_ISDIR(jobs_metadata.st_mode) or jobs_metadata.st_uid != os.getuid():
    raise SystemExit("BLOCKED: maintenance job-state path is not an owned real directory")

worker = read_object(root / "worker.json")
observer = read_object(root / "filesystem-observer.json")
inventory = read_object(root / "code-index-inventory.json")
checkpointed = os.environ.get("CHECKPOINTED") == "1"
if checkpointed:
    lock_path = root / "automatic-code-index-refresh.lock"
    try:
        lock_stat = lock_path.lstat()
    except FileNotFoundError:
        raise SystemExit("BLOCKED: checkpointed release requires the indexer deployment lock file")
    if not stat.S_ISREG(lock_stat.st_mode) or lock_stat.st_uid != os.getuid() or stat.S_IMODE(lock_stat.st_mode) != 0o600:
        raise SystemExit("BLOCKED: checkpointed release indexer lock is not an owned mode-0600 regular file")
    lock_fd = os.open(lock_path, os.O_RDWR | os.O_NOFOLLOW)
    try:
        try:
            fcntl.flock(lock_fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            pass
        else:
            fcntl.flock(lock_fd, fcntl.LOCK_UN)
            raise SystemExit("BLOCKED: checkpointed release requires the guarded release process to hold the indexer lock")
    finally:
        os.close(lock_fd)
index_job_path = jobs_dir / "automatic_code_index_refresh.json"
index_job = read_object(index_job_path)

if worker.get("status") != "running" or type(worker.get("pid")) is not int or worker["pid"] <= 0:
    raise SystemExit("BLOCKED: maintenance worker is not in a live running state")
worker_pid = worker["pid"]
if type(worker.get("updated_at_epoch_ms")) is not int or not 0 <= now_ms - worker["updated_at_epoch_ms"] < 60_000:
    raise SystemExit("BLOCKED: maintenance worker heartbeat is stale or from the future")
if observer.get("status") != "running" or observer.get("pid") != worker_pid:
    raise SystemExit("BLOCKED: filesystem observer identity/status does not match maintenance worker")
if type(observer.get("updated_at_epoch_ms")) is not int:
    raise SystemExit("BLOCKED: filesystem observer heartbeat is missing")
try:
    with Path("config/code_index_maintenance.toml").open("rb") as handle:
        code_config = tomllib.load(handle)
except (OSError, tomllib.TOMLDecodeError) as error:
    raise SystemExit(f"BLOCKED: code-index maintenance schedule is unreadable: {error}")
watch_poll = code_config.get("watch_poll_seconds")
full_interval = code_config.get("full_reconcile_interval_seconds")
if type(watch_poll) is not int or watch_poll <= 0 or type(full_interval) is not int or full_interval <= 0:
    raise SystemExit("BLOCKED: code-index watch/full-reconcile intervals are invalid")
observer_age = now_ms - observer["updated_at_epoch_ms"]
observer_max_age_ms = watch_poll * 1000 + margin_ms if checkpointed else watch_poll * 1000 - margin_ms
if observer_max_age_ms <= 0 or observer_age < 0 or observer_age >= observer_max_age_ms:
    raise SystemExit("BLOCKED: filesystem observer poll is too old to guarantee the stop window")
if type(observer.get("watched_roots")) is not int or observer["watched_roots"] <= 0:
    raise SystemExit("BLOCKED: filesystem observer has no registered roots")
if type(observer.get("dirty_roots")) is not int or observer["dirty_roots"] < 0:
    raise SystemExit("BLOCKED: filesystem observer dirty-root count is invalid")
if observer["dirty_roots"] != 0 and not checkpointed:
    raise SystemExit("BLOCKED: filesystem observer still has dirty roots; use checkpointed mode only while the release pipeline holds the indexer lock")
index_finished = index_job.get("last_finished_epoch_ms")
if type(index_finished) is not int or index_finished <= 0 or observer["updated_at_epoch_ms"] < index_finished:
    raise SystemExit("BLOCKED: filesystem observer has not yet confirmed the post-pass dirty-root set")
last_full = inventory.get("last_full_reconciliation_epoch_ms")
if type(last_full) is not int or last_full <= 0 or last_full > now_ms:
    raise SystemExit("BLOCKED: last full code-index reconciliation is missing or has a future timestamp")
if last_full + full_interval * 1000 <= now_ms + margin_ms:
    raise SystemExit("BLOCKED: full code-index reconciliation is due inside the release idle window")
if index_job.get("status") != "ok":
    raise SystemExit(f"BLOCKED: automatic_code_index_refresh is not successful/idle ({index_job.get('status')!r})")

required_jobs = worker.get("jobs")
if not isinstance(required_jobs, list) or not required_jobs or any(not isinstance(name, str) for name in required_jobs):
    raise SystemExit("BLOCKED: maintenance worker job inventory is missing/invalid")
required_names = {name for name in required_jobs if name != "filesystem_change_observer"}
if "automatic_code_index_refresh" not in required_names:
    raise SystemExit("BLOCKED: maintenance worker inventory does not include automatic_code_index_refresh")

job_paths = {path.stem: path for path in jobs_dir.glob("*.json")}
missing = sorted(required_names - job_paths.keys())
if missing:
    raise SystemExit("BLOCKED: maintenance job state is missing: " + ", ".join(missing))
job_states = {name: read_object(path) for name, path in job_paths.items()}
for name, state in job_states.items():
    if state.get("status") == "running":
        raise SystemExit(f"BLOCKED: maintenance job {name} is still marked running")
for name in sorted(required_names):
    state = job_states[name]
    if state.get("job") != name or state.get("process_id") != worker_pid:
        raise SystemExit(f"BLOCKED: maintenance job {name} identity/PID mismatch")
    if state.get("status") != "ok":
        error = state.get("last_error")
        failures = state.get("consecutive_failures")
        known_trigger_race = (
            checkpointed
            and state.get("status") == "degraded"
            and type(failures) is int and failures > 0
            and isinstance(error, str)
            and "failed to provision the isolated evidence-trigger function owner" in error
            and "tuple concurrently updated" in error
        )
        if not known_trigger_race:
            raise SystemExit(f"BLOCKED: maintenance job {name} is not successful or an audited recoverable trigger-owner race ({state.get('status')!r})")
        continue
    if state.get("consecutive_failures") != 0 or state.get("last_error") not in (None, ""):
        raise SystemExit(f"BLOCKED: successful maintenance job {name} retains failure metadata")
    interval = state.get("interval_seconds")
    last_started = state.get("last_started_epoch_ms")
    last_finished = state.get("last_finished_epoch_ms")
    if (
        type(interval) is not int or interval <= 0
        or type(last_started) is not int or last_started <= 0 or last_started > now_ms
        or type(last_finished) is not int or last_finished < last_started or last_finished > now_ms
    ):
        raise SystemExit(f"BLOCKED: maintenance job {name} has no trustworthy completion/next-run bound")
    if name == "automatic_code_index_refresh":
        completed = state.get("last_finished_epoch_ms")
        if type(completed) is not int or completed <= 0:
            raise SystemExit("BLOCKED: code-index completion timestamp is missing")
        if checkpointed:
            # The release pipeline holds the deployment lock, so no next pass can start.
            continue
        next_due = completed + interval * 1000
    else:
        next_due = last_started + interval * 1000
    if next_due <= now_ms + margin_ms:
        raise SystemExit(f"BLOCKED: maintenance job {name} is due inside the {margin_ms // 1000}s release stop window")

print(
    "PASS: maintenance release stop window "
    f"(mode={'checkpointed' if checkpointed else 'strict-idle'}, "
    f"dirty_roots={observer['dirty_roots']} preserved for startup rediscovery, "
    f"observer_age_ms={observer_age}, "
    f"full_reconcile_due_in_ms={last_full + full_interval * 1000 - now_ms}, "
    f"periodic_jobs={len(required_names)}, safety_margin_ms={margin_ms})"
)
PY

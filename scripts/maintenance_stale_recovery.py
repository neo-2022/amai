#!/usr/bin/env python3
"""Fail-closed recovery for a stopped legacy maintenance worker with stale/degraded state.

This command never touches PostgreSQL, Qdrant, queue manifests, cursors, or source data.
It records an explicit interrupted state after either a verified graceful stop with a
degraded code-index job or an eligible signal-terminated worker, and proves that the next
worker will rediscover all active roots before release is allowed to proceed.
"""
from __future__ import annotations

import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import stat
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
STATE = ROOT / "state" / "maintenance"
JOBS = STATE / "jobs"
QUEUES = STATE / "code-index-queues"
RECOVERY = STATE / "recovery"
INDEX_LOCK = STATE / "automatic-code-index-refresh.lock"
RELEASE_LOCK = Path.home() / ".local" / "share" / "amai" / "release.lock"
MAX_STATE = 2 * 1024 * 1024
WORKER_VERSION = "automatic-maintenance-worker-state-v1"
OBSERVER_VERSION = "amai-filesystem-observer-v1"
JOB_VERSION = "automatic-maintenance-job-state-v1"
MANIFEST_VERSION = "automatic-code-index-queue-manifest-v2"
CURSOR_VERSION = "automatic-code-index-queue-cursor-v1"


def fail(message: str) -> None:
    raise SystemExit("BLOCKED: " + message)


def now_ms() -> int:
    return time.time_ns() // 1_000_000


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def assert_owned_directory(path: Path) -> None:
    try:
        st = path.lstat()
    except FileNotFoundError:
        fail(f"required state directory is missing: {path}")
    if not stat.S_ISDIR(st.st_mode) or st.st_uid != os.getuid():
        fail(f"state path is not an owned real directory: {path}")


def inspect_qdrant_cleanup_queue(path: Path) -> dict:
    """Allow the durable fairness cursor, but reject every pending/unknown queue entry."""
    assert_owned_directory(path)
    cursor_name = ".replay-cursor-v1"
    cursor_path = path / cursor_name
    cursor_hash = None
    try:
        cursor_stat = cursor_path.lstat()
    except FileNotFoundError:
        cursor_stat = None
    if cursor_stat is not None:
        if (
            not stat.S_ISREG(cursor_stat.st_mode)
            or cursor_stat.st_uid != os.getuid()
            or stat.S_IMODE(cursor_stat.st_mode) != 0o600
            or cursor_stat.st_size < 1
            or cursor_stat.st_size > 255
        ):
            fail("Qdrant orphan-cleanup replay cursor is not a bounded owned mode-0600 regular file")
        try:
            fd = os.open(cursor_path, os.O_RDONLY | os.O_NOFOLLOW)
        except OSError as exc:
            fail(f"Qdrant orphan-cleanup replay cursor cannot be opened without following symlinks: {exc}")
        try:
            opened = os.fstat(fd)
            if (
                not stat.S_ISREG(opened.st_mode)
                or opened.st_uid != os.getuid()
                or stat.S_IMODE(opened.st_mode) != 0o600
                or opened.st_size < 1
                or opened.st_size > 255
            ):
                fail("Qdrant orphan-cleanup replay cursor changed during inspection")
            raw = os.read(fd, 256)
        finally:
            os.close(fd)
        if (
            not raw
            or len(raw) > 255
            or b"\x00" in raw
            or b"/" in raw
            or b"\\" in raw
            or not raw.endswith(b".json")
            or raw in (b".json", b"..json")
        ):
            fail("Qdrant orphan-cleanup replay cursor does not contain a safe marker basename")
        cursor_hash = sha256(raw)

    marker_names = []
    for entry in path.iterdir():
        if entry.name == cursor_name:
            continue
        try:
            metadata = entry.lstat()
        except OSError as exc:
            fail(f"cannot inspect Qdrant orphan-cleanup queue entry {entry.name!r}: {exc}")
        if not stat.S_ISREG(metadata.st_mode) or metadata.st_uid != os.getuid():
            fail(f"Qdrant orphan-cleanup queue contains a non-regular or foreign-owned entry: {entry.name!r}")
        if not entry.name.endswith(".json"):
            fail(f"Qdrant orphan-cleanup queue contains an unknown non-marker entry: {entry.name!r}")
        marker_names.append(entry.name)
    return {
        "marker_count": len(marker_names),
        "marker_names": sorted(marker_names),
        "cursor_present": cursor_hash is not None,
        "cursor_sha256": cursor_hash,
    }


def read_json(path: Path, *, required: bool = True) -> dict | None:
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    except FileNotFoundError:
        if required:
            fail(f"required state file is missing: {path}")
        return None
    except OSError as exc:
        fail(f"state file cannot be opened without following symlinks: {path}: {exc}")
    try:
        st = os.fstat(fd)
        if not stat.S_ISREG(st.st_mode) or st.st_uid != os.getuid():
            fail(f"state path is not an owned regular file: {path}")
        if st.st_size > MAX_STATE:
            fail(f"state file exceeds {MAX_STATE} bytes: {path}")
        with os.fdopen(fd, "r", encoding="utf-8", closefd=False) as handle:
            raw = handle.read(MAX_STATE + 1)
        if len(raw.encode("utf-8")) > MAX_STATE:
            fail(f"state file exceeds {MAX_STATE} bytes while being read: {path}")
        try:
            value = json.loads(raw)
        except (UnicodeError, json.JSONDecodeError) as exc:
            fail(f"state file is unreadable or invalid JSON: {path}: {exc}")
    finally:
        os.close(fd)
    if not isinstance(value, dict):
        fail(f"state root is not a JSON object: {path}")
    return value


def atomic_json(path: Path, value: dict, mode: int | None = None) -> None:
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    parent_st = path.parent.lstat()
    if not stat.S_ISDIR(parent_st.st_mode) or parent_st.st_uid != os.getuid():
        fail(f"refusing unsafe state directory: {path.parent}")
    if path.exists() or path.is_symlink():
        st = path.lstat()
        if not stat.S_ISREG(st.st_mode) or st.st_uid != os.getuid():
            fail(f"refusing to replace non-owned/non-regular state: {path}")
        if mode is None:
            mode = stat.S_IMODE(st.st_mode)
    if mode is None:
        mode = 0o600
    tmp = path.with_name(path.name + f".tmp-{os.getpid()}")
    payload = (json.dumps(value, indent=2, sort_keys=True) + "\n").encode()
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, mode)
    try:
        with os.fdopen(fd, "wb", closefd=True) as handle:
            handle.write(payload)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(tmp, path)
        dfd = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
        try:
            os.fsync(dfd)
        finally:
            os.close(dfd)
    finally:
        try:
            tmp.unlink()
        except FileNotFoundError:
            pass


def systemd_property(name: str) -> str:
    result = subprocess.run(
        ["systemctl", "--user", "show", "--property=" + name, "--value", "amai-maintenance.service"],
        cwd=ROOT, text=True, capture_output=True, check=False,
    )
    if result.returncode != 0:
        fail(f"cannot read systemd property {name}: {result.stderr.strip()}")
    return result.stdout.strip()


def service_identity() -> dict:
    values = {key: systemd_property(key) for key in (
        "ActiveState", "SubState", "MainPID", "ExecMainPID", "ExecMainCode",
        "ExecMainStatus", "InvocationID", "ExecMainStartTimestamp", "ExecMainExitTimestamp", "Result",
    )}
    if values["ActiveState"] != "inactive" or values["SubState"] != "dead" or values["MainPID"] != "0":
        fail(f"maintenance service is not conclusively inactive/dead: {values}")
    graceful_exit = values["ExecMainCode"] == "1" and values["ExecMainStatus"] == "0"
    signal_exit = values["ExecMainCode"] == "2" and values["ExecMainStatus"] in ("2", "15")
    if (
        not values["InvocationID"] or not (graceful_exit or signal_exit)
        or values["Result"] != "success"
        or not values["ExecMainStartTimestamp"] or not values["ExecMainExitTimestamp"]
    ):
        fail(f"service exit is neither a clean graceful shutdown nor an eligible signal-terminated invocation: {values}")
    values["graceful_exit"] = graceful_exit
    try:
        values["exec_main_pid"] = int(values["ExecMainPID"])
    except ValueError:
        fail("systemd does not expose a valid ExecMainPID for the stopped invocation")
    if values["exec_main_pid"] <= 0:
        fail("systemd ExecMainPID is missing for the stopped invocation")
    return values


def assert_no_live_worker(pid: int) -> None:
    if Path(f"/proc/{pid}").exists():
        fail(f"recorded maintenance PID {pid} still exists; refusing recovery/PID-reuse ambiguity")
    proc = Path("/proc")
    for entry in proc.iterdir():
        if not entry.name.isdigit():
            continue
        try:
            status_text = (entry / "status").read_text()
            uid_line = next(line for line in status_text.splitlines() if line.startswith("Uid:"))
            process_uid = int(uid_line.split()[1])
        except (FileNotFoundError, ProcessLookupError):
            continue
        except (OSError, StopIteration, ValueError):
            fail(f"cannot establish process ownership for PID {entry.name}")
        if process_uid != os.getuid():
            continue
        try:
            cmd = (entry / "cmdline").read_bytes().split(b"\0")
        except ProcessLookupError:
            continue
        except PermissionError:
            fail(f"cannot inspect same-user process {entry.name}; refusing to assume no maintenance worker exists")
        except OSError:
            continue
        args = [part.decode(errors="replace") for part in cmd if part]
        if "maintenance" not in args or "serve" not in args:
            continue
        try:
            exe = os.readlink(entry / "exe")
        except ProcessLookupError:
            continue
        except PermissionError:
            fail(f"cannot identify same-user maintenance process {entry.name}")
        except OSError:
            continue
        exe_name = os.path.basename(exe).removesuffix(" (deleted)")
        argv0_name = os.path.basename(args[0]) if args else ""
        if exe_name == "amai" or argv0_name == "amai":
            fail(f"another live Amai maintenance worker exists (PID {entry.name})")


def open_owned_lock(path: Path, *, expected_mode: int | None = None) -> int:
    try:
        st = path.lstat()
    except FileNotFoundError:
        fail(f"required lock file is missing: {path}")
    if not stat.S_ISREG(st.st_mode) or st.st_uid != os.getuid():
        fail(f"lock path is not an owned regular file: {path}")
    if expected_mode is not None and stat.S_IMODE(st.st_mode) != expected_mode:
        fail(f"lock file mode mismatch for {path}: expected {expected_mode:o}, got {stat.S_IMODE(st.st_mode):o}")
    return os.open(path, os.O_RDWR | os.O_NOFOLLOW)


def assert_lock_free(path: Path, *, expected_mode: int | None = None) -> None:
    fd = open_owned_lock(path, expected_mode=expected_mode)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            fail(f"lock is held: {path}")
        fcntl.flock(fd, fcntl.LOCK_UN)
    finally:
        os.close(fd)


def assert_lock_held(path: Path, *, expected_mode: int | None = None) -> None:
    fd = open_owned_lock(path, expected_mode=expected_mode)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return
        fcntl.flock(fd, fcntl.LOCK_UN)
        fail(f"expected guarded release pipeline to hold lock, but it is free: {path}")
    finally:
        os.close(fd)


def assert_indexer_lock_held_by_guarded_release(path: Path) -> None:
    """Prove FD 7 inherited from the guarded release holds this exact indexer lock."""
    fd = open_owned_lock(path, expected_mode=0o600)
    try:
        try:
            inherited = os.fstat(7)
        except OSError as exc:
            fail(f"guarded release indexer-lock descriptor 7 is unavailable: {exc}")
        target = os.stat(path, follow_symlinks=False)
        if (inherited.st_dev, inherited.st_ino) != (target.st_dev, target.st_ino):
            fail("guarded release descriptor 7 does not refer to the canonical indexer lock file")
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return
        fcntl.flock(fd, fcntl.LOCK_UN)
        fail("guarded release descriptor 7 does not hold the indexer lock")
    finally:
        os.close(fd)


def validate_queues() -> list[dict]:
    assert_owned_directory(QUEUES)
    manifests = sorted(QUEUES.glob("*.manifest.json"))
    cursors = sorted(QUEUES.glob("*.cursor.json"))
    if not manifests or len(manifests) != len(cursors):
        fail(f"queue manifest/cursor inventory mismatch: {len(manifests)} manifests, {len(cursors)} cursors")
    manifest_names = {p.name.removesuffix(".manifest.json") for p in manifests}
    cursor_names = {p.name.removesuffix(".cursor.json") for p in cursors}
    if manifest_names != cursor_names:
        fail("orphan queue manifest or cursor exists")
    records = []
    for manifest_path in manifests:
        key = manifest_path.name.removesuffix(".manifest.json")
        cursor_path = QUEUES / f"{key}.cursor.json"
        manifest = read_json(manifest_path)
        cursor = read_json(cursor_path)
        snapshot = manifest.get("snapshot")
        if manifest.get("artifact_version") != MANIFEST_VERSION or not isinstance(manifest.get("snapshot_id"), str):
            fail(f"unsupported or malformed queue manifest: {manifest_path.name}")
        if not isinstance(snapshot, dict):
            fail(f"queue manifest has no snapshot object: {manifest_path.name}")
        root = snapshot.get("root")
        project = snapshot.get("project_code")
        namespace = snapshot.get("namespace_code")
        changed = snapshot.get("changed_paths")
        revisions = snapshot.get("source_revisions")
        if not isinstance(root, str) or not root.startswith("/") or not isinstance(project, str) or not project or not isinstance(namespace, str) or not namespace:
            fail(f"queue snapshot identity is invalid: {manifest_path.name}")
        if not isinstance(changed, list) or not isinstance(revisions, dict):
            fail(f"queue snapshot path/revision inventory is invalid: {manifest_path.name}")
        for item in changed:
            if not isinstance(item, str):
                fail(f"queue contains a non-string changed path: {manifest_path.name}")
            rel = PurePosixPath(item)
            if rel.is_absolute() or not item or any(part in ("", ".", "..") for part in rel.parts):
                fail(f"queue contains an unsafe relative path: {manifest_path.name}")
        if cursor.get("artifact_version") != CURSOR_VERSION or cursor.get("snapshot_id") != manifest["snapshot_id"]:
            fail(f"queue cursor does not match its manifest: {key}")
        next_index = cursor.get("next_changed_path_index")
        if type(next_index) is not int or not 0 <= next_index <= len(changed):
            fail(f"queue cursor index is out of range: {key}")
        if cursor.get("complete") is not True or next_index != len(changed):
            fail(f"queue is not fully checkpointed; manual review required: {key}")
        records.append({
            "key": key, "project_code": project, "namespace_code": namespace,
            "root": root, "changed_paths": len(changed), "cursor_index": next_index,
            "snapshot_id": manifest["snapshot_id"],
            "manifest_sha256": sha256(manifest_path.read_bytes()),
            "cursor_sha256": sha256(cursor_path.read_bytes()),
        })
    return records


def load_runtime_state(service: dict) -> tuple[dict, dict, dict, dict, dict]:
    assert_owned_directory(STATE)
    assert_owned_directory(JOBS)
    worker = read_json(STATE / "worker.json")
    observer = read_json(STATE / "filesystem-observer.json")
    index_job = read_json(JOBS / "automatic_code_index_refresh.json")
    graceful_exit = service.get("graceful_exit") is True
    expected_worker_states = ("stopped",) if graceful_exit else ("running", "interrupted")
    expected_observer_states = ("stopped",) if graceful_exit else ("running", "interrupted")
    expected_index_states = ("ok", "degraded", "retrying_source_change") if graceful_exit else ("running", "interrupted")
    if worker.get("artifact_version") != WORKER_VERSION or worker.get("status") not in expected_worker_states:
        fail("worker state does not match the verified graceful/signal-terminated service exit")
    pid = worker.get("pid")
    if type(pid) is not int or pid <= 0:
        fail("worker state PID is invalid")
    if observer.get("artifact_version") != OBSERVER_VERSION or observer.get("status") not in expected_observer_states or observer.get("pid") != pid:
        fail("observer state does not match the stopped worker identity")
    if index_job.get("artifact_version") != JOB_VERSION or index_job.get("job") != "automatic_code_index_refresh" or index_job.get("status") not in expected_index_states or index_job.get("process_id") != pid:
        fail("code-index job state does not match the stopped worker identity")
    if graceful_exit and index_job.get("status") == "ok" and (
        index_job.get("consecutive_failures") != 0 or index_job.get("last_error") not in (None, "")
    ):
        fail("successful code-index state has residual failure metadata")
    if type(observer.get("dirty_roots")) is not int or observer["dirty_roots"] < 0:
        fail("observer dirty-root count is invalid")
    required = worker.get("jobs")
    if (
        not isinstance(required, list)
        or not required
        or any(not isinstance(name, str) for name in required)
        or "automatic_code_index_refresh" not in required
    ):
        fail("worker job inventory is missing or invalid for automatic_code_index_refresh")
    required_names = {name for name in required if name != "filesystem_change_observer"}
    required_names.add("automatic_code_index_refresh")
    job_paths = {path.stem: path for path in JOBS.glob("*.json")}
    missing = sorted(required_names - job_paths.keys())
    if missing:
        fail("worker job inventory is missing state files: " + ", ".join(missing))

    recoverable_jobs = []
    if not graceful_exit:
        recoverable_jobs.append("automatic_code_index_refresh")
    elif index_job.get("status") == "degraded":
        error = index_job.get("last_error")
        failures = index_job.get("consecutive_failures")
        if (
            type(failures) is not int or failures <= 0
            or not isinstance(error, str)
            or not any(
                marker in error
                for marker in (
                    "permission denied for table evidence_nodes",
                    "permission denied for table task_evidence_edge_events",
                )
            )
        ):
            fail("graceful code-index recovery only accepts the audited evidence-trigger permission failure")
        recoverable_jobs.append("automatic_code_index_refresh")
    elif graceful_exit and index_job.get("status") == "retrying_source_change":
        error = index_job.get("last_error")
        failures = index_job.get("consecutive_failures")
        if (
            failures != 0
            or error != "source revision/inventory changed during indexing; stale generation was invalidated and a fast retry is scheduled"
        ):
            fail("graceful source-change recovery only accepts the exact audited stale-generation invalidation state")
        # The indexer deliberately discarded a stale source snapshot and scheduled a
        # rebuild. Preserve this terminal classification in the recovery audit and
        # force all active roots to be rediscovered by the next worker.
        recoverable_jobs.append("automatic_code_index_refresh")
    elif graceful_exit and observer["dirty_roots"] > 0:
        # The active pass has drained and committed its batch/cursor, but additional
        # roots remain queued in memory. Preserve the count and force startup rediscovery.
        recoverable_jobs.append("automatic_code_index_refresh")

    for name in sorted(required_names - {"automatic_code_index_refresh"}):
        state = read_json(job_paths[name])
        if state.get("job") != name or state.get("process_id") != pid:
            fail(f"required job identity/PID mismatch for {name}")
        if state.get("status") == "ok":
            started = state.get("last_started_epoch_ms")
            finished = state.get("last_finished_epoch_ms")
            if (
                type(started) is not int or type(finished) is not int
                or started <= 0 or finished < started
                or state.get("consecutive_failures") != 0
                or state.get("last_error") not in (None, "")
            ):
                fail(f"periodic job {name} has no trustworthy successful terminal state")
            continue
        error = state.get("last_error")
        failures = state.get("consecutive_failures")
        if (
            not graceful_exit
            or state.get("status") != "degraded"
            or type(failures) is not int
            or failures <= 0
            or not isinstance(error, str)
            or "failed to provision the isolated evidence-trigger function owner" not in error
            or "tuple concurrently updated" not in error
        ):
            fail(f"periodic job {name} is not successful or an explicitly recoverable trigger-owner concurrency failure")
        recoverable_jobs.append(name)

    if graceful_exit and not recoverable_jobs:
        fail("graceful recovery has no degraded/interrupted job requiring an explicit audited transition")
    for name, path in job_paths.items():
        if name in required_names:
            continue
        state = read_json(path)
        if (
            state.get("job") != name
            or state.get("status") not in ("ok", "degraded", "interrupted", "error")
        ):
            fail(f"unregistered stale job state is malformed or non-terminal: {name}")
    index_finished = index_job.get("last_finished_epoch_ms")
    if (
        type(index_finished) is not int
        or index_finished <= 0
        or type(observer.get("updated_at_epoch_ms")) is not int
        or observer["updated_at_epoch_ms"] < index_finished
    ):
        fail("stopped observer state does not postdate the last completed code-index attempt")
    inventory = read_json(STATE / "code-index-inventory.json")
    return worker, observer, index_job, inventory, {
        "required_jobs": required,
        "recoverable_jobs": sorted(recoverable_jobs),
    }


def source_rediscovery_contract() -> str:
    source = (ROOT / "src" / "maintenance.rs").read_text(encoding="utf-8")
    required = (
        "start_filesystem_change_observer(",
        "!initial_full_reconcile_due",
        "let initial_full_reconcile_due =",
        "let full_reconcile_due =",
        "valid_roots.clone()",
    )
    if not all(fragment in source for fragment in required):
        fail("source no longer proves initial-root rediscovery/full-reconciliation startup contract")
    return sha256(source.encode())


def recovery_path(invocation_id: str) -> Path:
    return RECOVERY / f"stale-maintenance-{invocation_id}.json"


def recover(apply: bool, *, release_lock_held: bool = False, indexer_lock_held_by_release: bool = False) -> None:
    if RECOVERY.exists() or RECOVERY.is_symlink():
        st = RECOVERY.lstat()
        if not stat.S_ISDIR(st.st_mode) or st.st_uid != os.getuid():
            fail("recovery audit directory is not an owned real directory")
    elif apply:
        RECOVERY.mkdir(mode=0o700, parents=True, exist_ok=False)
    service = service_identity()
    worker, observer, index_job, inventory, state_meta = load_runtime_state(service)
    pid = worker["pid"]
    if service["exec_main_pid"] != pid:
        fail(f"systemd ExecMainPID {service['exec_main_pid']} does not match persisted worker PID {pid}")
    assert_no_live_worker(pid)
    if indexer_lock_held_by_release:
        if not release_lock_held:
            fail("indexer-lock-held recovery requires the guarded release lock")
        assert_indexer_lock_held_by_guarded_release(INDEX_LOCK)
    else:
        assert_lock_free(INDEX_LOCK, expected_mode=0o600)
    if release_lock_held:
        assert_lock_held(RELEASE_LOCK)
    else:
        assert_lock_free(RELEASE_LOCK)
    queue_records = validate_queues()
    cleanup_dir = STATE / "qdrant-orphan-cleanup"
    cleanup_state = inspect_qdrant_cleanup_queue(cleanup_dir)
    if cleanup_state["marker_count"]:
        fail(f"{cleanup_state['marker_count']} Qdrant orphan-cleanup marker(s) remain; let the new worker replay them after release")
    source_sha = source_rediscovery_contract()
    if not apply:
        print(
            f"PASS: stale-maintenance recovery preflight; PID={pid}; "
            f"queues={len(queue_records)} complete; recoverable_jobs={','.join(state_meta['recoverable_jobs'])}; "
            f"dirty_roots={observer['dirty_roots']} will be preserved for startup rediscovery; no files changed"
        )
        return
    audit_path = recovery_path(service["InvocationID"])
    if audit_path.exists():
        audit = read_json(audit_path)
        if audit.get("phase") == "completed":
            verify()
            print(f"PASS: stale maintenance recovery already completed ({audit_path})")
            return
        if audit.get("phase") != "prepared":
            fail("existing recovery journal has an unknown phase")
        recovered_jobs = audit.get("recovered_jobs", ["automatic_code_index_refresh"])
        if recovered_jobs != state_meta["recoverable_jobs"]:
            fail("prepared recovery journal recovered-job inventory differs from the live preflight")
    else:
        recovered_jobs = state_meta["recoverable_jobs"]
        now = now_ms()
        previous_recoverable_jobs = {
            name: read_json(JOBS / f"{name}.json") for name in recovered_jobs
        }
        previous_recoverable_hashes = {
            name: sha256((JOBS / f"{name}.json").read_bytes()) for name in recovered_jobs
        }
        audit = {
            "artifact_version": "amai-stale-maintenance-recovery-v1",
            "recovery_id": service["InvocationID"],
            "phase": "prepared",
            "recovered_at_epoch_ms": now,
            "service": service,
            "old_pid": pid,
            "process_absent": True,
            "no_other_maintenance_worker": True,
            "indexer_lock_free": not indexer_lock_held_by_release,
            "indexer_lock_held_by_guarded_release": indexer_lock_held_by_release,
            "release_lock_free_at_recovery": not release_lock_held,
            "release_lock_held_by_guarded_pipeline": release_lock_held,
            "queue_validation": {
                "manifest_count": len(queue_records),
                "cursor_count": len(queue_records),
                "all_cursors_complete": True,
                "records": queue_records,
            },
            "qdrant_cleanup_markers_at_recovery": cleanup_state["marker_count"],
            "qdrant_cleanup_marker_names_at_recovery": cleanup_state["marker_names"],
            "qdrant_cleanup_cursor_present_at_recovery": cleanup_state["cursor_present"],
            "qdrant_cleanup_cursor_sha256_at_recovery": cleanup_state["cursor_sha256"],
            "previous_dirty_roots": observer["dirty_roots"],
            "rediscovery_required": True,
            "rediscovery_contract": "new worker marks every initial watched root dirty when full reconciliation is not due; otherwise it scans all valid roots",
            "rediscovery_source_sha256": source_sha,
            "recovered_jobs": recovered_jobs,
            "previous_state": {
                "worker": worker,
                "observer": observer,
                "index_job": index_job,
                "jobs": previous_recoverable_jobs,
            },
            "previous_state_sha256": {
                "worker": sha256((STATE / "worker.json").read_bytes()),
                "observer": sha256((STATE / "filesystem-observer.json").read_bytes()),
                "automatic_code_index_refresh": sha256((JOBS / "automatic_code_index_refresh.json").read_bytes()),
                "jobs": previous_recoverable_hashes,
            },
            "inventory_last_full_reconciliation_epoch_ms": inventory.get("last_full_reconciliation_epoch_ms"),
        }
        atomic_json(audit_path, audit, 0o600)

    # Complete or resume the journal. Preserve dirty roots and successful job states.
    # Only jobs explicitly allowlisted by the read-only preflight become interrupted.
    recovered_at = audit["recovered_at_epoch_ms"]
    recovery_id = audit["recovery_id"]
    recovered_jobs = audit.get("recovered_jobs", ["automatic_code_index_refresh"])
    if not isinstance(recovered_jobs, list) or not recovered_jobs or any(not isinstance(name, str) for name in recovered_jobs):
        fail("recovery journal has an invalid recovered-job inventory")
    previous_worker = audit["previous_state"]["worker"]
    previous_observer = audit["previous_state"]["observer"]
    worker_state = dict(previous_worker)
    worker_state.update(status="interrupted", updated_at_epoch_ms=recovered_at, recovery_id=recovery_id)
    observer_state = dict(previous_observer)
    observer_state.update(status="interrupted", updated_at_epoch_ms=recovered_at, recovery_id=recovery_id)

    expected_recovered = {"worker": worker_state, "observer": observer_state}
    state_paths = {"worker": STATE / "worker.json", "observer": STATE / "filesystem-observer.json"}
    previous_states = {"worker": previous_worker, "observer": previous_observer}
    previous_hashes = {
        "worker": audit["previous_state_sha256"]["worker"],
        "observer": audit["previous_state_sha256"]["observer"],
    }
    for name in recovered_jobs:
        if "jobs" in audit["previous_state"]:
            previous_job = audit["previous_state"]["jobs"].get(name)
            previous_hash = audit["previous_state_sha256"]["jobs"].get(name)
        elif name == "automatic_code_index_refresh":
            previous_job = audit["previous_state"]["index_job"]
            previous_hash = audit["previous_state_sha256"]["automatic_code_index_refresh"]
        else:
            fail(f"recovery journal has no previous state for recovered job {name}")
        if not isinstance(previous_job, dict) or not isinstance(previous_hash, str):
            fail(f"recovery journal has malformed previous state for recovered job {name}")
        job_state = dict(previous_job)
        if name == "automatic_code_index_refresh":
            recovery_error = (
                "code-index job interrupted for guarded release; durable queue cursors validated, "
                "original failure/success state preserved in the recovery audit, and active roots must be rediscovered"
            )
        else:
            recovery_error = (
                "periodic job interrupted after the known concurrent evidence-trigger owner provisioning race; "
                "original error preserved in the recovery audit for retry by the new worker"
            )
        job_state.update(
            status="interrupted",
            last_finished_epoch_ms=recovered_at,
            last_error=recovery_error,
            recovery_id=recovery_id,
        )
        expected_recovered[f"job:{name}"] = job_state
        state_paths[f"job:{name}"] = JOBS / f"{name}.json"
        previous_states[f"job:{name}"] = previous_job
        previous_hashes[f"job:{name}"] = previous_hash

    for name, path in state_paths.items():
        current = read_json(path)
        previous = previous_states[name]
        if current == previous:
            if sha256(path.read_bytes()) != previous_hashes[name]:
                fail(f"original state bytes changed during an incomplete recovery journal: {name}")
        elif current != expected_recovered[name]:
            fail(f"state file changed unexpectedly during an incomplete recovery journal: {name}")

    atomic_json(STATE / "worker.json", worker_state)
    atomic_json(STATE / "filesystem-observer.json", observer_state)
    for name in recovered_jobs:
        atomic_json(JOBS / f"{name}.json", expected_recovered[f"job:{name}"])
    audit["phase"] = "completed"
    audit["completed_at_epoch_ms"] = now_ms()
    audit["recovered_state_sha256"] = {
        "worker": sha256((STATE / "worker.json").read_bytes()),
        "observer": sha256((STATE / "filesystem-observer.json").read_bytes()),
        "jobs": {
            name: sha256((JOBS / f"{name}.json").read_bytes())
            for name in recovered_jobs
        },
    }
    atomic_json(audit_path, audit, 0o600)
    verify()
    print(
        f"PASS: stale maintenance recovery recorded; PID={pid}; recovered_jobs={','.join(recovered_jobs)}; "
        f"queues={len(queue_records)}/{len(queue_records)} complete; dirty_roots={observer['dirty_roots']} "
        f"preserved for full root rediscovery; audit={audit_path}"
    )


def verify() -> None:
    worker = read_json(STATE / "worker.json")
    recovery_id = worker.get("recovery_id")
    if not isinstance(recovery_id, str) or not recovery_id:
        fail("worker state has no recovery_id")
    audit_path = recovery_path(recovery_id)
    audit = read_json(audit_path)
    if audit.get("artifact_version") != "amai-stale-maintenance-recovery-v1" or audit.get("phase") != "completed" or audit.get("recovery_id") != recovery_id:
        fail("stale-maintenance recovery audit is missing or incomplete")
    indexer_lock_exclusion_proven = (
        (audit.get("indexer_lock_free") is True)
        != (audit.get("indexer_lock_held_by_guarded_release") is True)
    )
    if not all(audit.get(key) is True for key in (
        "process_absent", "no_other_maintenance_worker", "rediscovery_required",
    )) or not indexer_lock_exclusion_proven or not (
        audit.get("release_lock_free_at_recovery") is True
        or audit.get("release_lock_held_by_guarded_pipeline") is True
    ):
        fail("recovery audit does not contain every required process/lock/rediscovery proof")
    if audit.get("qdrant_cleanup_markers_at_recovery") != 0:
        fail("recovery audit does not prove an empty Qdrant orphan-cleanup queue")
    service = service_identity()
    if service.get("InvocationID") != recovery_id or service.get("exec_main_pid") != audit.get("old_pid"):
        fail("systemd invocation identity no longer matches recovery audit")
    pid = audit.get("old_pid")
    assert_no_live_worker(pid)
    # The release process intentionally holds this lock while invoking the verifier;
    # lock freedom was proved and recorded by the immutable recovery audit at apply time.
    records = validate_queues()
    cleanup_dir = STATE / "qdrant-orphan-cleanup"
    cleanup_state = inspect_qdrant_cleanup_queue(cleanup_dir)
    if (
        cleanup_state["marker_count"] != 0
        or audit.get("qdrant_cleanup_marker_names_at_recovery") != cleanup_state["marker_names"]
        or audit.get("qdrant_cleanup_cursor_present_at_recovery") != cleanup_state["cursor_present"]
        or audit.get("qdrant_cleanup_cursor_sha256_at_recovery") != cleanup_state["cursor_sha256"]
    ):
        fail("Qdrant orphan-cleanup markers/cursor changed or contain pending markers after recovery")
    queue_validation = audit.get("queue_validation")
    if not isinstance(queue_validation, dict):
        fail("recovery audit has no structured queue-validation record")
    recorded = queue_validation.get("records")
    if (
        queue_validation.get("manifest_count") != len(records)
        or queue_validation.get("cursor_count") != len(records)
        or queue_validation.get("all_cursors_complete") is not True
        or records != recorded
    ):
        fail("queue manifests/cursors changed or queue proof counts are inconsistent with the recovery audit")
    if audit.get("rediscovery_required") is not True or source_rediscovery_contract() != audit.get("rediscovery_source_sha256"):
        fail("source-root rediscovery contract is not proven by the current source tree")
    observer = read_json(STATE / "filesystem-observer.json")
    if worker.get("status") != "interrupted" or observer.get("status") != "interrupted":
        fail("recovered worker/observer states are not explicitly interrupted")
    if worker.get("pid") != pid or observer.get("pid") != pid:
        fail("recovered state PID identity mismatch")
    if worker.get("recovery_id") != recovery_id or observer.get("recovery_id") != recovery_id:
        fail("recovered worker/observer do not reference the same audit")
    if type(audit.get("previous_dirty_roots")) is not int or audit["previous_dirty_roots"] < 0 or observer.get("dirty_roots") != audit["previous_dirty_roots"]:
        fail("recovery changed or cannot prove the pre-existing dirty-root count")
    required = worker.get("jobs")
    if (
        not isinstance(required, list)
        or not required
        or any(not isinstance(name, str) for name in required)
        or "automatic_code_index_refresh" not in required
    ):
        fail("recovered worker job inventory is missing or invalid for automatic_code_index_refresh")
    required_names = {name for name in required if name != "filesystem_change_observer"}
    required_names.add("automatic_code_index_refresh")
    recovered_jobs = audit.get("recovered_jobs", ["automatic_code_index_refresh"])
    if (
        not isinstance(recovered_jobs, list)
        or not recovered_jobs
        or any(not isinstance(name, str) for name in recovered_jobs)
        or len(set(recovered_jobs)) != len(recovered_jobs)
        or not set(recovered_jobs).issubset(required_names)
    ):
        fail("recovery audit has an invalid recovered-job allowlist")
    for name in sorted(required_names):
        state = read_json(JOBS / f"{name}.json")
        if state.get("job") != name or state.get("process_id") != pid:
            fail(f"required job {name} no longer matches the recovered worker identity")
        if name in recovered_jobs:
            if state.get("status") != "interrupted" or state.get("recovery_id") != recovery_id:
                fail(f"recovered job {name} is not explicitly interrupted under this audit")
        elif state.get("status") != "ok":
            fail(f"non-recovered required job {name} is not a successful terminal state")
    for path in JOBS.glob("*.json"):
        if path.stem in required_names:
            continue
        state = read_json(path)
        if state.get("job") != path.stem or state.get("status") == "running":
            fail(f"unregistered stale job state is malformed or still running: {path.stem}")
    recovered_hashes = audit.get("recovered_state_sha256")
    if not isinstance(recovered_hashes, dict):
        fail("recovery audit does not bind rewritten state files")
    if "jobs" in recovered_hashes:
        if set(recovered_hashes) != {"worker", "observer", "jobs"} or not isinstance(recovered_hashes["jobs"], dict) or set(recovered_hashes["jobs"]) != set(recovered_jobs):
            fail("recovery audit does not bind the exact recovered-job state set")
        state_paths = {
            "worker": STATE / "worker.json",
            "observer": STATE / "filesystem-observer.json",
        }
        state_paths.update({f"job:{name}": JOBS / f"{name}.json" for name in recovered_jobs})
        expected_hashes = {
            "worker": recovered_hashes["worker"],
            "observer": recovered_hashes["observer"],
            **{f"job:{name}": recovered_hashes["jobs"][name] for name in recovered_jobs},
        }
    else:
        # Backward-compatible verification for earlier v1 recovery audits.
        if set(recovered_hashes) != {"worker", "observer", "automatic_code_index_refresh"} or recovered_jobs != ["automatic_code_index_refresh"]:
            fail("legacy recovery audit has an unexpected rewritten-state set")
        state_paths = {
            "worker": STATE / "worker.json",
            "observer": STATE / "filesystem-observer.json",
            "job:automatic_code_index_refresh": JOBS / "automatic_code_index_refresh.json",
        }
        expected_hashes = {
            "worker": recovered_hashes["worker"],
            "observer": recovered_hashes["observer"],
            "job:automatic_code_index_refresh": recovered_hashes["automatic_code_index_refresh"],
        }
    for name, path in state_paths.items():
        if sha256(path.read_bytes()) != expected_hashes[name]:
            fail(f"recovered state file changed after audit: {name}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--apply", action="store_true", help="record the explicit interrupted state after strict preflight")
    group.add_argument("--preflight", action="store_true", help="run all recovery checks without changing files")
    group.add_argument("--verify", action="store_true", help="verify a previously completed recovery without mutation")
    parser.add_argument(
        "--release-lock-held",
        action="store_true",
        help="require the guarded release pipeline to hold release.lock instead of requiring it free",
    )
    parser.add_argument(
        "--indexer-lock-held-by-release",
        action="store_true",
        help="require inherited FD 7 to hold the shared indexer lock; use only while guarded release retains it",
    )
    args = parser.parse_args()
    if args.apply:
        recover(
            True,
            release_lock_held=args.release_lock_held,
            indexer_lock_held_by_release=args.indexer_lock_held_by_release,
        )
    elif args.preflight:
        recover(
            False,
            release_lock_held=args.release_lock_held,
            indexer_lock_held_by_release=args.indexer_lock_held_by_release,
        )
    else:
        verify()
        print("PASS: recovered maintenance state, dead PID, queue integrity and root-rediscovery contract verified")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        fail(f"recovery operation failed closed: {exc}")

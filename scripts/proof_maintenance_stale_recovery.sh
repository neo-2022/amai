#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

make_fixture() {
  local name="$1" pid="$2" complete="$3"
  local repo="$TMP/$name/repo" home="$TMP/$name/home" bin="$TMP/$name/bin"
  mkdir -p "$repo/scripts" "$repo/src" "$repo/state/maintenance/jobs" "$repo/state/maintenance/code-index-queues" "$repo/state/maintenance/qdrant-orphan-cleanup" "$home/.local/share/amai" "$bin"
  cp "$ROOT/scripts/maintenance_stale_recovery.py" "$repo/scripts/"
  cp "$ROOT/scripts/verify_maintenance_quiesced.sh" "$repo/scripts/"
  cat >"$repo/src/maintenance.rs" <<'EOF'
start_filesystem_change_observer(
!initial_full_reconcile_due
let initial_full_reconcile_due =
let full_reconcile_due =
valid_roots.clone()
EOF
  cat >"$bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
case "$*" in
  *--property=ActiveState*) echo inactive ;;
  *--property=SubState*) echo dead ;;
  *--property=MainPID*) echo 0 ;;
  *--property=ExecMainPID*) echo "$FIXTURE_PID" ;;
  *--property=ExecMainCode*)
    [[ "${FIXTURE_EXIT_MODE:-signal}" == "graceful" ]] && echo 1 || echo 2
    ;;
  *--property=ExecMainStatus*)
    [[ "${FIXTURE_EXIT_MODE:-signal}" == "graceful" ]] && echo 0 || echo 15
    ;;
  *--property=InvocationID*) echo fixture-invocation-1234 ;;
  *--property=ExecMainStartTimestamp*) echo 'Sun 2026-11-08 19:34:11 MSK' ;;
  *--property=ExecMainExitTimestamp*) echo 'Sun 2026-11-08 20:10:02 MSK' ;;
  *--property=Result*) echo success ;;
  *'is-active --quiet amai-maintenance.service'*) exit 1 ;;
  *'is-failed --quiet amai-maintenance.service'*) exit 1 ;;
  *) echo "unexpected systemctl invocation: $*" >&2; exit 9 ;;
esac
EOF
  chmod +x "$bin/systemctl"
  touch "$repo/state/maintenance/automatic-code-index-refresh.lock" "$home/.local/share/amai/release.lock"
  chmod 600 "$repo/state/maintenance/automatic-code-index-refresh.lock" "$home/.local/share/amai/release.lock"
  printf 'fixture-marker.json' >"$repo/state/maintenance/qdrant-orphan-cleanup/.replay-cursor-v1"
  chmod 600 "$repo/state/maintenance/qdrant-orphan-cleanup/.replay-cursor-v1"
  cat >"$repo/state/maintenance/worker.json" <<EOF
{"artifact_version":"automatic-maintenance-worker-state-v1","status":"running","pid":$pid,"updated_at_epoch_ms":1794157781489,"jobs":["filesystem_change_observer","automatic_code_index_refresh","automatic_memory_extract"]}
EOF
  cat >"$repo/state/maintenance/filesystem-observer.json" <<EOF
{"artifact_version":"amai-filesystem-observer-v1","status":"running","pid":$pid,"updated_at_epoch_ms":1794157754737,"watched_roots":1,"dirty_roots":1}
EOF
  cat >"$repo/state/maintenance/jobs/automatic_code_index_refresh.json" <<EOF
{"artifact_version":"automatic-maintenance-job-state-v1","job":"automatic_code_index_refresh","status":"running","interval_seconds":60,"last_started_epoch_ms":1794155711562,"last_finished_epoch_ms":1794155651559,"last_success_epoch_ms":1794155651559,"consecutive_failures":0,"last_error":null,"process_id":$pid}
EOF
  cat >"$repo/state/maintenance/jobs/automatic_memory_extract.json" <<EOF
{"artifact_version":"automatic-maintenance-job-state-v1","job":"automatic_memory_extract","status":"ok","interval_seconds":300,"last_started_epoch_ms":1794157751662,"last_finished_epoch_ms":1794157751796,"last_success_epoch_ms":1794157751796,"consecutive_failures":0,"last_error":null,"process_id":$pid}
EOF
  # This stale terminal job file is not in the current worker inventory and must not
  # block recovery merely because an older worker PID wrote it.
  cat >"$repo/state/maintenance/jobs/client_limit_trend_analysis.json" <<'EOF'
{"artifact_version":"automatic-maintenance-job-state-v1","job":"client_limit_trend_analysis","status":"ok","interval_seconds":900,"last_started_epoch_ms":1794157751662,"last_finished_epoch_ms":1794157751796,"last_success_epoch_ms":1794157751796,"consecutive_failures":0,"last_error":null,"process_id":123456789}
EOF
  cat >"$repo/state/maintenance/code-index-inventory.json" <<'EOF'
{"artifact_version":"automatic-code-index-inventory-v3","last_full_reconciliation_epoch_ms":1794151692375}
EOF
  cat >"$repo/state/maintenance/code-index-queues/queue1.manifest.json" <<'EOF'
{"artifact_version":"automatic-code-index-queue-manifest-v2","snapshot_id":"snapshot-1","base_reconciliation_epoch_ms":1,"snapshot":{"root":"/tmp/project","project_code":"fixture","namespace_code":"default","changed_paths":["src/a.py"],"source_revisions":{"src/a.py":{"sha256":"abc","size_bytes":1}}}}
EOF
  local cursor_complete="$complete"
  local next_index=1
  [[ "$complete" == "true" ]] || next_index=0
  cat >"$repo/state/maintenance/code-index-queues/queue1.cursor.json" <<EOF
{"artifact_version":"automatic-code-index-queue-cursor-v1","snapshot_id":"snapshot-1","next_changed_path_index":$next_index,"complete":$cursor_complete}
EOF
  echo "$repo|$home|$bin"
}

IFS='|' read -r GOOD_REPO GOOD_HOME GOOD_BIN <<<"$(make_fixture good 987654321 true)"
export FIXTURE_PID=987654321 HOME="$GOOD_HOME" PATH="$GOOD_BIN:/usr/bin:/bin"
(
  cd "$GOOD_REPO"
  [[ ! -e state/maintenance/recovery ]] || { echo "FAIL: preflight fixture unexpectedly has a recovery directory" >&2; exit 1; }
  python3 scripts/maintenance_stale_recovery.py --preflight
  [[ ! -e state/maintenance/recovery ]] || { echo "FAIL: preflight created recovery state" >&2; exit 1; }
  python3 scripts/maintenance_stale_recovery.py --apply
  python3 scripts/maintenance_stale_recovery.py --verify
  bash scripts/verify_maintenance_quiesced.sh --allow-recovered-interruption
  if bash scripts/verify_maintenance_quiesced.sh >/dev/null 2>&1; then
    echo "FAIL: strict quiescence mode accepted recovered interruption without explicit opt-in" >&2
    exit 1
  fi
  if bash scripts/verify_maintenance_quiesced.sh --allow-pending-work >/dev/null 2>&1; then
    echo "FAIL: unsupported verifier argument was accepted" >&2
    exit 1
  fi
)

IFS='|' read -r PENDING_REPO PENDING_HOME PENDING_BIN <<<"$(make_fixture pending-qdrant-marker 987654327 true)"
printf '{}' >"$PENDING_REPO/state/maintenance/qdrant-orphan-cleanup/pending.json"
chmod 600 "$PENDING_REPO/state/maintenance/qdrant-orphan-cleanup/pending.json"
export FIXTURE_PID=987654327 HOME="$PENDING_HOME" PATH="$PENDING_BIN:/usr/bin:/bin"
(
  cd "$PENDING_REPO"
  if python3 scripts/maintenance_stale_recovery.py --preflight >/dev/null 2>&1; then
    echo "FAIL: recovery accepted a pending Qdrant cleanup marker" >&2
    exit 1
  fi
)

IFS='|' read -r BAD_CURSOR_REPO BAD_CURSOR_HOME BAD_CURSOR_BIN <<<"$(make_fixture symlink-qdrant-cursor 987654328 true)"
rm "$BAD_CURSOR_REPO/state/maintenance/qdrant-orphan-cleanup/.replay-cursor-v1"
ln -s /etc/passwd "$BAD_CURSOR_REPO/state/maintenance/qdrant-orphan-cleanup/.replay-cursor-v1"
export FIXTURE_PID=987654328 HOME="$BAD_CURSOR_HOME" PATH="$BAD_CURSOR_BIN:/usr/bin:/bin"
(
  cd "$BAD_CURSOR_REPO"
  if python3 scripts/maintenance_stale_recovery.py --preflight >/dev/null 2>&1; then
    echo "FAIL: recovery followed a symlinked Qdrant replay cursor" >&2
    exit 1
  fi
)

IFS='|' read -r BAD_REPO BAD_HOME BAD_BIN <<<"$(make_fixture incomplete 987654322 false)"
export FIXTURE_PID=987654322 HOME="$BAD_HOME" PATH="$BAD_BIN:/usr/bin:/bin"
(
  cd "$BAD_REPO"
  if python3 scripts/maintenance_stale_recovery.py --preflight >/dev/null 2>&1; then
    echo "FAIL: recovery accepted an incomplete queue cursor" >&2
    exit 1
  fi
)

IFS='|' read -r LIVE_REPO LIVE_HOME LIVE_BIN <<<"$(make_fixture live "$$" true)"
export FIXTURE_PID=$$ HOME="$LIVE_HOME" PATH="$LIVE_BIN:/usr/bin:/bin"
(
  cd "$LIVE_REPO"
  if python3 scripts/maintenance_stale_recovery.py --preflight >/dev/null 2>&1; then
    echo "FAIL: recovery accepted a still-live recorded PID" >&2
    exit 1
  fi
)

IFS='|' read -r LOCKED_REPO LOCKED_HOME LOCKED_BIN <<<"$(make_fixture locked 987654323 true)"
export FIXTURE_PID=987654323 HOME="$LOCKED_HOME" PATH="$LOCKED_BIN:/usr/bin:/bin"
(
  cd "$LOCKED_REPO"
  exec 9>state/maintenance/automatic-code-index-refresh.lock
  flock -n 9
  if python3 scripts/maintenance_stale_recovery.py --preflight >/dev/null 2>&1; then
    echo "FAIL: recovery accepted a held indexer deployment lock" >&2
    exit 1
  fi
)

IFS='|' read -r GRACEFUL_REPO GRACEFUL_HOME GRACEFUL_BIN <<<"$(make_fixture graceful 987654324 true)"
python3 - "$GRACEFUL_REPO/state/maintenance" <<'PY'
import json
from pathlib import Path
import sys
root=Path(sys.argv[1])
worker=root/'worker.json'
observer=root/'filesystem-observer.json'
job=root/'jobs/automatic_code_index_refresh.json'
for path, status in ((worker,'stopped'),(observer,'stopped')):
    data=json.loads(path.read_text()); data['status']=status
    if path == observer: data['dirty_roots']=0
    path.write_text(json.dumps(data))
data=json.loads(job.read_text())
data.update(status='ok', consecutive_failures=0, last_error=None)
job.write_text(json.dumps(data))
memory_job=root/'jobs/automatic_memory_extract.json'
data=json.loads(memory_job.read_text())
data.update(status='degraded', consecutive_failures=1, last_error='failed to provision the isolated evidence-trigger function owner: db error: ERROR: tuple concurrently updated')
memory_job.write_text(json.dumps(data))
PY
export FIXTURE_PID=987654324 HOME="$GRACEFUL_HOME" PATH="$GRACEFUL_BIN:/usr/bin:/bin" FIXTURE_EXIT_MODE=graceful
(
  cd "$GRACEFUL_REPO"
  python3 scripts/maintenance_stale_recovery.py --preflight
  python3 scripts/maintenance_stale_recovery.py --apply
  python3 scripts/maintenance_stale_recovery.py --verify
  jq -e '.status == "ok" and .consecutive_failures == 0' state/maintenance/jobs/automatic_code_index_refresh.json >/dev/null
  jq -e '.status == "interrupted" and .recovery_id == "fixture-invocation-1234"' state/maintenance/jobs/automatic_memory_extract.json >/dev/null
  bash scripts/verify_maintenance_quiesced.sh --allow-recovered-interruption
  grep -q 'tuple concurrently updated' state/maintenance/recovery/stale-maintenance-fixture-invocation-1234.json
)

IFS='|' read -r CHECKPOINT_REPO CHECKPOINT_HOME CHECKPOINT_BIN <<<"$(make_fixture checkpointed 987654325 true)"
python3 - "$CHECKPOINT_REPO/state/maintenance" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[1])
for name in ('worker.json','filesystem-observer.json'):
    path=root/name
    data=json.loads(path.read_text()); data['status']='stopped'
    path.write_text(json.dumps(data))
job=root/'jobs/automatic_code_index_refresh.json'
data=json.loads(job.read_text())
data.update(status='ok',consecutive_failures=0,last_error=None)
job.write_text(json.dumps(data))
PY
export FIXTURE_PID=987654325 HOME="$CHECKPOINT_HOME" PATH="$CHECKPOINT_BIN:/usr/bin:/bin" FIXTURE_EXIT_MODE=graceful
(
  cd "$CHECKPOINT_REPO"
  exec 9>"$HOME/.local/share/amai/release.lock"
  flock -n 9
  python3 scripts/maintenance_stale_recovery.py --preflight --release-lock-held
  python3 scripts/maintenance_stale_recovery.py --apply --release-lock-held
  python3 scripts/maintenance_stale_recovery.py --verify
  jq -e '.status == "interrupted" and .recovery_id == "fixture-invocation-1234"' state/maintenance/jobs/automatic_code_index_refresh.json >/dev/null
  jq -e '.status == "interrupted" and .dirty_roots == 1' state/maintenance/filesystem-observer.json >/dev/null
  bash scripts/verify_maintenance_quiesced.sh --allow-recovered-interruption
  grep -q '"release_lock_held_by_guarded_pipeline": true' state/maintenance/recovery/stale-maintenance-fixture-invocation-1234.json
)

IFS='|' read -r SOURCE_CHANGE_REPO SOURCE_CHANGE_HOME SOURCE_CHANGE_BIN <<<"$(make_fixture source_change 987654326 true)"
python3 - "$SOURCE_CHANGE_REPO/state/maintenance" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[1])
for name in ('worker.json','filesystem-observer.json'):
    path=root/name
    data=json.loads(path.read_text()); data['status']='stopped'
    path.write_text(json.dumps(data))
job=root/'jobs/automatic_code_index_refresh.json'
data=json.loads(job.read_text())
data.update(status='retrying_source_change',consecutive_failures=0,last_error='source revision/inventory changed during indexing; stale generation was invalidated and a fast retry is scheduled')
job.write_text(json.dumps(data))
PY
export FIXTURE_PID=987654326 HOME="$SOURCE_CHANGE_HOME" PATH="$SOURCE_CHANGE_BIN:/usr/bin:/bin" FIXTURE_EXIT_MODE=graceful
(
  cd "$SOURCE_CHANGE_REPO"
  python3 scripts/maintenance_stale_recovery.py --preflight
  python3 scripts/maintenance_stale_recovery.py --apply
  python3 scripts/maintenance_stale_recovery.py --verify
  jq -e '.status == "interrupted" and .recovery_id == "fixture-invocation-1234"' state/maintenance/jobs/automatic_code_index_refresh.json >/dev/null
  jq -e '.status == "interrupted" and .dirty_roots == 1' state/maintenance/filesystem-observer.json >/dev/null
  grep -q 'source revision/inventory changed during indexing' state/maintenance/recovery/stale-maintenance-fixture-invocation-1234.json
)

echo "proof_maintenance_stale_recovery: PASS (signal interruption, graceful degraded/source-change stop, checkpointed dirty-root resume, Qdrant cursor preservation and symlink/marker rejection, stale terminal job state)"

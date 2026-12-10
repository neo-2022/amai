#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
REPO="$TMP/repo"
mkdir -p "$REPO/scripts" "$REPO/config" "$REPO/state/maintenance/jobs"
cp "$ROOT/scripts/verify_maintenance_release_idle_window.sh" "$REPO/scripts/"
cp "$ROOT/config/code_index_maintenance.toml" "$REPO/config/"

seed_fixture() {
  python3 - "$REPO" <<'PY'
import json, sys, time
from pathlib import Path
repo=Path(sys.argv[1])
root=repo/'state/maintenance'
jobs=root/'jobs'
now=time.time_ns()//1_000_000
worker={
 "status":"running","pid":99999999,"updated_at_epoch_ms":now,
 "jobs":["filesystem_change_observer","automatic_code_index_refresh","automatic_memory_extract"]
}
observer={
 "status":"running","pid":99999999,"updated_at_epoch_ms":now,
 "watched_roots":8,"dirty_roots":0
}
inventory={"last_full_reconciliation_epoch_ms":now-60_000}
states={
 "automatic_code_index_refresh":{
  "job":"automatic_code_index_refresh","status":"ok","interval_seconds":60,"process_id":99999999,
  "last_started_epoch_ms":now-1_000,"last_finished_epoch_ms":now-900,
  "consecutive_failures":0,"last_error":None
 },
 "automatic_memory_extract":{
  "job":"automatic_memory_extract","status":"ok","interval_seconds":300,"process_id":99999999,
  "last_started_epoch_ms":now-1_000,"last_finished_epoch_ms":now-900,
  "consecutive_failures":0,"last_error":None
 }
}
for path,value in (
 (root/'worker.json',worker),
 (root/'filesystem-observer.json',observer),
 (root/'code-index-inventory.json',inventory),
):
 path.write_text(json.dumps(value))
for name,value in states.items():
 (jobs/f'{name}.json').write_text(json.dumps(value))
PY
}

seed_fixture
bash "$REPO/scripts/verify_maintenance_release_idle_window.sh"

python3 - "$REPO" <<'PY'
import json,sys,time
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/filesystem-observer.json'
d=json.loads(p.read_text()); d['dirty_roots']=1; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: strict idle-window verifier accepted dirty filesystem roots" >&2; exit 1
fi
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" --checkpointed >/dev/null 2>&1; then
  echo "FAIL: checkpointed mode accepted dirty roots without the deployment lock" >&2; exit 1
fi
touch "$REPO/state/maintenance/automatic-code-index-refresh.lock"
chmod 600 "$REPO/state/maintenance/automatic-code-index-refresh.lock"
(
  exec 9>"$REPO/state/maintenance/automatic-code-index-refresh.lock"
  flock -n 9
  bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" --checkpointed
)

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys
from pathlib import Path
root=Path(sys.argv[1])/'state/maintenance'
p=root/'filesystem-observer.json'
d=json.loads(p.read_text()); d['dirty_roots']=1; p.write_text(json.dumps(d))
p=root/'jobs/automatic_memory_extract.json'
d=json.loads(p.read_text()); d.update(status='degraded',consecutive_failures=1,last_error='failed to provision the isolated evidence-trigger function owner: db error: ERROR: tuple concurrently updated'); p.write_text(json.dumps(d))
PY
touch "$REPO/state/maintenance/automatic-code-index-refresh.lock"
chmod 600 "$REPO/state/maintenance/automatic-code-index-refresh.lock"
(
  exec 9>"$REPO/state/maintenance/automatic-code-index-refresh.lock"
  flock -n 9
  bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" --checkpointed
)

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/jobs/automatic_memory_extract.json'
d=json.loads(p.read_text()); d.update(status='degraded',consecutive_failures=1,last_error='unexpected PostgreSQL failure'); p.write_text(json.dumps(d))
PY
touch "$REPO/state/maintenance/automatic-code-index-refresh.lock"
chmod 600 "$REPO/state/maintenance/automatic-code-index-refresh.lock"
(
  exec 9>"$REPO/state/maintenance/automatic-code-index-refresh.lock"
  flock -n 9
  if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" --checkpointed >/dev/null 2>&1; then
    echo "FAIL: checkpointed mode accepted an unknown degraded periodic job" >&2; exit 1
  fi
)

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/jobs/automatic_memory_extract.json'
d=json.loads(p.read_text()); d['status']='running'; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted an in-flight periodic job" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/jobs/automatic_memory_extract.json'
d=json.loads(p.read_text()); d['status']='degraded'; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted a failed periodic job" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/jobs/automatic_code_index_refresh.json'
d=json.loads(p.read_text()); d['status']='retrying_source_change'; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted a pending source-change retry" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/jobs/automatic_memory_extract.json'
d=json.loads(p.read_text()); d['process_id']=99999998; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted job state from a different worker PID" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys,time
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/filesystem-observer.json'
d=json.loads(p.read_text()); d['updated_at_epoch_ms']=time.time_ns()//1_000_000-45_000; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted an observer poll too old for the stop window" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys,time
from pathlib import Path
root=Path(sys.argv[1])/'state/maintenance'
now=time.time_ns()//1_000_000
p=root/'jobs/automatic_code_index_refresh.json'
d=json.loads(p.read_text()); d['last_finished_epoch_ms']=now-500; p.write_text(json.dumps(d))
p=root/'filesystem-observer.json'
d=json.loads(p.read_text()); d['updated_at_epoch_ms']=now-1_000; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted observer state predating the completed code-index pass" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys,time,tomllib
from pathlib import Path
repo=Path(sys.argv[1])
full=int(tomllib.loads((repo/'config/code_index_maintenance.toml').read_text())['full_reconcile_interval_seconds'])
now=time.time_ns()//1_000_000
p=repo/'state/maintenance/code-index-inventory.json'
p.write_text(json.dumps({"last_full_reconciliation_epoch_ms":now-full*1000+10_000}))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted an imminent full reconciliation" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys,time
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/jobs/automatic_code_index_refresh.json'
d=json.loads(p.read_text()); now=time.time_ns()//1_000_000; d['last_started_epoch_ms']=now-41_000; d['last_finished_epoch_ms']=now-40_000; p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted a code-index pass due inside the safety margin" >&2; exit 1
fi

seed_fixture
python3 - "$REPO" <<'PY'
import json,sys,time
from pathlib import Path
p=Path(sys.argv[1])/'state/maintenance/jobs/automatic_memory_extract.json'
d=json.loads(p.read_text()); now=time.time_ns()//1_000_000
d['last_started_epoch_ms']=now-299_000; d['last_finished_epoch_ms']=now-298_000
p.write_text(json.dumps(d))
PY
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted a periodic job due inside the safety margin" >&2; exit 1
fi

seed_fixture
mv "$REPO/state/maintenance/worker.json" "$REPO/state/maintenance/worker.real"
ln -s worker.real "$REPO/state/maintenance/worker.json"
if bash "$REPO/scripts/verify_maintenance_release_idle_window.sh" >/dev/null 2>&1; then
  echo "FAIL: idle-window verifier accepted symlinked worker state" >&2; exit 1
fi

echo "proof_maintenance_release_idle_window: PASS (strict idle, dirty-root checkpoint resume and exact degraded-job allowlist)"

#!/usr/bin/env bash
# Автоматическая выкладка проверенной сборки Amai (запускается таймером amai-release.timer).
# Гейты (дерево «тихое», нет активных замков агентов, check + изолированные тесты) → release-сборка →
# проба MCP tools/list → атомарное переключение ~/.local/share/amai/current → рестарт amai-observe →
# проверка живости → откат при провале. Ничего не делает, если сборка не менялась с прошлой выкладки.
# Переменные: AMAI_RELEASE_DRY_RUN=1 (только гейты), AMAI_RELEASE_QUIET_MIN (по умолчанию 20),
# AMAI_RELEASE_FORCE=1. Для owner-authorized indexer-only rollout: AMAI_RELEASE_LOCAL_INDEXER_ONLY=1;
# иначе требуется зарегистрированный canonical proof entrypoint через AMAI_RELEASE_TEST_ENTRYPOINT.
set -uo pipefail
# Keep Python proof helpers from creating untracked __pycache__ files between
# the source fingerprint and the immutable candidate build.
export PYTHONDONTWRITEBYTECODE=1
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO="${AMAI_REPO:-$HOME/agent-memory-index}"; W="$HOME/amai-workbench"
BASE="$HOME/.local/share/amai"; REL="$BASE/releases"; CUR="$BASE/current"; AG="amai-release"
mkdir -p "$REL"
log() { echo "$(date '+%F %T') $*" | tee -a "$BASE/release.log" >&2; }
board() { [ -x "$W/tools/board_post.sh" ] && "$W/tools/board_post.sh" "$AG" "$1" "$2" >/dev/null 2>&1 || true; }
exec 9>"$BASE/release.lock"; flock -n 9 || { log "пропуск: другая выкладка идёт"; exit 0; }
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
export DBUS_SESSION_BUS_ADDRESS="${DBUS_SESSION_BUS_ADDRESS:-unix:path=$XDG_RUNTIME_DIR/bus}"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$REPO" || exit 1

# --- 1. условия тишины ---
# Release decisions must fail closed if the coordination state cannot be inspected.
if [[ ! -x "$W/tools/locks.sh" ]]; then
  log "отказ: отсутствует обязательный lock-checker $W/tools/locks.sh"; exit 1
fi
if ! LOCK_REPORT="$("$W/tools/locks.sh")"; then
  log "отказ: lock-checker завершился с ошибкой; выкладка отложена"; exit 1
fi
if printf '%s\n' "$LOCK_REPORT" | grep -Eq '^активен \| (src/|sql/|config/|scripts/|vendor/|\.cargo/|build\.rs \||\.env\.example \||Cargo.toml \||Cargo.lock \||amai-workbench/tools/(locks|safe_build).sh \|)'; then
  log "пропуск: активная блокировка исходников или обязательного инструмента сборки"; exit 0
fi
if ! command -v pgrep >/dev/null 2>&1; then
  log "отказ: pgrep недоступен; невозможно подтвердить отсутствие активной сборки"; exit 1
fi
if pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; then log "пропуск: идёт cargo/rustc"; exit 0; fi
QUIET="${AMAI_RELEASE_QUIET_MIN:-20}"
if ! NEWEST=$({ find src sql config scripts vendor .cargo -type f -printf '%T@\n' 2>/dev/null; for source_file in Cargo.toml Cargo.lock build.rs .env.example; do [[ -f "$source_file" ]] && stat -c '%Y' "$source_file"; done; } | sort -n | tail -1 | cut -d. -f1); then
  log "отказ: не удалось полностью проверить время изменения дерева исходников"; exit 1
fi
if [ -z "${AMAI_RELEASE_FORCE:-}" ] && [ $(( $(date +%s) - ${NEWEST:-0} )) -lt $((QUIET*60)) ]; then log "пропуск: дерево менялось менее ${QUIET} мин назад"; exit 0; fi

# --- 2. отпечаток кода и operational scripts ---
if ! FP=$( { git rev-parse HEAD && git diff HEAD -- src sql config scripts vendor .cargo Cargo.toml Cargo.lock build.rs .env.example && git ls-files -z -o --exclude-standard -- src sql config scripts vendor .cargo build.rs .env.example | xargs -0 -r sha1sum; } 2>/dev/null | sha1sum | cut -c1-12); then
  log "отказ: не удалось полностью вычислить отпечаток исходников и служебных скриптов"; exit 1
fi
if [ -z "${AMAI_RELEASE_FORCE:-}" ]; then
  [ "$(cat "$BASE/last_released_fp" 2>/dev/null)" = "$FP" ] && exit 0
  [ "$(cat "$BASE/last_failed_fp" 2>/dev/null)" = "$FP" ] && exit 0   # этот же код уже не прошёл гейт — ждём изменений
fi
# Qdrant authentication may be the very contract this release is introducing. Validate
# its isolated proof before build, then activate the protected server/client pair only
# inside the maintenance-excluded cutover below; requiring it before the cutover is circular.
log "кандидат $FP"
fail() { log "ОТКАЗ выкладки $FP: $1"; echo "$FP" > "$BASE/last_failed_fp"; board BUILD "выкладка заблокирована ($FP): $1"; exit 1; }

# --- 3. гейты ---
"$W/tools/safe_build.sh" "$AG" cargo check --bin amai --tests >>"$BASE/release.log" 2>&1 || fail "cargo check --tests не проходит"
if [[ -n "${AMAI_RELEASE_TEST_ENTRYPOINT:-}" ]]; then
  ./scripts/test_isolated.sh "$AMAI_RELEASE_TEST_ENTRYPOINT" >>"$BASE/release.log" 2>&1 || fail "canonical isolated test entrypoint не прошёл"
  TEST_SCOPE="canonical-plus-owner-authorized-qdrant-point-id-integrity-and-api-key-auth"
elif [[ "${AMAI_RELEASE_LOCAL_INDEXER_ONLY:-}" == "1" ]]; then
  TEST_SCOPE="owner-authorized-local-indexer-unit-plus-qdrant-point-id-and-api-key-isolated-integration"
else
  fail "нет canonical test entrypoint; для узкого indexer rollout требуется явный AMAI_RELEASE_LOCAL_INDEXER_ONLY=1"
fi
./scripts/test_local_indexer_unit.sh >>"$BASE/release.log" 2>&1 || fail "local indexer unit suite не прошёл"
bash ./scripts/proof_qdrant_http_probe.sh >>"$BASE/release.log" 2>&1 || fail "Qdrant transient-startup HTTP readiness proof не прошёл"
QDRANT_API_KEY_PROOF_LOG="$BASE/qdrant-api-key-proof-$FP.log"
if ! bash ./scripts/proof_qdrant_api_key.sh >"$QDRANT_API_KEY_PROOF_LOG" 2>&1; then
  tail -120 "$QDRANT_API_KEY_PROOF_LOG" >>"$BASE/release.log" 2>&1 || true
  fail "isolated Qdrant API-key authentication proof не прошёл"
fi
QDRANT_API_KEY_PROOF_ARTIFACT="$(sed -n 's/^PASS: Qdrant API-key authentication proof\. Artifacts: //p' "$QDRANT_API_KEY_PROOF_LOG" | tail -1)"
[[ -n "$QDRANT_API_KEY_PROOF_ARTIFACT" && -f "$QDRANT_API_KEY_PROOF_ARTIFACT/manifest.txt" ]] || fail "Qdrant API-key proof artifact path is missing"
grep -qx 'status=PASS' "$QDRANT_API_KEY_PROOF_ARTIFACT/manifest.txt" || fail "Qdrant API-key proof manifest is not marked PASS"
QDRANT_API_KEY_PROOF_SOURCE_SHA256="$(sed -n 's/^source_sha256=//p' "$QDRANT_API_KEY_PROOF_ARTIFACT/manifest.txt" | awk '{print $1}' | head -1)"
QDRANT_API_KEY_PROOF_GIT_HEAD="$(sed -n 's/^git_head=//p' "$QDRANT_API_KEY_PROOF_ARTIFACT/manifest.txt" | head -1)"
EXPECTED_QDRANT_API_KEY_PROOF_SOURCE_SHA256="$( { git rev-parse HEAD && git diff --binary HEAD -- src vendor Cargo.toml Cargo.lock scripts/proof_qdrant_api_key.sh && git ls-files -z -o --exclude-standard -- src vendor scripts/proof_qdrant_api_key.sh | xargs -0 -r sha256sum; } | sha256sum | awk '{print $1}')"
[[ "$QDRANT_API_KEY_PROOF_SOURCE_SHA256" =~ ^[a-f0-9]{64}$ && "$QDRANT_API_KEY_PROOF_GIT_HEAD" == "$(git rev-parse HEAD)" && "$QDRANT_API_KEY_PROOF_SOURCE_SHA256" == "$EXPECTED_QDRANT_API_KEY_PROOF_SOURCE_SHA256" ]] || fail "Qdrant API-key proof source subset or Git HEAD is missing/mismatched"
QDRANT_POINT_ID_PROOF_LOG="$BASE/qdrant-point-id-proof-$FP.log"
if ! ./scripts/proof_qdrant_point_id_integrity.sh >"$QDRANT_POINT_ID_PROOF_LOG" 2>&1; then
  tail -120 "$QDRANT_POINT_ID_PROOF_LOG" >>"$BASE/release.log" 2>&1 || true
  fail "isolated Qdrant point-ID integrity/fault/load proof не прошёл"
fi
QDRANT_POINT_ID_PROOF_ARTIFACT="$(sed -n 's/^Artifacts: //p' "$QDRANT_POINT_ID_PROOF_LOG" | tail -1)"
[[ -n "$QDRANT_POINT_ID_PROOF_ARTIFACT" && -f "$QDRANT_POINT_ID_PROOF_ARTIFACT/proof-manifest.txt" ]] || fail "Qdrant point-ID proof artifact path is missing"
grep -qx 'status=PASS' "$QDRANT_POINT_ID_PROOF_ARTIFACT/proof-manifest.txt" || fail "Qdrant point-ID proof artifact is not marked PASS"
tail -120 "$QDRANT_POINT_ID_PROOF_LOG" >>"$BASE/release.log" 2>&1 || true
if [[ "${TEST_SCOPE}" == "owner-authorized-local-indexer-unit-plus-qdrant-point-id-and-api-key-isolated-integration" ]]; then
  log "OWNER-AUTHORIZED LIMITED TEST SCOPE: $TEST_SCOPE; canonical proof manifest remains empty; other full-system maturity claims are not made"
fi
[ -n "${AMAI_RELEASE_DRY_RUN:-}" ] && { log "dry-run: гейты пройдены для $FP"; exit 0; }

# --- 4. release-сборка ---
"$W/tools/safe_build.sh" "$AG" cargo build --release --bin amai >>"$BASE/release.log" 2>&1 || fail "cargo build --release не удалась"
TS=$(date +%Y%m%d-%H%M%S); DEST="$REL/$TS-$FP"; mkdir -p "$DEST"
cp target/release/amai "$DEST/amai" || fail "не удалось скопировать бинарь"
SOURCE_SHA256=$( { git rev-parse HEAD && git diff --binary HEAD -- src sql config scripts vendor .cargo Cargo.toml Cargo.lock build.rs .env.example && git ls-files -z -o --exclude-standard -- src sql config scripts vendor .cargo build.rs .env.example | xargs -0 -r sha256sum; } 2>/dev/null | sha256sum | cut -d' ' -f1) || fail "не удалось вычислить source_sha256 release"
PROOF_SOURCE_SHA256="$(sed -n 's/^source_tree_sha256=//p' "$QDRANT_POINT_ID_PROOF_ARTIFACT/proof-manifest.txt" | head -1)"
PROOF_GIT_HEAD="$(sed -n 's/^git_head=//p' "$QDRANT_POINT_ID_PROOF_ARTIFACT/proof-manifest.txt" | head -1)"
[[ "$SOURCE_SHA256" =~ ^[a-f0-9]{64}$ && "$SOURCE_SHA256" == "$PROOF_SOURCE_SHA256" ]] || fail "release source tree differs from the source tree covered by the isolated Qdrant point-ID proof"
[[ "$PROOF_GIT_HEAD" == "$(git rev-parse HEAD)" ]] || fail "proof artifact git HEAD differs from the release source HEAD"
BINARY_SHA256=$(sha256sum "$DEST/amai" | awk '{print $1}') || fail "не удалось вычислить binary_sha256 release"
printf 'fingerprint=%s\nsource_sha256=%s\nbinary_sha256=%s\nqdrant_api_key_proof_artifact=%s\nqdrant_api_key_proof_source_sha256=%s\nqdrant_api_key_proof_git_head=%s\nqdrant_point_id_proof_artifact=%s\nqdrant_point_id_proof_source_sha256=%s\nbuilt=%s\ngit_head=%s\ntest_scope=%s\n' \
  "$FP" "$SOURCE_SHA256" "$BINARY_SHA256" "$QDRANT_API_KEY_PROOF_ARTIFACT" "$QDRANT_API_KEY_PROOF_SOURCE_SHA256" "$QDRANT_API_KEY_PROOF_GIT_HEAD" "${QDRANT_POINT_ID_PROOF_ARTIFACT:-not-run-canonical-scope}" "$PROOF_SOURCE_SHA256" \
  "$(date '+%F %T')" "$(git rev-parse HEAD)" "$TEST_SCOPE" > "$DEST/VERSION"

# --- 5. проба: новый бинарь отвечает tools/list, есть инструменты памяти ---
PROBE=$(cat <<'PY'
import json, subprocess, os, sys
p=subprocess.Popen([sys.argv[1],'mcp','serve'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,env=dict(os.environ))
def rpc(i,m,params=None):
    p.stdin.write(json.dumps({"jsonrpc":"2.0","id":i,"method":m,"params":params or {}})+"\n"); p.stdin.flush()
    return json.loads(p.stdout.readline())
rpc(1,"initialize",{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"release-probe","version":"1"}})
t=[x["name"] for x in rpc(2,"tools/list")["result"]["tools"]]
p.terminate()
expected={
    "amai_list_projects",
    "amai_list_namespaces",
    "amai_stack_preflight",
    "amai_benchmark_coverage",
    "amai_continuity_startup",
    "amai_continuity_handoff",
    "amai_context_pack",
    "amai_memory_matrix",
    "amai_observe_snapshot",
    "amai_warm_cache",
    "amai_memory_remember",
    "amai_memory_recall",
    "amai_memory_forget",
    "amai_skill_search",
    "amai_skill_record_trigger",
    "amai_skill_record_outcome",
    "amai_skill_review",
}
print(json.dumps({"tool_count":len(t),"missing":sorted(expected-set(t)),"unexpected":sorted(set(t)-expected)}))
sys.exit(0 if len(t)==len(set(t)) and set(t)==expected else 3)
PY
)
(
  set -a; source ./.env; set +a
  export AMI_POSTGRES_DSN="${AMI_POSTGRES_DSN%/*}/amai_test" AMI_APP_POSTGRES_DSN="${AMI_APP_POSTGRES_DSN%/*}/amai_test" AMI_PG_DB=amai_test
  flock -w 300 "${TMPDIR:-/tmp}/amai-test-isolated.lock" timeout 120 python3 -c "$PROBE" "$DEST/amai"
) >>"$BASE/release.log" 2>&1 || fail "проба tools/list нового бинаря не прошла"

# --- 6. coordinated credential, Qdrant and binary cutover ---
for unit in amai-observe.service amai-maintenance.service; do
  if systemctl --user is-failed --quiet "$unit" 2>/dev/null; then
    fail "$unit is already failed before cutover; refusing to change credentials or binary"
  fi
done
PREV=$(readlink -f "$CUR" 2>/dev/null || true)
if [[ -z "$PREV" || ! -x "$PREV/amai" ]]; then
  fail "no executable previous immutable release is available for a verified rollback"
fi
OBSERVE_WAS_ACTIVE=0
MAINTENANCE_WAS_ACTIVE=0
systemctl --user is-active --quiet amai-observe.service 2>/dev/null && OBSERVE_WAS_ACTIVE=1
systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null && MAINTENANCE_WAS_ACTIVE=1
MAINTENANCE_INDEX_LOCK_HELD=0
RECOVERED_MAINTENANCE=0
release_maintenance_index_lock() {
  if [[ "$MAINTENANCE_INDEX_LOCK_HELD" == 1 ]]; then
    flock -u 7 || true
    exec 7>&-
    MAINTENANCE_INDEX_LOCK_HELD=0
  fi
}
trap release_maintenance_index_lock EXIT
# Always exclude direct CLI/benchmark indexing, even when the maintenance unit is
# disabled or stopped. The same lock is used by every public index_project call.
INDEX_JOB_DIR="$REPO/state/maintenance"
INDEX_JOB_LOCK="$INDEX_JOB_DIR/automatic-code-index-refresh.lock"
INDEX_DRAIN_TIMEOUT="${AMAI_RELEASE_INDEX_DRAIN_TIMEOUT_SECONDS:-7200}"
if ! [[ "$INDEX_DRAIN_TIMEOUT" =~ ^[0-9]+$ ]] || (( INDEX_DRAIN_TIMEOUT < 1 || INDEX_DRAIN_TIMEOUT > 14400 )); then
  log "отказ: AMAI_RELEASE_INDEX_DRAIN_TIMEOUT_SECONDS must be 1..14400"; exit 1
fi
acquire_maintenance_index_lock() {
  [[ "$MAINTENANCE_INDEX_LOCK_HELD" == 1 ]] && return 0
  if [[ -L "$REPO/state" || -L "$INDEX_JOB_DIR" ]]; then
    log "отказ: state/maintenance path for the indexer lock contains a symlink"; return 1
  fi
  local old_umask
  old_umask="$(umask)"; umask 077
  mkdir -p "$INDEX_JOB_DIR" || { umask "$old_umask"; log "отказ: cannot create indexer lock directory"; return 1; }
  umask "$old_umask"
  if [[ ! -d "$INDEX_JOB_DIR" || ! -O "$INDEX_JOB_DIR" ]]; then
    log "отказ: indexer lock directory is not an owned directory"; return 1
  fi
  chmod 700 "$INDEX_JOB_DIR" || { log "отказ: cannot secure indexer lock directory"; return 1; }
  if [[ -L "$INDEX_JOB_LOCK" || ( -e "$INDEX_JOB_LOCK" && ! -f "$INDEX_JOB_LOCK" ) ]]; then
    log "отказ: deployment-exclusion lock индексатора не является regular file"; return 1
  fi
  if [[ -e "$INDEX_JOB_LOCK" && ( ! -O "$INDEX_JOB_LOCK" || "$(stat -c '%a' "$INDEX_JOB_LOCK" 2>/dev/null)" != 600 ) ]]; then
    log "отказ: deployment-exclusion lock индексатора имеет неверного владельца или mode (ожидается owner-only 0600)"; return 1
  fi
  old_umask="$(umask)"; umask 077
  exec 7>>"$INDEX_JOB_LOCK" || { umask "$old_umask"; log "отказ: не удалось открыть deployment-exclusion lock индексатора"; return 1; }
  umask "$old_umask"
  if ! flock -w "$INDEX_DRAIN_TIMEOUT" 7; then
    log "пропуск: индексатор не освободил deployment-exclusion lock за ${INDEX_DRAIN_TIMEOUT}s; работа не прерывалась"
    exec 7>&-
    return 2
  fi
  MAINTENANCE_INDEX_LOCK_HELD=1
}
if acquire_maintenance_index_lock; then
  :
else
  lock_result=$?
  if [[ "$lock_result" == 2 ]]; then exit 0; fi
  exit 1
fi
if systemctl --user is-enabled --quiet amai-maintenance.service 2>/dev/null \
  || systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
  INDEX_JOB_STATE="$REPO/state/maintenance/jobs/automatic_code_index_refresh.json"
  WORKER_STATE="$REPO/state/maintenance/worker.json"
  OBSERVER_STATE="$REPO/state/maintenance/filesystem-observer.json"
  if [[ ! -s "$INDEX_JOB_STATE" || -L "$INDEX_JOB_STATE" || ! -f "$INDEX_JOB_STATE" || -L "$WORKER_STATE" || ! -f "$WORKER_STATE" || -L "$OBSERVER_STATE" || ! -f "$OBSERVER_STATE" ]]; then
    log "пропуск: нет достоверного regular-file состояния maintenance/indexer; нельзя безопасно перезапускать индексатор"; exit 0
  fi
  INDEX_JOB_STATUS="$(jq -r '.status // ""' "$INDEX_JOB_STATE" 2>/dev/null || true)"
  INDEX_JOB_PID="$(jq -r '.process_id // 0' "$INDEX_JOB_STATE" 2>/dev/null || echo 0)"
  MAINTENANCE_PID="$(systemctl --user show --property=MainPID --value amai-maintenance.service 2>/dev/null || echo 0)"
  WORKER_PID="$(jq -r '.pid // 0' "$WORKER_STATE" 2>/dev/null || echo 0)"
  WORKER_STATUS="$(jq -r '.status // ""' "$WORKER_STATE" 2>/dev/null || true)"
  OBSERVER_STATUS="$(jq -r '.status // ""' "$OBSERVER_STATE" 2>/dev/null || true)"
  WORKER_UPDATED_MS="$(jq -r '.updated_at_epoch_ms // 0' "$WORKER_STATE" 2>/dev/null || echo 0)"
  NOW_MS="$(date +%s%3N)"
  if ! systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null \
    && [[ "$WORKER_STATUS" == "interrupted" && "$OBSERVER_STATUS" == "interrupted" ]]; then
    python3 scripts/maintenance_stale_recovery.py --verify >>"$BASE/release.log" 2>&1 \
      || { log "пропуск: interrupted maintenance state has no valid recovery audit"; exit 0; }
    RECOVERY_ID="$(jq -r '.recovery_id // ""' "$WORKER_STATE")"
    RECOVERY_AUDIT="$REPO/state/maintenance/recovery/stale-maintenance-$RECOVERY_ID.json"
    RECOVERED_INDEX_JOB_STATUS="$(jq -r 'if ((.recovered_jobs // ["automatic_code_index_refresh"]) | index("automatic_code_index_refresh")) != null then "interrupted" else "ok" end' "$RECOVERY_AUDIT" 2>/dev/null || true)"
    [[ "$RECOVERED_INDEX_JOB_STATUS" == "interrupted" || "$RECOVERED_INDEX_JOB_STATUS" == "ok" ]] || {
      log "пропуск: recovery audit has no valid code-index terminal-state classification"; exit 0;
    }
    RECOVERED_MAINTENANCE=1
    log "recovery: verified stale worker PID=$WORKER_PID; code-index status=$RECOVERED_INDEX_JOB_STATUS; preserved audited dirty roots for startup rediscovery"
  elif ! systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null \
    && [[ "$WORKER_STATUS" == "stopped" && "$OBSERVER_STATUS" == "stopped" ]]; then
    RECOVERY_NEEDED="$(python3 - "$REPO" <<'PY'
import json, sys
from pathlib import Path
root = Path(sys.argv[1]) / "state" / "maintenance"
worker = json.loads((root / "worker.json").read_text())
observer = json.loads((root / "filesystem-observer.json").read_text())
jobs = root / "jobs"
required = [name for name in worker.get("jobs", []) if name != "filesystem_change_observer"]
needed = observer.get("dirty_roots", 0) > 0
for name in required:
    state = json.loads((jobs / f"{name}.json").read_text())
    if state.get("status") != "ok":
        needed = True
print("1" if needed else "0")
PY
)" || { log "пропуск: cannot classify previously stopped maintenance state"; exit 0; }
    if [[ "$RECOVERY_NEEDED" == 1 ]]; then
      python3 scripts/maintenance_stale_recovery.py --preflight --release-lock-held --indexer-lock-held-by-release >>"$BASE/release.log" 2>&1 \
        || { log "пропуск: previously stopped maintenance has no valid checkpoint recovery proof"; exit 0; }
      python3 scripts/maintenance_stale_recovery.py --apply --release-lock-held --indexer-lock-held-by-release >>"$BASE/release.log" 2>&1 \
        || { log "пропуск: previously stopped maintenance checkpoint recovery could not be applied"; exit 0; }
      RECOVERED_MAINTENANCE=1
      RECOVERED_INDEX_JOB_STATUS="$(jq -r 'if ((.recovered_jobs // ["automatic_code_index_refresh"]) | index("automatic_code_index_refresh")) != null then "interrupted" else "ok" end' "$REPO/state/maintenance/recovery/stale-maintenance-$(jq -r '.recovery_id' "$WORKER_STATE").json" 2>/dev/null || true)"
      [[ "$RECOVERED_INDEX_JOB_STATUS" == "interrupted" || "$RECOVERED_INDEX_JOB_STATUS" == "ok" ]] || { log "пропуск: checkpoint recovery audit has no code-index state classification"; exit 0; }
      log "recovery: audited previously graceful-stopped checkpoint with dirty roots/known degraded jobs"
    else
      bash ./scripts/verify_maintenance_quiesced.sh >>"$BASE/release.log" 2>&1 \
        || { log "пропуск: previously stopped maintenance has no valid clean quiescence proof"; exit 0; }
      log "recovery: verified previously graceful-stopped maintenance with no pending dirty roots"
    fi
  elif [[ ( "$INDEX_JOB_STATUS" != "ok" && "$INDEX_JOB_STATUS" != "running" ) || "$INDEX_JOB_PID" == "0" || "$INDEX_JOB_PID" != "$MAINTENANCE_PID" || "$WORKER_PID" != "$MAINTENANCE_PID" || "$WORKER_STATUS" != "running" || ! "$WORKER_UPDATED_MS" =~ ^[0-9]+$ || ! "$NOW_MS" =~ ^[0-9]+$ || "$NOW_MS" -lt "$WORKER_UPDATED_MS" || $((NOW_MS - WORKER_UPDATED_MS)) -ge 90000 ]]; then
    log "пропуск: maintenance/indexer state не подтверждает живой worker и допустимый checkpoint (job=$INDEX_JOB_STATUS job_pid=$INDEX_JOB_PID main_pid=$MAINTENANCE_PID worker_pid=$WORKER_PID worker=$WORKER_STATUS)"; exit 0
  fi
  if [[ "$INDEX_JOB_STATUS" == "running" ]]; then
    log "ожидание завершения текущего индексирующего пакета с durable checkpoint (timeout=${INDEX_DRAIN_TIMEOUT}s)"
  fi
  INDEX_JOB_STATUS="$(jq -r '.status // ""' "$INDEX_JOB_STATE" 2>/dev/null || true)"
  EXPECTED_INDEX_JOB_STATUS="ok"
  [[ "$RECOVERED_MAINTENANCE" == 1 ]] && EXPECTED_INDEX_JOB_STATUS="$RECOVERED_INDEX_JOB_STATUS"
  CURRENT_MAIN_PID="$(systemctl --user show --property=MainPID --value amai-maintenance.service 2>/dev/null || echo 0)"
  CURRENT_WORKER_PID="$(jq -r '.pid // 0' "$WORKER_STATE" 2>/dev/null || echo 0)"
  CURRENT_INDEX_JOB_PID="$(jq -r '.process_id // 0' "$INDEX_JOB_STATE" 2>/dev/null || echo 0)"
  if [[ "$INDEX_JOB_STATUS" != "$EXPECTED_INDEX_JOB_STATUS" || ( "$MAINTENANCE_WAS_ACTIVE" == 1 && ( "$CURRENT_MAIN_PID" != "$MAINTENANCE_PID" || "$CURRENT_WORKER_PID" != "$MAINTENANCE_PID" || "$CURRENT_INDEX_JOB_PID" != "$MAINTENANCE_PID" ) ) ]]; then
    log "пропуск: состояние индексации/worker identity изменилось при получении deployment lock (job=$INDEX_JOB_STATUS expected=$EXPECTED_INDEX_JOB_STATUS main=$CURRENT_MAIN_PID worker=$CURRENT_WORKER_PID job_pid=$CURRENT_INDEX_JOB_PID)"; exit 0
  fi
fi

PREVIOUS_QDRANT_AUTH="$(python3 - .env <<'PY'
from pathlib import Path
import hashlib, json, subprocess, sys
values = {}
for line in Path(sys.argv[1]).read_text().splitlines():
    if line and not line.lstrip().startswith('#') and '=' in line:
        key, value = line.split('=', 1)
        values[key] = value
strict = values.get('AMI_REQUIRE_QDRANT_API_KEY', '0')
configured = values.get('AMI_QDRANT_API_KEY', '')
inspect = subprocess.run(['./scripts/docker_wrapper.sh', 'inspect', 'ami-qdrant', '--format', '{{json .Config.Env}}'], capture_output=True, text=True)
if inspect.returncode != 0:
    if strict != '0':
        raise SystemExit('BLOCKED: strict Qdrant auth is configured but the current Qdrant container is unavailable')
    print('0')
    raise SystemExit(0)
env = json.loads(inspect.stdout)
running_key = next((item.split('=', 1)[1] for item in env if item.startswith('QDRANT__SERVICE__API_KEY=')), '')
if running_key:
    if strict != '1' or not configured or hashlib.sha256(running_key.encode()).digest() != hashlib.sha256(configured.encode()).digest():
        raise SystemExit('BLOCKED: current Qdrant server authentication and protected .env are inconsistent; refusing an unprovable rollback')
    print('1')
else:
    if strict != '0':
        raise SystemExit('BLOCKED: strict Qdrant auth is configured but the running server has no API key')
    print('0')
PY
)" || fail "current Qdrant auth state does not match protected .env; refusing unsafe cutover"
ENV_BACKUP=""
QDRANT_AUTH_TRANSITION_STARTED=0
POSTGRES_WRITER_TRANSITION_STARTED=0
CUTOVER_ROLLBACK_DONE=0
CUTOVER_ROLLBACK_VERIFIED=0
rollback_runtime_transition() {
  [[ "$CUTOVER_ROLLBACK_DONE" == 1 ]] && return 0
  CUTOVER_ROLLBACK_DONE=1
  local rollback_ok=1
  local rollback_stage="restore previous release pointer and protected .env"
  # If candidate maintenance was already restarted, stop it before rollback mutations.
  # Then reacquire the shared lock so neither it nor a manual CLI can publish during
  # pointer/credential restoration. If either step fails, do not switch the release.
  if systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
    systemctl --user stop amai-maintenance.service >>"$BASE/release.log" 2>&1 || {
      log "CRITICAL: candidate maintenance could not be gracefully stopped; refusing rollback pointer switch"
      CUTOVER_ROLLBACK_VERIFIED=0
      return 0
    }
    for _attempt in $(seq 1 30); do
      systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null || break
      sleep 1
    done
    if systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
      log "CRITICAL: candidate maintenance remains active after stop; refusing rollback pointer switch"
      CUTOVER_ROLLBACK_VERIFIED=0
      return 0
    fi
  fi
  if [[ "$MAINTENANCE_INDEX_LOCK_HELD" != 1 ]]; then
    if acquire_maintenance_index_lock; then
      :
    else
      lock_result=$?
      log "CRITICAL: cannot reacquire shared indexer lock for rollback (result=$lock_result); refusing pointer/credential switch"
      CUTOVER_ROLLBACK_VERIFIED=0
      return 0
    fi
  fi
  if [[ -n "$PREV" ]]; then
    ln -sfn "$PREV" "$CUR.tmp" && mv -Tf "$CUR.tmp" "$CUR" || rollback_ok=0
  else
    rollback_ok=0
    log "CRITICAL: no previous immutable release exists; binary rollback cannot be proven"
  fi
  if [[ -n "$ENV_BACKUP" ]]; then
    if [[ -f "$ENV_BACKUP" ]]; then
      cp "$ENV_BACKUP" .env.rollback.tmp && chmod 600 .env.rollback.tmp && sync -f .env.rollback.tmp && mv -f .env.rollback.tmp .env && sync -f . || rollback_ok=0
    else
      rollback_ok=0
      log "CRITICAL: protected pre-cutover .env backup is missing"
    fi
  elif [[ "$QDRANT_AUTH_TRANSITION_STARTED" == 1 || "$POSTGRES_WRITER_TRANSITION_STARTED" == 1 ]]; then
    rollback_ok=0
    log "CRITICAL: credential transition began without a recoverable .env backup"
  fi
  if [[ "$QDRANT_AUTH_TRANSITION_STARTED" == 1 && "$rollback_ok" == 1 ]]; then
    rollback_stage="restore previous Qdrant authentication mode"
    if [[ "$PREVIOUS_QDRANT_AUTH" == 1 ]]; then
      ./scripts/render_monitoring_config.sh >>"$BASE/release.log" 2>&1 || rollback_ok=0
      if [[ "$rollback_ok" == 1 ]]; then
        if docker inspect ami-prometheus >/dev/null 2>&1 && [[ "$(docker inspect ami-prometheus --format '{{.State.Running}}' 2>/dev/null || true)" == true ]]; then
          ./scripts/docker_wrapper.sh compose --env-file .env --profile monitoring -f compose.yaml -f compose.qdrant-auth.yaml up -d --remove-orphans >>"$BASE/release.log" 2>&1 || rollback_ok=0
        else
          ./scripts/docker_wrapper.sh compose --env-file .env -f compose.yaml -f compose.qdrant-auth.yaml up -d --remove-orphans >>"$BASE/release.log" 2>&1 || rollback_ok=0
        fi
      fi
      [[ "$rollback_ok" == 1 ]] && bash ./scripts/verify_qdrant_authenticated_runtime.sh >>"$BASE/release.log" 2>&1 || rollback_ok=0
    else
      rm -f tmp/monitoring/qdrant-api-key tmp/monitoring/prometheus.qdrant-auth.yml
      if docker inspect ami-prometheus >/dev/null 2>&1 && [[ "$(docker inspect ami-prometheus --format '{{.State.Running}}' 2>/dev/null || true)" == true ]]; then
        ./scripts/docker_wrapper.sh compose --env-file .env --profile monitoring -f compose.yaml up -d --remove-orphans >>"$BASE/release.log" 2>&1 || rollback_ok=0
      else
        ./scripts/docker_wrapper.sh compose --env-file .env -f compose.yaml up -d --remove-orphans >>"$BASE/release.log" 2>&1 || rollback_ok=0
      fi
      [[ "$rollback_ok" == 1 ]] && bash ./scripts/verify_qdrant_unauthenticated_runtime.sh >>"$BASE/release.log" 2>&1 || rollback_ok=0
    fi
  elif [[ "$QDRANT_AUTH_TRANSITION_STARTED" == 1 ]]; then
    log "CRITICAL: Qdrant rollback skipped because the previous .env/binary state was not restored"
  fi
  if [[ "$POSTGRES_WRITER_TRANSITION_STARTED" == 1 && "$rollback_ok" == 1 ]]; then
    rollback_stage="restore previous PostgreSQL writer identity and ACL contract"
    previous_writer_configured="$(python3 - <<'PY'
from pathlib import Path
values = {}
for line in Path(".env").read_text().splitlines():
    if line and not line.lstrip().startswith("#") and "=" in line:
        key, value = line.split("=", 1)
        values[key] = value.strip().strip('"').strip("'")
print("1" if all(values.get(key, "").strip() for key in (
    "AMI_INDEXER_POSTGRES_DSN", "AMI_INDEXER_DB_USER", "AMI_INDEXER_DB_PASSWORD"
)) else "0")
PY
)" || rollback_ok=0
    if [[ "$rollback_ok" == 1 && "$previous_writer_configured" == 1 ]]; then
      if [[ ! -x "$DEST/amai" ]]; then
        rollback_ok=0
        log "CRITICAL: candidate binary unavailable to restore the previous PostgreSQL writer credential"
      else
        (
          unset AMI_POSTGRES_DSN AMI_APP_POSTGRES_DSN AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY
          source ./scripts/load_env.sh
          "$DEST/amai" bootstrap stack
        ) >>"$BASE/release.log" 2>&1 || rollback_ok=0
        if [[ "$rollback_ok" == 1 ]]; then
          bash ./scripts/verify_postgres_indexer_writer_runtime.sh --identity-only >>"$BASE/release.log" 2>&1 || rollback_ok=0
        fi
      fi
      [[ "$rollback_ok" == 1 ]] && log "PASS: previous PostgreSQL writer credential and role contract restored"
    elif [[ "$rollback_ok" == 1 ]]; then
      log "rollback: previous .env has no dedicated writer DSN; no prior runtime writer credential requires restoration"
    fi
  fi
  if [[ "$rollback_ok" == 1 && "$OBSERVE_WAS_ACTIVE" == 1 ]]; then
    rollback_stage="restart and verify previous observe executable and HTTP readiness"
    systemctl --user restart amai-observe.service >>"$BASE/release.log" 2>&1 || rollback_ok=0
    if [[ "$rollback_ok" == 1 ]]; then
      rollback_observe_pid="$(systemctl --user show --property=MainPID --value amai-observe.service 2>/dev/null || echo 0)"
      rollback_expected_exe="$(readlink -f "$CUR/amai" 2>/dev/null || true)"
      rollback_observe_exe="$(readlink -f "/proc/$rollback_observe_pid/exe" 2>/dev/null || true)"
      rollback_expected_sha="$(sha256sum "$rollback_expected_exe" 2>/dev/null | awk '{print $1}' || true)"
      rollback_observe_sha="$(sha256sum "/proc/$rollback_observe_pid/exe" 2>/dev/null | awk '{print $1}' || true)"
      [[ "$rollback_observe_pid" =~ ^[0-9]+$ && "$rollback_observe_pid" != 0 && "$rollback_observe_exe" == "$rollback_expected_exe" && "$rollback_observe_sha" == "$rollback_expected_sha" ]] || rollback_ok=0
      rollback_http_ready=0
      for _attempt in $(seq 1 30); do
        if systemctl --user is-active --quiet amai-observe.service 2>/dev/null && curl -fsS -m 8 -o /dev/null http://127.0.0.1:9464/ >/dev/null 2>&1; then
          rollback_http_ready=1
          break
        fi
        sleep 1
      done
      [[ "$rollback_http_ready" == 1 ]] || rollback_ok=0
    fi
  elif [[ "$rollback_ok" == 1 ]]; then
    systemctl --user is-active --quiet amai-observe.service 2>/dev/null && rollback_ok=0
    systemctl --user is-failed --quiet amai-observe.service 2>/dev/null && rollback_ok=0
  fi
  if [[ "$rollback_ok" == 1 ]]; then
    CUTOVER_ROLLBACK_VERIFIED=1
    if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]]; then
      rollback_stage="restart and verify previous maintenance executable"
      systemctl --user restart amai-maintenance.service >>"$BASE/release.log" 2>&1 || CUTOVER_ROLLBACK_VERIFIED=0
      systemctl --user is-active --quiet amai-maintenance.service || CUTOVER_ROLLBACK_VERIFIED=0
      if [[ "$CUTOVER_ROLLBACK_VERIFIED" == 1 ]]; then
        rollback_pid="$(systemctl --user show --property=MainPID --value amai-maintenance.service 2>/dev/null || echo 0)"
        rollback_expected_exe="$(readlink -f "$CUR/amai" 2>/dev/null || true)"
        rollback_maintenance_exe="$(readlink -f "/proc/$rollback_pid/exe" 2>/dev/null || true)"
        if [[ ! "$rollback_pid" =~ ^[0-9]+$ || "$rollback_pid" == 0 || "$rollback_maintenance_exe" != "$rollback_expected_exe" ]]; then
          CUTOVER_ROLLBACK_VERIFIED=0
          systemctl --user stop amai-maintenance.service >>"$BASE/release.log" 2>&1 || true
        fi
      fi
    else
      systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null && CUTOVER_ROLLBACK_VERIFIED=0
      systemctl --user is-failed --quiet amai-maintenance.service 2>/dev/null && CUTOVER_ROLLBACK_VERIFIED=0
    fi
    [[ "$CUTOVER_ROLLBACK_VERIFIED" == 1 ]] && log "PASS: previous runtime, PostgreSQL writer credential, Qdrant auth mode and prior service-active state were restored and verified"
  else
    CUTOVER_ROLLBACK_VERIFIED=0
    log "CRITICAL: runtime rollback verification failed during: $rollback_stage; do not classify the rollback as complete"
    if systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
      rollback_live_pid="$(systemctl --user show --property=MainPID --value amai-maintenance.service 2>/dev/null || echo 0)"
      rollback_expected_exe="$(readlink -f "$CUR/amai" 2>/dev/null || true)"
      rollback_live_exe="$(readlink -f "/proc/$rollback_live_pid/exe" 2>/dev/null || true)"
      if [[ -n "$rollback_expected_exe" && -n "$rollback_live_exe" && "$rollback_live_exe" != "$rollback_expected_exe" ]]; then
        log "CRITICAL: active maintenance PID $rollback_live_pid still executes a binary different from current; requesting graceful fail-closed stop"
        if systemctl --user stop amai-maintenance.service >>"$BASE/release.log" 2>&1 \
          && ! systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
          log "PASS: mismatched maintenance daemon gracefully stopped after incomplete rollback"
        else
          log "CRITICAL: mismatched maintenance daemon could not be confirmed stopped after incomplete rollback"
        fi
      fi
    fi
  fi
  if [[ "$CUTOVER_ROLLBACK_VERIFIED" != 1 ]] && systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
    systemctl --user stop amai-maintenance.service >>"$BASE/release.log" 2>&1 || log "CRITICAL: maintenance could not be stopped after an unverified rollback"
  fi
  release_maintenance_index_lock
  if [[ "$CUTOVER_ROLLBACK_VERIFIED" == 1 && -n "$ENV_BACKUP" ]]; then
    rm -f "$ENV_BACKUP"
  elif [[ -n "$ENV_BACKUP" ]]; then
    log "CRITICAL: retained protected pre-cutover .env backup for manual recovery: $ENV_BACKUP"
  fi
}
cutover_fail() {
  log "ОТКАЗ безопасного cutover $FP: $1; выполняется согласованный откат бинарника, .env и Qdrant auth"
  rollback_runtime_transition
  echo "$FP" > "$BASE/last_failed_fp"
  rm -f "$BASE/last_released_fp"
  if [[ "$CUTOVER_ROLLBACK_VERIFIED" == 1 ]]; then
    board SERVICE "выкладка $FP не выполнена: $1; предыдущая совместимая конфигурация восстановлена и проверена"
  else
    board SERVICE "выкладка $FP не выполнена: $1; rollback не подтверждён; pointer/credentials могли остаться на candidate state, maintenance may require manual intervention; no unsafe rollback switch was attempted"
  fi
  exit 1
}

if systemctl --user is-enabled --quiet amai-maintenance.service 2>/dev/null \
  || systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null \
  || systemctl --user is-enabled --quiet amai-observe.service 2>/dev/null \
  || systemctl --user is-active --quiet amai-observe.service 2>/dev/null; then
  bash ./scripts/ensure_maintenance_shutdown_timeout.sh >>"$BASE/release.log" 2>&1 || cutover_fail "maintenance graceful-stop timeout is shorter than the configured in-flight job bound"
fi
# The deployment lock is held after the current index batch has completed and its job
# state/cursor have been committed. The checkpointed stop contract allows dirty roots to
# remain queued; the recovery audit preserves their count and the next worker rediscovers
# every initial root. Periodic jobs must still be terminal, successful or exactly allowlisted.
if systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
  IDLE_WINDOW_LOG="$(mktemp "${TMPDIR:-/tmp}/amai-release-idle-window.XXXXXX")" || cutover_fail "cannot allocate checkpoint verifier log"
  idle_window_verified=0
  for _attempt in $(seq 1 45); do
    if bash ./scripts/verify_maintenance_release_idle_window.sh --checkpointed >"$IDLE_WINDOW_LOG" 2>&1; then
      cat "$IDLE_WINDOW_LOG" >>"$BASE/release.log"
      idle_window_verified=1
      break
    fi
    if grep -q 'filesystem observer has not yet confirmed the post-pass dirty-root set' "$IDLE_WINDOW_LOG"; then
      sleep 1
      continue
    fi
    cat "$IDLE_WINDOW_LOG" >>"$BASE/release.log"
    break
  done
  if [[ "$idle_window_verified" != 1 ]]; then
    cat "$IDLE_WINDOW_LOG" >>"$BASE/release.log"
    rm -f "$IDLE_WINDOW_LOG"
    log "пропуск: checkpointed maintenance stop contract is not proven after bounded observer-settle wait; retry on next release tick"
    exit 0
  fi
  rm -f "$IDLE_WINDOW_LOG"
fi
# The maintenance process is now excluded by the acquired indexer lock (and, for the legacy
# binary, by the explicit idle-window proof above). Stop it before Qdrant starts requiring the new key.
if systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
  systemctl --user stop amai-maintenance.service >>"$BASE/release.log" 2>&1 || cutover_fail "не удалось безопасно остановить maintenance после подтверждения idle"
  for _attempt in $(seq 1 30); do
    systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null || break
    sleep 1
  done
  systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null && cutover_fail "maintenance не завершился после stop"
fi
if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 || "$RECOVERED_MAINTENANCE" == 1 ]]; then
  PYTHONDONTWRITEBYTECODE=1 bash ./scripts/proof_maintenance_stale_recovery.sh >>"$BASE/release.log" 2>&1 || cutover_fail "checkpointed maintenance recovery fixture proof failed after graceful drain"
fi
if [[ "$RECOVERED_MAINTENANCE" != 1 ]]; then
  RECOVERY_NEEDED="$(python3 - "$REPO" <<'PY'
import json, sys
from pathlib import Path
root = Path(sys.argv[1]) / "state" / "maintenance"
worker = json.loads((root / "worker.json").read_text())
observer = json.loads((root / "filesystem-observer.json").read_text())
jobs = root / "jobs"
required = [name for name in worker.get("jobs", []) if name != "filesystem_change_observer"]
needed = observer.get("dirty_roots", 0) > 0
for name in required:
    state = json.loads((jobs / f"{name}.json").read_text())
    if state.get("status") != "ok":
        needed = True
print("1" if needed else "0")
PY
)" || cutover_fail "cannot classify stopped maintenance checkpoint/recovery state"
  if [[ "$RECOVERY_NEEDED" == 1 ]]; then
    # Keep FD 7 locked throughout recovery. The helper verifies that inherited FD 7
    # refers to this lock and that a fresh open description cannot acquire it.
    python3 scripts/maintenance_stale_recovery.py --preflight --release-lock-held --indexer-lock-held-by-release >>"$BASE/release.log" 2>&1 || cutover_fail "checkpointed maintenance recovery preflight failed"
    python3 scripts/maintenance_stale_recovery.py --apply --release-lock-held --indexer-lock-held-by-release >>"$BASE/release.log" 2>&1 || cutover_fail "checkpointed maintenance recovery audit could not be applied"
    RECOVERED_MAINTENANCE=1
  fi
fi
if [[ "$RECOVERED_MAINTENANCE" == 1 ]]; then
  bash ./scripts/verify_maintenance_quiesced.sh --allow-recovered-interruption >>"$BASE/release.log" 2>&1 || cutover_fail "recovered maintenance state failed queue/cursor/root-rediscovery quiescence verification"
else
  bash ./scripts/verify_maintenance_quiesced.sh >>"$BASE/release.log" 2>&1 || cutover_fail "maintenance did not prove that all in-flight memory/Qdrant/retention jobs drained cleanly"
fi
# Observe also performs periodic Qdrant metrics and memory-vector maintenance.
# Stop the legacy client before the server starts requiring the new API key.
if systemctl --user is-active --quiet amai-observe.service 2>/dev/null; then
  systemctl --user stop amai-observe.service >>"$BASE/release.log" 2>&1 || cutover_fail "не удалось остановить legacy observe до Qdrant auth cutover"
  for _attempt in $(seq 1 90); do
    systemctl --user is-active --quiet amai-observe.service 2>/dev/null || break
    sleep 1
  done
  systemctl --user is-active --quiet amai-observe.service 2>/dev/null && cutover_fail "observe не завершился после stop"
  systemctl --user is-failed --quiet amai-observe.service 2>/dev/null && cutover_fail "observe завершился с ошибкой вместо graceful HTTP drain"
  OBSERVE_STOP_PID="$(systemctl --user show --property=MainPID --value amai-observe.service 2>/dev/null || echo unknown)"
  [[ "$OBSERVE_STOP_PID" == 0 ]] || cutover_fail "observe MainPID не равен 0 после graceful stop"
fi

if [[ -L .env || ! -f .env || ! -O .env || "$(stat -c '%a' .env 2>/dev/null || true)" != 600 ]]; then
  cutover_fail "protected runtime .env is not an owned regular mode-0600 file"
fi
ENV_BACKUP_TMP="$(mktemp "$BASE/runtime-env-before-$FP.XXXXXX")" || cutover_fail "не удалось создать защищённую резервную копию runtime .env"
if ! chmod 600 "$ENV_BACKUP_TMP"   || ! cp .env "$ENV_BACKUP_TMP"   || ! cmp -s .env "$ENV_BACKUP_TMP"   || ! sync -f "$ENV_BACKUP_TMP"   || ! sync -f "$BASE"; then
  rm -f "$ENV_BACKUP_TMP"
  cutover_fail "не удалось создать и синхронизировать точную защищённую копию прежнего runtime .env"
fi
ENV_BACKUP="$ENV_BACKUP_TMP"
export AMAI_QDRANT_AUTH_CUTOVER=1
AMAI_QDRANT_AUTH_CUTOVER=1 bash ./scripts/ensure_runtime_credentials.sh >>"$BASE/release.log" 2>&1 || cutover_fail "не удалось автоматически подготовить PostgreSQL/Qdrant runtime credentials"
./scripts/prepare_stack_runtime.sh >>"$BASE/release.log" 2>&1 || cutover_fail "не удалось подготовить runtime stack"
./scripts/render_monitoring_config.sh >>"$BASE/release.log" 2>&1 || cutover_fail "не удалось отрендерить конфигурацию monitoring secrets"
bash ./scripts/check_qdrant_authenticated_compose.sh >>"$BASE/release.log" 2>&1 || cutover_fail "authenticated Qdrant Compose contract is invalid"
QDRANT_AUTH_TRANSITION_STARTED=1
if docker inspect ami-prometheus >/dev/null 2>&1 && [[ "$(docker inspect ami-prometheus --format '{{.State.Running}}' 2>/dev/null || true)" == true ]]; then
  ./scripts/docker_wrapper.sh compose --env-file .env --profile monitoring -f compose.yaml -f compose.qdrant-auth.yaml up -d --remove-orphans >>"$BASE/release.log" 2>&1 || cutover_fail "authenticated Qdrant/Prometheus Compose activation failed"
else
  ./scripts/docker_wrapper.sh compose --env-file .env -f compose.yaml -f compose.qdrant-auth.yaml up -d --remove-orphans >>"$BASE/release.log" 2>&1 || cutover_fail "authenticated Qdrant Compose activation failed"
fi
bash ./scripts/verify_qdrant_authenticated_runtime.sh >>"$BASE/release.log" 2>&1 || cutover_fail "live Qdrant API-key/private-network verification failed after activation"
# Bootstrap may change the ami_indexer password/grants. Mark the DB transition before
# invoking it so rollback can restore the exact previous protected writer identity.
POSTGRES_WRITER_TRANSITION_STARTED=1
(
  unset AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY
  source ./scripts/load_env.sh
  "$DEST/amai" bootstrap stack
) >>"$BASE/release.log" 2>&1 || cutover_fail "candidate bootstrap could not reconcile the dedicated PostgreSQL writer role/schema"

ln -sfn "$DEST" "$CUR.tmp" && mv -Tf "$CUR.tmp" "$CUR" || cutover_fail "не удалось переключить current"
echo "$FP" > "$BASE/last_released_fp"
UNIT="$HOME/.config/systemd/user/amai-observe.service"
if [ -f "$UNIT" ] && ! grep -q "$CUR/amai" "$UNIT"; then   # служба должна запускать стабильный бинарь, а не target/release
  sed -i "s#^ExecStart=.*#ExecStart=$CUR/amai observe serve --bind 0.0.0.0:9464#" "$UNIT" || cutover_fail "не удалось обновить ExecStart observe unit"
  systemctl --user daemon-reload || cutover_fail "не удалось перезагрузить user systemd units после обновления observe"
fi
if systemctl --user is-enabled amai-observe >/dev/null 2>&1; then
  systemctl --user restart amai-observe || cutover_fail "не удалось перезапустить observe после переключения release"
  sleep 25
  observe_pid="$(systemctl --user show --property=MainPID --value amai-observe.service 2>/dev/null || echo 0)"
  observe_exe="$(readlink -f "/proc/$observe_pid/exe" 2>/dev/null || true)"
  observe_sha="$(sha256sum "/proc/$observe_pid/exe" 2>/dev/null | awk '{print $1}' || true)"
  expected_exe="$(readlink -f "$DEST/amai")"
  if ! systemctl --user is-active --quiet amai-observe \
    || ! curl -s -m 8 -o /dev/null http://127.0.0.1:9464/ \
    || [[ ! "$observe_pid" =~ ^[0-9]+$ || "$observe_pid" == 0 || "$observe_exe" != "$expected_exe" || "$observe_sha" != "$BINARY_SHA256" ]]; then
    log "служба observe не подтвердила health и точную candidate executable/SHA на $FP — откат на $PREV"
    rollback_runtime_transition
    echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
    board SERVICE "выкладка $FP откатана: amai-observe health/executable SHA mismatch"; exit 1
  fi
  log "PASS: observe PID=$observe_pid executes exact candidate $DEST/amai SHA256=$observe_sha"
fi

# Maintenance must follow the same release pointer as observe. Validate both the service and
# the independent filesystem observer heartbeat before recording this release as healthy.
if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]] || systemctl --user is-enabled amai-maintenance.service >/dev/null 2>&1; then
  INDEX_JOB_STATE="$REPO/state/maintenance/jobs/automatic_code_index_refresh.json"
  INDEX_JOB_STATUS="$(jq -r '.status // ""' "$INDEX_JOB_STATE" 2>/dev/null || true)"
  if [[ "$INDEX_JOB_STATUS" != "ok" && ! ( "$RECOVERED_MAINTENANCE" == 1 && "$INDEX_JOB_STATUS" == "interrupted" ) ]]; then
    log "индексация стала активной/неопределённой до рестарта maintenance; откат $FP без прерывания job"
    rollback_runtime_transition
    echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
    board SERVICE "выкладка $FP отложена: automatic_code_index_refresh активен"
    exit 0
  fi
  if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]]; then
    systemctl --user restart amai-maintenance.service 7>&- || cutover_fail "не удалось перезапустить maintenance после переключения release"
    release_maintenance_index_lock
    maintenance_ready=0
    maintenance_state="$REPO_ROOT/state/maintenance"
    expected_exe="$(readlink -f "$DEST/amai")"
    recovery_epoch_ms=0
    if [[ "$RECOVERED_MAINTENANCE" == 1 ]]; then
      recovery_id="$(jq -r '.recovery_id // ""' "$maintenance_state/worker.json" 2>/dev/null || true)"
      recovery_epoch_ms="$(jq -r '.recovered_at_epoch_ms // 0' "$maintenance_state/recovery/stale-maintenance-$recovery_id.json" 2>/dev/null || echo 0)"
    fi
    for _attempt in $(seq 1 45); do
      if systemctl --user is-active --quiet amai-maintenance.service; then
        maintenance_main_pid="$(systemctl --user show --property=MainPID --value amai-maintenance.service 2>/dev/null || echo 0)"
        worker_pid="$(jq -r '.pid // 0' "$maintenance_state/worker.json" 2>/dev/null || echo 0)"
        worker_status="$(jq -r '.status // ""' "$maintenance_state/worker.json" 2>/dev/null || echo '')"
        worker_updated_ms="$(jq -r '.updated_at_epoch_ms // 0' "$maintenance_state/worker.json" 2>/dev/null || echo 0)"
        observer_pid="$(jq -r '.pid // 0' "$maintenance_state/filesystem-observer.json" 2>/dev/null || echo 0)"
        observer_status="$(jq -r '.status // ""' "$maintenance_state/filesystem-observer.json" 2>/dev/null || echo '')"
        observer_updated_ms="$(jq -r '.updated_at_epoch_ms // 0' "$maintenance_state/filesystem-observer.json" 2>/dev/null || echo 0)"
        index_job_pid="$(jq -r '.process_id // 0' "$maintenance_state/jobs/automatic_code_index_refresh.json" 2>/dev/null || echo 0)"
        index_job_status="$(jq -r '.status // ""' "$maintenance_state/jobs/automatic_code_index_refresh.json" 2>/dev/null || echo '')"
        index_job_failures="$(jq -r '.consecutive_failures // 0' "$maintenance_state/jobs/automatic_code_index_refresh.json" 2>/dev/null || echo 0)"
        index_job_started_ms="$(jq -r '.last_started_epoch_ms // 0' "$maintenance_state/jobs/automatic_code_index_refresh.json" 2>/dev/null || echo 0)"
        worker_exe="$(readlink -f "/proc/$worker_pid/exe" 2>/dev/null || true)"
        worker_sha="$(sha256sum "/proc/$worker_pid/exe" 2>/dev/null | awk '{print $1}' || true)"
        now_s="$(date +%s)"
        # Require the index job to have started under this exact process, not merely inherit a
        # stale healthy state file from the previous release.
        if [[ "$worker_pid" =~ ^[0-9]+$ && "$worker_pid" != "0" && "$worker_pid" == "$maintenance_main_pid" && "$worker_pid" == "$observer_pid" && "$index_job_pid" == "$worker_pid" && ( "$index_job_status" == "running" || ( "$index_job_status" == "ok" && "$index_job_failures" == "0" ) ) && "$worker_status" == "running" && "$observer_status" == "running" && "$worker_updated_ms" =~ ^[0-9]+$ && "$observer_updated_ms" =~ ^[0-9]+$ && "$worker_exe" == "$expected_exe" && "$worker_sha" == "$BINARY_SHA256" && "$index_job_started_ms" =~ ^[0-9]+$ && "$index_job_started_ms" -gt "$recovery_epoch_ms" ]]; then
          worker_updated_s=$((worker_updated_ms / 1000))
          observer_updated_s=$((observer_updated_ms / 1000))
          if (( now_s >= worker_updated_s && now_s - worker_updated_s < 90 && now_s >= observer_updated_s && now_s - observer_updated_s < 60 )); then
            maintenance_ready=1
            log "PASS: maintenance PID=$worker_pid executes exact candidate $DEST/amai SHA256=$worker_sha; index_job_started_ms=$index_job_started_ms recovery_epoch_ms=$recovery_epoch_ms"
            break
          fi
        fi
      fi
      sleep 1
    done
    if [[ "$maintenance_ready" != "1" ]]; then
      log "amai-maintenance не прошёл health-check на $FP — откат на $PREV"
      rollback_runtime_transition
      echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
      board SERVICE "выкладка $FP откатана: amai-maintenance не прошёл health-check"; exit 1
    fi
  else
    release_maintenance_index_lock
    systemctl --user is-active --quiet amai-maintenance.service && cutover_fail "maintenance неожиданно запустился, хотя до выкладки был остановлен"
    if [[ "$RECOVERED_MAINTENANCE" == 1 ]]; then
      bash ./scripts/verify_maintenance_quiesced.sh --allow-recovered-interruption >>"$BASE/release.log" 2>&1 || cutover_fail "maintenance lost its recovered stopped state after release"
    else
      bash ./scripts/verify_maintenance_quiesced.sh >>"$BASE/release.log" 2>&1 || cutover_fail "maintenance lost its stopped state after release"
    fi
    log "PASS: maintenance remains stopped because it was inactive before cutover"
  fi
fi
if ! ./scripts/verify_qdrant_point_id_writer_deployment.sh "$CUR/amai" >>"$BASE/release.log" 2>&1; then
  log "Qdrant point-ID deployed-writer verification failed on $FP — rollback to $PREV"
  rollback_runtime_transition
  echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
  board SERVICE "выкладка $FP откатана: active maintenance/observe binary missed Qdrant point-ID provenance/safety checks"; exit 1
fi
if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]]; then
  if ! bash ./scripts/verify_postgres_indexer_writer_runtime.sh >>"$BASE/release.log" 2>&1; then
    log "live PostgreSQL dedicated-writer session verification failed on $FP — rollback to $PREV"
    rollback_runtime_transition
    echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
    board SERVICE "выкладка $FP откатана: maintenance did not prove a live PostgreSQL writer session"; exit 1
  fi
else
  if ! bash ./scripts/verify_postgres_indexer_writer_runtime.sh --identity-only >>"$BASE/release.log" 2>&1; then
    log "PostgreSQL dedicated-writer identity verification failed on $FP — rollback to $PREV"
    rollback_runtime_transition
    echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
    board SERVICE "выкладка $FP откатана: dedicated PostgreSQL writer identity/grants are invalid"; exit 1
  fi
fi
# Preserve older release directories for a manual/verified rollback; do not recursively delete
# release artifacts as part of an otherwise successful deployment.
log "retention: existing release directories preserved for rollback"
[[ -n "$ENV_BACKUP" ]] && rm -f "$ENV_BACKUP"
ENV_BACKUP=""
log "ВЫЛОЖЕНО $FP → $DEST"
if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]]; then
  board SERVICE "выложена сборка $FP (scope=$TEST_SCOPE, гейты + проба пройдены); current → $DEST; observe и ранее активная maintenance перезапущены/проверены"
else
  board SERVICE "выложена сборка $FP (scope=$TEST_SCOPE, гейты + проба пройдены); current → $DEST; observe перезапущен/проверен; maintenance сохранён остановленным по прежнему состоянию"
fi

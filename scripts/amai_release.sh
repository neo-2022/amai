#!/usr/bin/env bash
# Автоматическая выкладка проверенной сборки Amai (запускается таймером amai-release.timer).
# Гейты (дерево «тихое», нет активных замков агентов, check + изолированные тесты) → release-сборка →
# проба MCP tools/list → атомарное переключение ~/.local/share/amai/current → рестарт amai-observe →
# проверка живости → откат при провале. Ничего не делает, если сборка не менялась с прошлой выкладки.
# Переменные: AMAI_RELEASE_DRY_RUN=1 (только гейты), AMAI_RELEASE_QUIET_MIN (по умолчанию 20),
# AMAI_RELEASE_FORCE=1. Для owner-authorized indexer-only rollout: AMAI_RELEASE_LOCAL_INDEXER_ONLY=1;
# иначе требуется зарегистрированный canonical proof entrypoint через AMAI_RELEASE_TEST_ENTRYPOINT.
set -uo pipefail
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
log "кандидат $FP"
fail() { log "ОТКАЗ выкладки $FP: $1"; echo "$FP" > "$BASE/last_failed_fp"; board BUILD "выкладка заблокирована ($FP): $1"; exit 1; }

# --- 3. гейты ---
"$W/tools/safe_build.sh" "$AG" cargo check --bin amai --tests >>"$BASE/release.log" 2>&1 || fail "cargo check --tests не проходит"
TEST_SCOPE="canonical"
if [[ -n "${AMAI_RELEASE_TEST_ENTRYPOINT:-}" ]]; then
  ./scripts/test_isolated.sh "$AMAI_RELEASE_TEST_ENTRYPOINT" >>"$BASE/release.log" 2>&1 || fail "canonical isolated test entrypoint не прошёл"
elif [[ "${AMAI_RELEASE_LOCAL_INDEXER_ONLY:-}" == "1" ]]; then
  TEST_SCOPE="owner-authorized-local-indexer-unit-only"
  ./scripts/test_local_indexer_unit.sh >>"$BASE/release.log" 2>&1 || fail "local indexer unit suite не прошёл"
  log "OWNER-AUTHORIZED LIMITED TEST SCOPE: $TEST_SCOPE; canonical manifest remains empty; full/integration suite not claimed"
else
  fail "нет canonical test entrypoint; для узкого indexer rollout требуется явный AMAI_RELEASE_LOCAL_INDEXER_ONLY=1"
fi
[ -n "${AMAI_RELEASE_DRY_RUN:-}" ] && { log "dry-run: гейты пройдены для $FP"; exit 0; }

# --- 4. release-сборка ---
"$W/tools/safe_build.sh" "$AG" cargo build --release --bin amai >>"$BASE/release.log" 2>&1 || fail "cargo build --release не удалась"
TS=$(date +%Y%m%d-%H%M%S); DEST="$REL/$TS-$FP"; mkdir -p "$DEST"
cp target/release/amai "$DEST/amai" || fail "не удалось скопировать бинарь"
printf 'fingerprint=%s\nbuilt=%s\ngit_head=%s\ntest_scope=%s\n' "$FP" "$(date '+%F %T')" "$(git rev-parse --short HEAD)" "$TEST_SCOPE" > "$DEST/VERSION"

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
need={"amai_memory_remember","amai_memory_recall","amai_memory_forget"}
print(len(t)); sys.exit(0 if need<=set(t) and len(t)>=18 else 3)
PY
)
(
  set -a; source ./.env; set +a
  export AMI_POSTGRES_DSN="${AMI_POSTGRES_DSN%/*}/amai_test" AMI_APP_POSTGRES_DSN="${AMI_APP_POSTGRES_DSN%/*}/amai_test" AMI_PG_DB=amai_test
  flock -w 300 "${TMPDIR:-/tmp}/amai-test-isolated.lock" timeout 120 python3 -c "$PROBE" "$DEST/amai"
) >>"$BASE/release.log" 2>&1 || fail "проба tools/list нового бинаря не прошла"

# --- 6. переключение и рестарт ---
PREV=$(readlink -f "$CUR" 2>/dev/null || true)
ln -sfn "$DEST" "$CUR.tmp" && mv -Tf "$CUR.tmp" "$CUR" || fail "не удалось переключить current"
echo "$FP" > "$BASE/last_released_fp"
UNIT="$HOME/.config/systemd/user/amai-observe.service"
if [ -f "$UNIT" ] && ! grep -q "$CUR/amai" "$UNIT"; then   # служба должна запускать стабильный бинарь, а не target/release
  sed -i "s#^ExecStart=.*#ExecStart=$CUR/amai observe serve --bind 0.0.0.0:9464#" "$UNIT"
  systemctl --user daemon-reload
fi
if systemctl --user is-enabled amai-observe >/dev/null 2>&1; then
  systemctl --user restart amai-observe
  sleep 25
  if ! systemctl --user is-active --quiet amai-observe || ! curl -s -m 8 -o /dev/null http://127.0.0.1:9464/; then
    log "служба не поднялась на $FP — откат на $PREV"
    if [ -n "$PREV" ]; then
      ln -sfn "$PREV" "$CUR.tmp" && mv -Tf "$CUR.tmp" "$CUR"
      systemctl --user restart amai-observe || true
      systemctl --user restart amai-maintenance.service || true
    fi
    echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
    board SERVICE "выкладка $FP откатана: amai-observe не поднялся"; exit 1
  fi
fi

# Maintenance must follow the same release pointer as observe. Validate both the service and
# the independent filesystem observer heartbeat before recording this release as healthy.
if systemctl --user is-enabled amai-maintenance.service >/dev/null 2>&1; then
  systemctl --user restart amai-maintenance.service
  maintenance_ready=0
  maintenance_state="$REPO_ROOT/state/maintenance"
  for _attempt in $(seq 1 45); do
    if systemctl --user is-active --quiet amai-maintenance.service; then
      worker_pid="$(jq -r '.pid // 0' "$maintenance_state/worker.json" 2>/dev/null || echo 0)"
      worker_status="$(jq -r '.status // ""' "$maintenance_state/worker.json" 2>/dev/null || echo '')"
      worker_updated_ms="$(jq -r '.updated_at_epoch_ms // 0' "$maintenance_state/worker.json" 2>/dev/null || echo 0)"
      observer_pid="$(jq -r '.pid // 0' "$maintenance_state/filesystem-observer.json" 2>/dev/null || echo 0)"
      observer_status="$(jq -r '.status // ""' "$maintenance_state/filesystem-observer.json" 2>/dev/null || echo '')"
      observer_updated_ms="$(jq -r '.updated_at_epoch_ms // 0' "$maintenance_state/filesystem-observer.json" 2>/dev/null || echo 0)"
      index_job_pid="$(jq -r '.process_id // 0' "$maintenance_state/jobs/automatic_code_index_refresh.json" 2>/dev/null || echo 0)"
      index_job_status="$(jq -r '.status // ""' "$maintenance_state/jobs/automatic_code_index_refresh.json" 2>/dev/null || echo '')"
      index_job_failures="$(jq -r '.consecutive_failures // 0' "$maintenance_state/jobs/automatic_code_index_refresh.json" 2>/dev/null || echo 0)"
      now_s="$(date +%s)"
      # Require the index job to have started under this exact process, not merely inherit a
      # stale healthy state file from the previous release.
      if [[ "$worker_pid" =~ ^[0-9]+$ && "$worker_pid" != "0" && "$worker_pid" == "$observer_pid" && "$index_job_pid" == "$worker_pid" && ( "$index_job_status" == "running" || ( "$index_job_status" == "ok" && "$index_job_failures" == "0" ) ) && "$worker_status" == "running" && "$observer_status" == "running" && "$worker_updated_ms" =~ ^[0-9]+$ && "$observer_updated_ms" =~ ^[0-9]+$ ]]; then
        worker_updated_s=$((worker_updated_ms / 1000))
        observer_updated_s=$((observer_updated_ms / 1000))
        if (( now_s >= worker_updated_s && now_s - worker_updated_s < 90 && now_s >= observer_updated_s && now_s - observer_updated_s < 60 )); then
          maintenance_ready=1
          break
        fi
      fi
    fi
    sleep 1
  done
  if [[ "$maintenance_ready" != "1" ]]; then
    log "amai-maintenance не прошёл health-check на $FP — откат на $PREV"
    if [ -n "$PREV" ]; then
      ln -sfn "$PREV" "$CUR.tmp" && mv -Tf "$CUR.tmp" "$CUR"
      if systemctl --user is-enabled --quiet amai-observe.service 2>/dev/null; then
        systemctl --user restart amai-observe.service || true
      fi
      systemctl --user restart amai-maintenance.service || true
    fi
    echo "$FP" > "$BASE/last_failed_fp"; rm -f "$BASE/last_released_fp"
    board SERVICE "выкладка $FP откатана: amai-maintenance не прошёл health-check"; exit 1
  fi
fi
# Preserve older release directories for a manual/verified rollback; do not recursively delete
# release artifacts as part of an otherwise successful deployment.
log "retention: existing release directories preserved for rollback"
log "ВЫЛОЖЕНО $FP → $DEST"
board SERVICE "выложена сборка $FP (scope=$TEST_SCOPE, гейты + проба пройдены); current → $DEST; observe и maintenance перезапущены/проверены при включённых службах"

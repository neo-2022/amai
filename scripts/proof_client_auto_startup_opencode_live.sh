#!/usr/bin/env bash
set -euo pipefail

# Native OpenCode server-session proof. Unlike the synthetic proof, this starts the
# installed OpenCode runtime and creates a real OpenCode session through its local API.
# No model request is sent; POST /session is sufficient to emit session.created.
cd "$(dirname "$0")/.."
if [[ "${AMAI_TEST_ISOLATED_LOCK_HELD:-0}" != "1" ]]; then
  export AMAI_TEST_ISOLATED_LOCK_HELD=1
  exec flock --exclusive "${TMPDIR:-/tmp}/amai-test-isolated.lock" "$0" "$@"
fi

repo_root="$(pwd -P)"
source "${repo_root}/scripts/load_env.sh"
source "${repo_root}/scripts/isolate_proof_environment.sh"
"${repo_root}/scripts/prepare_isolated_test_fixtures.sh"
export PATH="${HOME}/.cargo/bin:/home/art/.local/bin:/usr/bin:/bin"
command -v opencode >/dev/null 2>&1 || { echo "proof_client_auto_startup_opencode_live: opencode CLI is unavailable" >&2; exit 2; }
command -v curl >/dev/null 2>&1 || { echo "proof_client_auto_startup_opencode_live: curl is unavailable" >&2; exit 2; }
command -v psql >/dev/null 2>&1 || { echo "proof_client_auto_startup_opencode_live: psql is unavailable" >&2; exit 2; }

cargo build --release --quiet
real_home="${HOME}"
export RUSTUP_HOME="${RUSTUP_HOME:-${real_home}/.rustup}"
export CARGO_HOME="${CARGO_HOME:-${real_home}/.cargo}"

temp_home="$(mktemp -d /tmp/amai-opencode-live-home-XXXXXX)"
temp_repo="$(mktemp -d /tmp/amai-opencode-live-workspace-XXXXXX)"
project_code="proof_opencode_live_$(date +%s%N)"
port="$(shuf -i 20000-45000 -n 1)"
server_pid=""
export HOME="${temp_home}"
export XDG_STATE_HOME="${temp_home}/.local/state"
export AMAI_INSTALL_STATE_PATH="${temp_home}/install_state.json"
export AMAI_CLIENT_LIFECYCLE_HOME="${temp_home}/client-lifecycle"
export OPENCODE_CONFIG_DIR="${temp_home}/.config/opencode"
export OPENCODE_DISABLE_AUTOUPDATE=1

cleanup() {
  if [[ -n "${server_pid}" ]]; then
    kill "${server_pid}" 2>/dev/null || true
    wait "${server_pid}" 2>/dev/null || true
  fi
  rm -rf "${temp_home}" "${temp_repo}"
}
trap cleanup EXIT

# Register and seed a disposable project only in amai_test.
cargo run --release --quiet -- project register \
  --code "${project_code}" \
  --display-name "OpenCode live continuity hook proof" \
  --repo-root "${temp_repo}" \
  --workspace default >/dev/null
cargo run --release --quiet -- namespace ensure \
  --project "${project_code}" --code continuity --display-name Continuity >/dev/null
AMAI_PLATFORM_THREAD_ID="opencode-live-seed-${project_code}" cargo run --release --quiet -- continuity handoff \
  --project "${project_code}" --namespace continuity \
  --headline "OpenCode live hook proof" \
  --next-step "Verify native session.created continuity hook" \
  --promote-active-workline >/dev/null

AMAI_PLATFORM_THREAD_ID="opencode-live-seed-${project_code}" cargo run --release --quiet -- bootstrap onboarding \
  --client opencode --workspace-root "${temp_repo}" \
  --yes --skip-stack --skip-release-build --client-only >/dev/null
plugin="${temp_repo}/.opencode/plugins/amai-continuity.js"
state_file="${temp_repo}/.amai/continuity/project-chat-startup-state.json"
test -f "${plugin}"
# Ensure the state can only be produced by the native session event below.
rm -f "${state_file}"

base_url="http://127.0.0.1:${port}"
server_log="${temp_home}/opencode-server.log"
(
  cd "${temp_repo}"
  opencode serve --hostname 127.0.0.1 --port "${port}" --print-logs --log-level INFO
) >"${server_log}" 2>&1 &
server_pid=$!
health_code=""
for _ in $(seq 1 60); do
  health_code="$(curl -sS -o "${temp_home}/health.json" -w '%{http_code}' "${base_url}/global/health" 2>/dev/null || true)"
  [[ "${health_code}" == "200" ]] && break
  kill -0 "${server_pid}" 2>/dev/null || { cat "${server_log}" >&2; exit 1; }
  sleep 0.25
done
if [[ "${health_code}" != "200" ]]; then
  echo "proof_client_auto_startup_opencode_live: OpenCode server health endpoint did not become ready (HTTP ${health_code})" >&2
  cat "${server_log}" >&2
  exit 1
fi

# Creating a session through OpenCode's own API emits the real session.created event;
# it does not call a model or send workspace content to an external provider.
session_response="${temp_home}/session.json"
session_code="$(curl -sS -o "${session_response}" -w '%{http_code}' \
  -X POST "${base_url}/session" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Amai live continuity hook proof"}' 2>/dev/null || true)"
if [[ "${session_code}" != "200" && "${session_code}" != "201" ]]; then
  echo "proof_client_auto_startup_opencode_live: POST /session failed (HTTP ${session_code})" >&2
  cat "${session_response}" >&2 || true
  cat "${server_log}" >&2
  exit 1
fi
session_id="$(jq -er '.id' "${session_response}")"
test -n "${session_id}"

state_ready=0
for _ in $(seq 1 60); do
  if [[ -f "${state_file}" ]] && jq -e \
    '.continuity_startup_summary.headline == "OpenCode live hook proof" and
     .workflow_promotion_state.source_event_match == true and
     .workflow_promotion_state.headline_match == true and
     .continuity_startup_summary.execctl_active_lease.source_event_id == .workflow_promotion_state.current_user_redirect_id' \
    "${state_file}" >/dev/null 2>&1; then
    state_ready=1
    break
  fi
  sleep 0.25
done
if [[ "${state_ready}" != "1" ]]; then
  echo "proof_client_auto_startup_opencode_live: native session.created did not materialize a consistent Amai startup state" >&2
  cat "${server_log}" >&2
  [[ -f "${state_file}" ]] && jq '{continuity_startup_summary,workflow_promotion_state}' "${state_file}" >&2 || true
  exit 1
fi

# Verify the session ID reported by OpenCode became the active lease's owner thread.
owner_thread="$(psql "${AMI_POSTGRES_DSN}" -X -tA -v ON_ERROR_STOP=1 -c \
  "SELECT l.owner_thread_id FROM ami.execctl_task_leases l JOIN ami.projects p ON p.project_id = l.project_id JOIN ami.namespaces n ON n.namespace_id = l.namespace_id WHERE p.code = '${project_code}' AND n.code = 'continuity' ORDER BY l.heartbeat_at_epoch_ms DESC LIMIT 1")"
if [[ "${owner_thread}" != "${session_id}" ]]; then
  echo "proof_client_auto_startup_opencode_live: active lease owner does not match OpenCode session ID (expected ${session_id}, got ${owner_thread})" >&2
  cat "${server_log}" >&2
  exit 1
fi
state_timestamp="$(jq -r '.generated_at_epoch_ms' "${state_file}")"

# Negative control: a managed disable marker must suppress the next native session hook.
printf 'AMAI MANAGED CLIENT LIFECYCLE v1\nkind=disabled\ntransaction_id=live-negative-control\n' > "${temp_repo}/.opencode/plugins/amai-continuity.disabled"
negative_response="${temp_home}/session-negative.json"
negative_code="$(curl -sS -o "${negative_response}" -w '%{http_code}' \
  -X POST "${base_url}/session" \
  -H 'Content-Type: application/json' \
  -d '{"title":"Amai disabled marker negative control"}' 2>/dev/null || true)"
if [[ "${negative_code}" != "200" && "${negative_code}" != "201" ]]; then
  echo "proof_client_auto_startup_opencode_live: negative-control session creation failed (HTTP ${negative_code})" >&2
  cat "${negative_response}" >&2 || true
  exit 1
fi
sleep 1
state_timestamp_after="$(jq -r '.generated_at_epoch_ms' "${state_file}")"
owner_thread_after="$(psql "${AMI_POSTGRES_DSN}" -X -tA -v ON_ERROR_STOP=1 -c \
  "SELECT l.owner_thread_id FROM ami.execctl_task_leases l JOIN ami.projects p ON p.project_id = l.project_id JOIN ami.namespaces n ON n.namespace_id = l.namespace_id WHERE p.code = '${project_code}' AND n.code = 'continuity' ORDER BY l.heartbeat_at_epoch_ms DESC LIMIT 1")"
[[ "${state_timestamp_after}" == "${state_timestamp}" ]]
[[ "${owner_thread_after}" == "${session_id}" ]]

echo "proof_client_auto_startup_opencode_live: ok (session_id=${session_id}; disabled-marker negative control passed)"

#!/usr/bin/env bash
set -euo pipefail

# Native Kimi Code SessionStart proof. Uses a local-only dummy model endpoint;
# no provider credentials or paid model calls are needed. Install Kimi Code with
# the official installer, then set KIMI_BIN to its executable for this proof.
cd "$(dirname "$0")/.."
repo_root="$(pwd -P)"
source "$repo_root/scripts/load_env.sh"
source "$repo_root/scripts/isolate_proof_environment.sh"
"$repo_root/scripts/prepare_isolated_test_fixtures.sh"

real_home="${HOME}"
export CARGO_HOME="${CARGO_HOME:-${real_home}/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-${real_home}/.rustup}"
export PATH="${CARGO_HOME}/bin:/usr/bin:/bin:${PATH}"
KIMI_BIN="${KIMI_BIN:-$(command -v kimi || true)}"
if [[ -z "$KIMI_BIN" || ! -x "$KIMI_BIN" ]]; then
  echo "proof_client_auto_startup_kimi_code_live: install official Kimi Code CLI and set KIMI_BIN; no paid API access is required for this proof" >&2
  exit 2
fi

# This native client proof is explicitly serialized against other amai_test users.
# It mutates only a disposable workspace, a disposable Kimi home, and amai_test.
temp_home="$(mktemp -d /tmp/amai-kimi-live-home-XXXXXX)"
workspace="$(mktemp -d /tmp/amai-kimi-live-workspace-XXXXXX)"
project_code="proof_kimi_live_$(date +%s%N)"
export HOME="$temp_home"
export KIMI_CODE_HOME="$temp_home/.kimi-code"
export XDG_STATE_HOME="$temp_home/.local/state"
export AMAI_INSTALL_STATE_PATH="$temp_home/install_state.json"
export AMAI_CLIENT_LIFECYCLE_HOME="$temp_home/client-lifecycle"
export TERM=xterm-256color
export CI=1
mkdir -p "$KIMI_CODE_HOME"
cleanup() { rm -rf "$temp_home" "$workspace"; }
trap cleanup EXIT

"$KIMI_BIN" --version
cat > "$KIMI_CODE_HOME/config.toml" <<'TOML'
default_model = "local-test/mock"
telemetry = false
auto_session_title = false
[providers."local-test"]
type = "openai"
base_url = "http://127.0.0.1:9/v1"
api_key = "not-a-real-key"
[models."local-test/mock"]
provider = "local-test"
model = "mock"
max_context_size = 32768
capabilities = ["tool_use"]
TOML
"$KIMI_BIN" doctor config "$KIMI_CODE_HOME/config.toml" >/dev/null

cargo run --release --quiet -- project register \
  --code "$project_code" --display-name "Kimi native SessionStart proof" \
  --repo-root "$workspace" --workspace default >/dev/null
cargo run --release --quiet -- namespace ensure \
  --project "$project_code" --code continuity --display-name Continuity >/dev/null
seed_thread="kimi-live-seed-${project_code}"
AMAI_PLATFORM_THREAD_ID="$seed_thread" cargo run --release --quiet -- continuity handoff \
  --project "$project_code" --namespace continuity \
  --headline "Kimi native session proof" \
  --next-step "Verify Kimi SessionStart hook without model request" >/dev/null
AMAI_PLATFORM_THREAD_ID="$seed_thread" "$repo_root/scripts/continuity_startup.sh" \
  --repo-root "$workspace" --namespace continuity --json >/dev/null
AMAI_PLATFORM_THREAD_ID="$seed_thread" cargo run --release --quiet -- bootstrap onboarding \
  --client kimi-code --workspace-root "$workspace" \
  --yes --skip-stack --skip-release-build --client-only >/dev/null

config="$KIMI_CODE_HOME/config.toml"
state="$workspace/.amai/continuity/project-chat-startup-state.json"
test -f "$workspace/.kimi-code/mcp.json"
grep -q 'event = "SessionStart"' "$config"
grep -q 'kimi_code_session_start_hook.sh' "$config"
test -x "$repo_root/scripts/kimi_code_session_start_hook.sh"
rm -f "$state"

run_native_session() {
  local label="$1"
  local log_path="$2"
  KIMI_BIN="$KIMI_BIN" WORKSPACE="$workspace" STATE_PATH="$state" LABEL="$label" \
    python3 - <<'PYTUI' >"$log_path.driver" 2>&1
import os, pty, select, signal, sys, time
binary = os.environ["KIMI_BIN"]
cwd = os.environ["WORKSPACE"]
state_path = os.environ["STATE_PATH"]
label = os.environ["LABEL"]
env = os.environ.copy()
pid, fd = pty.fork()
if pid == 0:
    os.chdir(cwd)
    os.execvpe(binary, [binary], env)
out = bytearray()
trust_sent = False
prompt_sent = False
enter_sent = False
prompt_time = 0.0
state_seen = False
start = time.monotonic()
with open(os.environ["LOG_PATH"], "wb") as log:
    while time.monotonic() - start < 30:
        ready, _, _ = select.select([fd], [], [], 0.1)
        if ready:
            try: chunk = os.read(fd, 65536)
            except OSError: break
            if not chunk: break
            out.extend(chunk); log.write(chunk); log.flush()
            if not trust_sent and b"Trust this folder?" in out:
                os.write(fd, b"\r"); trust_sent = True
            if not prompt_sent and b"No session yet" in out:
                os.write(fd, b"Verify Amai SessionStart for this disposable project only; do not use tools.")
                prompt_sent = True
                prompt_time = time.monotonic()
            elif prompt_sent and not enter_sent and time.monotonic() - prompt_time > 0.5:
                os.write(fd, b"\r")
                enter_sent = True
        if prompt_sent and enter_sent:
            if label == "positive" and os.path.isfile(state_path):
                state_seen = True
                try: os.write(fd, b"\x04\x04")
                except OSError: pass
                break
            if label == "negative" and time.monotonic() - prompt_time > 2.5:
                try: os.write(fd, b"\x04\x04")
                except OSError: pass
                break
        done, _ = os.waitpid(pid, os.WNOHANG)
        if done: pid = -1; break
if pid > 0:
    deadline = time.monotonic() + 4
    while time.monotonic() < deadline:
        done, _ = os.waitpid(pid, os.WNOHANG)
        if done: pid = -1; break
        time.sleep(0.1)
if pid > 0:
    os.kill(pid, signal.SIGTERM)
    try: os.waitpid(pid, 0)
    except ChildProcessError: pass
print("trust_prompt_seen=" + str(trust_sent).lower())
print("prompt_submitted=" + str(prompt_sent and enter_sent).lower())
print("startup_state_seen=" + str(state_seen).lower())
PYTUI
  cat "$log_path.driver"
}

export LOG_PATH="$temp_home/kimi-positive.tui.log"
run_native_session positive "$temp_home/kimi-positive.tui.log"
test -f "$state" || { tail -100 "$temp_home/kimi-positive.tui.log" >&2; exit 1; }
positive_session_id="$("$KIMI_BIN" session list --cwd "$workspace" --json | jq -er 'sort_by(.createdAt) | last | .id')"
test -n "$positive_session_id"
state_consistent="$(jq -r '.workflow_promotion_state.source_event_match == true and .workflow_promotion_state.headline_match == true and (.continuity_startup_summary.execctl_active_lease.source_event_id == .workflow_promotion_state.current_user_redirect_id)' "$state")"
[[ "$state_consistent" == "true" ]]
owner_thread="$(psql "$AMI_POSTGRES_DSN" -X -tA -v ON_ERROR_STOP=1 -c \
  "SELECT l.owner_thread_id FROM ami.execctl_task_leases l JOIN ami.projects p ON p.project_id = l.project_id JOIN ami.namespaces n ON n.namespace_id = l.namespace_id WHERE p.code = '${project_code}' AND n.code = 'continuity' ORDER BY l.heartbeat_at_epoch_ms DESC LIMIT 1")"
if [[ "$owner_thread" != "$positive_session_id" ]]; then
  echo "Kimi session ID / Amai lease owner mismatch: session=${positive_session_id} owner=${owner_thread}" >&2
  exit 1
fi
cp "$state" "$temp_home/state.before-negative.json"
state_sha_before="$(sha256sum "$state" | awk '{print $1}')"

# Negative control: the real Kimi CLI creates a second session, but the disabled
# marker must suppress the Amai startup hook and leave the previous runtime state intact.
printf 'AMAI MANAGED CLIENT LIFECYCLE v1\nkind=disabled\ntransaction_id=kimi-live-negative-control\n' \
  > "$workspace/.kimi-code/amai-continuity.disabled"
export LOG_PATH="$temp_home/kimi-negative.tui.log"
run_native_session negative "$temp_home/kimi-negative.tui.log"
negative_session_id="$("$KIMI_BIN" session list --cwd "$workspace" --json | jq -er 'sort_by(.createdAt) | last | .id')"
[[ "$negative_session_id" != "$positive_session_id" ]]
state_sha_after="$(sha256sum "$state" | awk '{print $1}')"
[[ "$state_sha_after" == "$state_sha_before" ]]
owner_thread_after="$(psql "$AMI_POSTGRES_DSN" -X -tA -v ON_ERROR_STOP=1 -c \
  "SELECT l.owner_thread_id FROM ami.execctl_task_leases l JOIN ami.projects p ON p.project_id = l.project_id JOIN ami.namespaces n ON n.namespace_id = l.namespace_id WHERE p.code = '${project_code}' AND n.code = 'continuity' ORDER BY l.heartbeat_at_epoch_ms DESC LIMIT 1")"
[[ "$owner_thread_after" == "$positive_session_id" ]]

echo "proof_client_auto_startup_kimi_code_live: ok (positive_session=${positive_session_id}; negative_session=${negative_session_id}; lease_owner matched; disabled-marker negative control passed; model endpoint was localhost-only)"

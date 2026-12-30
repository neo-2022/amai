#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
unit_name="amai-stack.service"
maintenance_unit_name="amai-maintenance.service"
release_unit_name="${AMAI_RELEASE_AUTOSTART_UNIT_NAME:-amai-release.service}"
release_timer_name="${AMAI_RELEASE_AUTOSTART_TIMER_NAME:-amai-release.timer}"
unit_dir="$HOME/.config/systemd/user"
if [[ -n "$(printenv AMAI_STACK_AUTOSTART_UNIT_NAME 2>/dev/null || true)" ]]; then
  unit_name="$(printenv AMAI_STACK_AUTOSTART_UNIT_NAME)"
fi
if [[ -n "$(printenv AMAI_MAINTENANCE_AUTOSTART_UNIT_NAME 2>/dev/null || true)" ]]; then
  maintenance_unit_name="$(printenv AMAI_MAINTENANCE_AUTOSTART_UNIT_NAME)"
fi
if [[ -n "$(printenv AMAI_STACK_AUTOSTART_UNIT_DIR 2>/dev/null || true)" ]]; then
  unit_dir="$(printenv AMAI_STACK_AUTOSTART_UNIT_DIR)"
fi
unit_path="$unit_dir/$unit_name"
maintenance_unit_path="$unit_dir/$maintenance_unit_name"
release_unit_path="$unit_dir/$release_unit_name"
release_timer_path="$unit_dir/$release_timer_name"
launcher_script="$repo_root/scripts/run_stack_service.sh"
maintenance_launcher_script="$repo_root/scripts/run_maintenance_service.sh"
release_launcher_script="$repo_root/scripts/amai_release.sh"
user_uid="$(id -u)"
path_env="$HOME/.local/bin:$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"

if [[ "$(id -u)" == "0" ]]; then
  echo "install_stack_autostart.sh must run as the target unprivileged user, not root" >&2
  exit 1
fi

mkdir -p "$unit_dir"

unit_tmp_path="$unit_path.tmp.$$"
cat >"$unit_tmp_path" <<EOF_UNIT
[Unit]
Description=Amai local stack bootstrap
Wants=network-online.target
After=network-online.target
StartLimitIntervalSec=300
StartLimitBurst=5

[Service]
Type=oneshot
RemainAfterExit=yes
WorkingDirectory=$repo_root
Environment=HOME=$HOME
Environment=PATH=$path_env
ExecStart=$launcher_script
Restart=on-failure
RestartSec=15s

[Install]
WantedBy=default.target
EOF_UNIT
mv "$unit_tmp_path" "$unit_path"

maintenance_tmp_path="$maintenance_unit_path.tmp.$$"
cat >"$maintenance_tmp_path" <<EOF_UNIT
[Unit]
Description=Amai automatic memory maintenance and incremental code indexing
Wants=network-online.target
Requires=$unit_name
After=network-online.target $unit_name
StartLimitIntervalSec=300
StartLimitBurst=10

[Service]
Type=simple
WorkingDirectory=$repo_root
Environment=HOME=$HOME
Environment=PATH=$path_env
ExecStart=$maintenance_launcher_script
Restart=always
RestartSec=15s
# Allow ONNX Runtime to use up to 16 CPU threads for initial backfills while keeping low scheduling priority.
CPUQuota=1600%
CPUWeight=50
Nice=5
IOSchedulingClass=best-effort
IOSchedulingPriority=6
KillSignal=SIGINT
# SIGINT/SIGTERM triggers graceful draining of in-flight periodic jobs and the isolated indexer.
# Guarded release recomputes this bound from config/maintenance.toml before stopping the service.
TimeoutStopSec=7500s

[Install]
WantedBy=default.target
EOF_UNIT
mv "$maintenance_tmp_path" "$maintenance_unit_path"

release_tmp_path="$release_unit_path.tmp.$$"
cat >"$release_tmp_path" <<EOF_UNIT
[Unit]
Description=Amai guarded release with full regression checks
Requires=$unit_name
After=network-online.target $unit_name

[Service]
Type=oneshot
WorkingDirectory=$repo_root
Environment=HOME=$HOME
Environment=PATH=$path_env
Environment=XDG_RUNTIME_DIR=/run/user/$user_uid
Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$user_uid/bus
ExecStart=$release_launcher_script
TimeoutStartSec=45min
CPUQuota=400%
CPUWeight=20
Nice=10
IOSchedulingClass=idle
IOSchedulingPriority=7
EOF_UNIT
mv "$release_tmp_path" "$release_unit_path"

release_timer_tmp_path="$release_timer_path.tmp.$$"
cat >"$release_timer_tmp_path" <<EOF_UNIT
[Unit]
Description=Periodic guarded Amai release

[Timer]
OnBootSec=10min
OnUnitActiveSec=15min
AccuracySec=1min
RandomizedDelaySec=120s
Unit=$release_unit_name

[Install]
WantedBy=timers.target
EOF_UNIT
mv "$release_timer_tmp_path" "$release_timer_path"

if [[ "$(printenv AMAI_STACK_AUTOSTART_SKIP_SYSTEMCTL 2>/dev/null || true)" == "1" ]]; then
  echo "Amai stack autostart unit rendered at $unit_path"
  echo "Amai maintenance autostart unit rendered at $maintenance_unit_path"
  echo "Amai guarded release service rendered at $release_unit_path"
  echo "Amai guarded release timer rendered at $release_timer_path"
  exit 0
fi

ensure_user_systemd_manager() {
  local uid user linger
  uid="$(id -u)"
  user="$(id -un)"
  if ! command -v systemctl >/dev/null 2>&1; then
    echo "Amai automatic background operation requires systemd on this host; no stack/maintenance service was enabled" >&2
    return 1
  fi
  if ! command -v loginctl >/dev/null 2>&1; then
    echo "Amai cannot guarantee unattended boot startup because systemd-logind/loginctl is unavailable" >&2
    return 1
  fi

  linger="$(loginctl show-user "$user" -p Linger --value 2>/dev/null || true)"
  if [[ "$linger" != "yes" ]]; then
    if command -v sudo >/dev/null 2>&1; then
      sudo loginctl enable-linger "$user"
    else
      loginctl enable-linger "$user"
    fi
  fi

  export XDG_RUNTIME_DIR="/run/user/$uid"
  export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
  if systemctl --user show-environment >/dev/null 2>&1; then
    return 0
  fi

  if command -v sudo >/dev/null 2>&1; then
    sudo systemctl start "user@$uid.service" || true
  fi
  for _attempt in $(seq 1 20); do
    if systemctl --user show-environment >/dev/null 2>&1; then
      return 0
    fi
    sleep 1
  done
  echo "Amai enabled user lingering but could not start the user systemd manager; automatic services were not enabled" >&2
  return 1
}

ensure_user_systemd_manager
systemctl --user daemon-reload
systemctl --user enable --now "$unit_name" >/dev/null
systemctl --user enable --now "$maintenance_unit_name" >/dev/null
systemctl --user enable --now "$release_timer_name" >/dev/null
sleep 2

for service in "$unit_name" "$maintenance_unit_name"; do
  if ! systemctl --user is-enabled --quiet "$service"; then
    echo "Amai service is not enabled for unattended startup: $service" >&2
    exit 1
  fi
  if ! systemctl --user is-active --quiet "$service"; then
    echo "Amai service failed to activate: $service" >&2
    journalctl --user -u "$service" -n 80 --no-pager >&2 || true
    exit 1
  fi
  substate="$(systemctl --user show "$service" -p SubState --value)"
  if [[ "$service" == "$unit_name" && "$substate" != "exited" ]]; then
    echo "Amai stack bootstrap did not complete successfully (SubState=$substate)" >&2
    journalctl --user -u "$service" -n 80 --no-pager >&2 || true
    exit 1
  fi
  if [[ "$service" == "$maintenance_unit_name" && "$substate" != "running" ]]; then
    echo "Amai maintenance worker is not running (SubState=$substate)" >&2
    journalctl --user -u "$service" -n 80 --no-pager >&2 || true
    exit 1
  fi
done

if ! systemctl --user is-enabled --quiet "$release_timer_name"; then
  echo "Amai guarded release timer is not enabled for unattended updates: $release_timer_name" >&2
  exit 1
fi
if ! systemctl --user is-active --quiet "$release_timer_name"; then
  echo "Amai guarded release timer is not active: $release_timer_name" >&2
  journalctl --user -u "$release_timer_name" -n 80 --no-pager >&2 || true
  exit 1
fi

echo "Amai unattended stack, maintenance and guarded release timer ready"
echo "Stack unit: $unit_path"
echo "Maintenance unit: $maintenance_unit_path"
echo "Release service: $release_unit_path"
echo "Release timer: $release_timer_path"
echo "User lingering: $(loginctl show-user "$(id -un)" -p Linger --value 2>/dev/null || echo unknown)"

#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
tmp_root="$(mktemp -d)"
trap 'rm -rf "$tmp_root"' EXIT
tmp_home="$tmp_root/home"
unit_dir="$tmp_root/systemd-user"
fake_bin="$tmp_root/fake-bin"
fake_log="$tmp_root/systemd.log"
fake_linger="$tmp_root/linger-enabled"
mkdir -p "$tmp_home" "$unit_dir" "$fake_bin"

HOME="$tmp_home" AMAI_STACK_AUTOSTART_UNIT_DIR="$unit_dir" AMAI_STACK_AUTOSTART_SKIP_SYSTEMCTL=1 "$repo_root/scripts/install_stack_autostart.sh"
stack_unit="$unit_dir/amai-stack.service"
maintenance_unit="$unit_dir/amai-maintenance.service"
test -f "$stack_unit"
test -f "$maintenance_unit"
grep -q 'ExecStart=.*run_stack_service.sh' "$stack_unit"
grep -q '^Restart=on-failure$' "$stack_unit"
grep -q 'ExecStart=.*run_maintenance_service.sh' "$maintenance_unit"
grep -q 'current/amai' "$repo_root/scripts/run_maintenance_service.sh"
grep -q 'amai_exec.sh maintenance serve' "$repo_root/scripts/run_maintenance_service.sh"
grep -q '^Restart=always$' "$maintenance_unit"
grep -q '^CPUQuota=1600%$' "$maintenance_unit"
grep -q '^CPUWeight=50$' "$maintenance_unit"
grep -q '^Nice=5$' "$maintenance_unit"
grep -q '^TimeoutStopSec=7500s$' "$maintenance_unit"
grep -q '^Requires=amai-stack.service$' "$maintenance_unit"
grep -q '^WantedBy=default.target$' "$maintenance_unit"

cat >"$fake_bin/systemctl" <<'FAKE_SYSTEMCTL'
#!/usr/bin/env bash
printf 'systemctl %s\n' "$*" >> "$FAKE_SYSTEMD_LOG"
if [[ "$1" == "--user" && "$2" == "show" ]]; then
  if [[ "$3" == "amai-stack.service" ]]; then echo exited; else echo running; fi
fi
exit 0
FAKE_SYSTEMCTL
cat >"$fake_bin/loginctl" <<'FAKE_LOGINCTL'
#!/usr/bin/env bash
printf 'loginctl %s\n' "$*" >> "$FAKE_SYSTEMD_LOG"
case "$1" in
  show-user)
    if [[ -f "$FAKE_LINGER_STATE" ]]; then echo yes; else echo no; fi
    ;;
  enable-linger)
    touch "$FAKE_LINGER_STATE"
    ;;
esac
FAKE_LOGINCTL
cat >"$fake_bin/sudo" <<'FAKE_SUDO'
#!/usr/bin/env bash
printf 'sudo %s\n' "$*" >> "$FAKE_SYSTEMD_LOG"
exec "$@"
FAKE_SUDO
chmod +x "$fake_bin/systemctl" "$fake_bin/loginctl" "$fake_bin/sudo"

HOME="$tmp_home" PATH="$fake_bin:$PATH" FAKE_SYSTEMD_LOG="$fake_log" FAKE_LINGER_STATE="$fake_linger" AMAI_STACK_AUTOSTART_UNIT_DIR="$unit_dir" "$repo_root/scripts/install_stack_autostart.sh"
grep -q 'sudo loginctl enable-linger' "$fake_log"
grep -q 'systemctl --user enable --now amai-stack.service' "$fake_log"
grep -q 'systemctl --user enable --now amai-maintenance.service' "$fake_log"
test -f "$fake_linger"

if grep -q 'auto_skip_stack_reason' "$repo_root/scripts/install_amai.sh"; then
  echo "installer still contains a silent auto-skip of stack startup" >&2
  exit 1
fi
build_line="$(grep -n 'build --quiet --release --bin amai --bin amai-bootstrap' "$repo_root/scripts/install_amai.sh" | head -n 1 | cut -d: -f1)"
install_line="$(grep -n './target/release/amai-bootstrap install' "$repo_root/scripts/install_amai.sh" | head -n 1 | cut -d: -f1)"
if [[ -z "$build_line" || -z "$install_line" || "$build_line" -ge "$install_line" ]]; then
  echo "installer must build service binaries before enabling systemd units" >&2
  exit 1
fi

grep -q 'amai-maintenance.service' "$repo_root/scripts/amai_release.sh"
grep -q 'filesystem-observer.json' "$repo_root/scripts/amai_release.sh"

echo "proof_stack_autostart: ok"

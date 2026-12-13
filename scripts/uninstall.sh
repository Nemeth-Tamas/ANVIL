#!/usr/bin/env bash
# Remove only the installed ANVIL runtime; preserve source and persistent state.
set -Eeuo pipefail

if [[ "$EUID" -eq 0 ]]; then
    echo "Run just uninstall as your normal user; sudo is used where needed." >&2
    exit 1
fi
sudo -v

load_state() {
    local value
    if ! value="$(sudo systemctl show --property=LoadState --value "$1")"; then
        [[ "$value" == "not-found" ]] || return 1
    fi
    printf '%s\n' "$value"
}

stop_and_disable() {
    local unit="$1" load
    load="$(load_state "$unit")"
    if [[ "$load" != "not-found" ]]; then
        sudo systemctl stop "$unit"
        sudo systemctl disable "$unit"
    fi
}

verify_stopped() {
    local unit="$1" state load
    load="$(load_state "$unit")"
    [[ "$load" != "not-found" ]] || return 0
    state="$(sudo systemctl show --property=ActiveState --value "$unit")"
    case "$state" in
        inactive|failed) ;;
        *) echo "Refusing to remove files: $unit is $state" >&2; exit 1 ;;
    esac
}

echo "==> Stopping ANVIL and disabling automatic startup"
stop_and_disable anvil.service
stop_and_disable anvil-worker.socket

echo "==> Stopping any instantiated M2 workers"
workers="$(sudo systemctl list-units --all --type=service --no-legend --no-pager --plain 'anvil-worker@*.service')"
while read -r unit _; do
    [[ -n "$unit" ]] || continue
    sudo systemctl stop "$unit"
    verify_stopped "$unit"
done <<< "$workers"
verify_stopped anvil.service
verify_stopped anvil-worker.socket

echo "==> Removing installed ANVIL runtime and service configuration"
sudo rm -f -- /etc/systemd/system/anvil.service \
    /etc/systemd/system/anvil-worker.socket \
    /etc/systemd/system/anvil-worker@.service \
    /etc/tmpfiles.d/anvil-worker.conf
sudo systemctl daemon-reload
sudo rm -f -- /run/anvil-worker.sock /run/anvil-worker.lock
sudo rm -rf --one-file-system -- /opt/anvil

echo "ANVIL runtime uninstalled."
echo "Preserved: repository, /var/lib/anvil, /etc/anvil, service accounts and packages."
echo "Boot, SSH, networking and unrelated services are untouched."
echo "To reinstall later, review project status and run just buildinstall."

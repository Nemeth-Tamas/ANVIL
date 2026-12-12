#!/usr/bin/env bash
# Read-only Nimbus preflight for a staged, fully headless OS migration.
# No sudo, network calls, secrets, or configuration changes are performed.
set -u
export LC_ALL=C

section() { printf '\n=== %s ===\n' "$1"; }
run_if_available() {
  local cmd="$1"; shift
  if command -v "$cmd" >/dev/null 2>&1; then
    "$cmd" "$@" 2>&1 || true
  else
    printf '%s: unavailable\n' "$cmd"
  fi
}

section 'Host and kernel'
if [[ -r /etc/os-release ]]; then grep -E '^(PRETTY_NAME|ID|VERSION_ID)=' /etc/os-release || true; fi
uname -srmo

section 'CPU and memory'
if command -v lscpu >/dev/null 2>&1; then
  lscpu | grep -E '^(Architecture|CPU\(s\)|On-line CPU\(s\) list|Model name|Thread\(s\) per core|Core\(s\) per socket|Socket\(s\)|Virtualization):' || true
fi
free -h 2>&1 || true
grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo 2>/dev/null || true

section 'Block devices and identifiers (no serial numbers)'
if command -v lsblk >/dev/null 2>&1; then
  lsblk -e 7 -o NAME,TYPE,SIZE,FSTYPE,UUID,PARTUUID,FSAVAIL,FSUSE%,MOUNTPOINTS 2>&1 || true
fi

section 'Mounts and filesystem capacity'
for p in / /boot /efi /home /var /tmp; do
  if [[ -e "$p" ]]; then
    findmnt -T "$p" -n -o TARGET,SOURCE,FSTYPE,OPTIONS 2>&1 || true
    df -hT "$p" 2>&1 | tail -n 1 || true
  fi
done

section 'Btrfs subvolumes and usage'
if command -v findmnt >/dev/null 2>&1 && [[ "$(findmnt -n -o FSTYPE / 2>/dev/null || true)" == btrfs ]]; then
  run_if_available btrfs subvolume list -t /
  run_if_available btrfs filesystem usage -h /
else
  printf 'Root filesystem is not reported as Btrfs.\n'
fi

section 'UEFI and bootloader'
if [[ -d /sys/firmware/efi ]]; then printf 'Firmware mode: UEFI\n'; else printf 'Firmware mode: legacy/unknown\n'; fi
run_if_available bootctl status --no-pager
run_if_available bootctl list --no-pager
run_if_available efibootmgr -v

section 'Network (review addresses before sharing)'
if command -v ip >/dev/null 2>&1; then
  printf 'interfaces: '
  ip -o link show | awk -F': ' '{print $2}' | sed 's/@.*//' | paste -sd ' ' -
  ip -brief address 2>&1 || true
else
  printf 'ip: unavailable\n'
fi
run_if_available ip route

section 'SSH and remote-management readiness'
if command -v systemctl >/dev/null 2>&1 && [[ -d /run/systemd/system ]]; then
  for unit in sshd.service NetworkManager.service systemd-networkd.service systemd-resolved.service sddm.service display-manager.service sunshine.service; do
    printf '%-32s active=' "$unit"
    systemctl is-active "$unit" 2>/dev/null || true
    printf '%-32s enabled=' ''
    systemctl is-enabled "$unit" 2>/dev/null || true
  done
  printf 'default target: '
  systemctl get-default 2>/dev/null || true
else
  printf 'systemd system manager unavailable\n'
fi
run_if_available ss -lnt

section 'Installed desktop-related package names (if pacman is available)'
if command -v pacman >/dev/null 2>&1; then
  printf 'Installed package count: '
  pacman -Qq 2>/dev/null | wc -l || true
  pacman -Qq 2>/dev/null | grep -Ei '^(plasma|kde|sddm|xorg|wayland|kwin|sunshine|pipewire|wireplumber|bluez|blueman)' | sort || true
else
  printf 'pacman: unavailable\n'
fi

section 'Cgroup capability'
if [[ -r /sys/fs/cgroup/cgroup.controllers ]]; then
  printf 'cgroup v2 controllers: '
  cat /sys/fs/cgroup/cgroup.controllers
else
  printf 'cgroup v2 controllers not detected\n'
fi

printf '\nPreflight complete. Read-only: no packages, services, network, boot entries, or files were changed.\n'
printf 'Review output before sharing; do not commit this report to Git.\n'

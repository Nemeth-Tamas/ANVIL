#!/usr/bin/env bash
# Read-only baseline; no sudo, network calls, secrets, or config changes.
set -u
export LC_ALL=C
section() { printf '\n=== %s ===\n' "$1"; }
section 'OS and kernel'
if [[ -r /etc/os-release ]]; then grep -E '^(PRETTY_NAME|ID|VERSION_ID)=' /etc/os-release || true; fi
uname -srmo
section 'CPU'
if command -v lscpu >/dev/null; then lscpu | grep -E '^(Architecture|CPU\(s\)|On-line CPU\(s\) list|Model name|Thread\(s\) per core|Core\(s\) per socket|Socket\(s\)|Virtualization):' || true; fi
section 'Memory and swap'
free -h || true
if [[ -r /proc/meminfo ]]; then grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo || true; fi
if command -v swapon >/dev/null; then swapon --show=TYPE,SIZE,USED,PRIO || true; fi
section 'Disk topology (no serials or UUIDs)'
if command -v lsblk >/dev/null; then lsblk -o NAME,TYPE,SIZE,FSTYPE,MOUNTPOINTS || true; fi
section 'Filesystem capacity'
for p in / /home /var /tmp; do if [[ -d "$p" ]]; then df -hT "$p" | tail -n 1; fi; done
if command -v findmnt >/dev/null; then findmnt -n -o FSTYPE,TARGET / || true; fi
section 'Cgroup capability'
if [[ -f /sys/fs/cgroup/cgroup.controllers ]]; then printf 'cgroup v2 controllers: '; cat /sys/fs/cgroup/cgroup.controllers; else printf 'cgroup v2 controllers not detected\n'; fi
section 'System services (running names only)'
if command -v systemctl >/dev/null && [[ -d /run/systemd/system ]]; then systemctl list-units --type=service --state=running --no-legend --no-pager | awk '{print $1}' || true; systemctl get-default || true; else printf 'systemd system manager unavailable\n'; fi
section 'Top memory consumers (process names only)'
ps -eo comm,rss,%mem --sort=-rss | head -n 16 || true
section 'Selected tool availability'
for tool in git rustc cargo docker podman wimlib-imagex xorriso systemd-run; do if command -v "$tool" >/dev/null; then printf '%s: available\n' "$tool"; else printf '%s: missing\n' "$tool"; fi; done
printf '\nInventory complete. Review output before sharing; do not commit it.\n'

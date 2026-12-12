# Validation evidence

| Date | Milestone | Test / environment | Result |
|---|---|---|---|
| 2026-12-12 | M0 | `bash -n scripts/inventory.sh`, development container | PASS (syntax only) |
| 2026-12-12 | M0 | `bash scripts/inventory.sh`, development container | PASS (script smoke only; not Nimbus) |
| 2026-12-12 | M0 | `bash -n scripts/headless-preflight.sh`, development container | PASS (syntax only) |
| 2026-12-12 | M0 | `bash scripts/headless-preflight.sh`, development container | PASS (smoke only; host-specific commands correctly reported unavailable) |
| 2026-12-12 | M0 | Nimbus read-only preflight over SSH | PASS: CPU/RAM, disk, ESP, filesystem, UEFI/systemd-boot, services and network inventory collected |
| 2026-12-12 | M0 | Independent SSH reachability | PASS: user ran the inventory from an active SSH session; current management path is Wi-Fi/DHCP |
| 2026-12-12 | M0 | Privileged Btrfs subvolume enumeration | PASS: `@`, `@home`, `@snapshots`, and nested `var/lib/portables`, `var/lib/machines` identified |
| 2026-12-12 | M0 | GitHub Actions bootstrap checks | PASS on initial repository seed; later docs-only commits pending their CI runs |
| 2026-12-12 | M0 | NetworkManager Wi-Fi profile inspection | PASS: autoconnect enabled, unrestricted permissions, root-owned mode-600 system connection file; secret not displayed |
| 2026-12-12 | M0 | Review fstab, Btrfs subvolumes, loader.conf and boot entries | PASS: existing root/home/snapshots mounts and systemd-boot entries inspected |
| Pending | M0 | Verify Wi-Fi chipset/driver/firmware, boot artifacts, SSH/user settings and DHCP reservation | NOT RUN |
| Pending | H0 | Staged headless root build, boot, SSH, reboot, and rollback tests on Nimbus | NOT RUN |

Do not record sensitive host output here. Record only sanitized measurements and concise test results. Never commit network credentials, MAC addresses, IP configuration, UUIDs/PARTUUIDs, SSH keys, or machine-specific reports.

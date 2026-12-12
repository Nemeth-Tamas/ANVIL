# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — Nimbus baseline and headless recovery plan**.
- Repository: `Nemeth-Tamas/ANVIL`, default branch `master`. Agent instructions and handover docs are in place; no application code or services yet.
- Bootstrap CI passed on the initial repository seed. Later documentation-only changes are subject to their own CI runs.
- **Live M0 inventory received.** Nimbus is Arch Linux on an Intel i7-11700 (8 cores / 16 threads), 8 GB RAM, 3.8 GiB zram swap, one 111.8 GiB SSD. Current memory available at inspection: about 6.4 GiB.
- Disk: GPT-style layout as reported by `lsblk`: 1 GiB FAT32 ESP mounted at `/boot` (about 923 MiB free), plus a 110.8 GiB Btrfs partition (about 99.9 GiB free). Current root is Btrfs subvolume `@`; `@home` and `@snapshots` are separate subvolumes. The list also shows `var/lib/portables` and `var/lib/machines` nested under `@`; no child snapshot subvolumes were listed.
- Boot: UEFI, systemd-boot 262.2, current entry `arch.conf`; Secure Boot disabled. Boot counting and one-shot entry features are available. `efibootmgr` is not installed, but systemd-boot reports the firmware entries.
- Network: current SSH access works. Management connectivity is currently over Wi-Fi interface `wlo1` using DHCP; Ethernet interface `eno2` has no carrier. The active `Nemeth_home_5G` profile has autoconnect enabled, unrestricted permissions (`--`), and a root-owned mode-600 file under `/etc/NetworkManager/system-connections`, confirming a system-level profile. Its secret was not displayed. Wi-Fi hardware is confirmed as Intel AX201 (PCI 8086:43f0), using `iwlwifi`; `linux-firmware-intel` is installed on the current host. User confirms a DHCP reservation for Nimbus. The clean root must include the matching driver/firmware and wireless supplicant.
- Services: `sshd` and NetworkManager are active/enabled. Current system still boots to `graphical.target`; SDDM is active. The inventory found a large desktop stack (about 1,031 installed packages), confirming that a clean root is preferable to package-by-package removal.
- Target: a genuinely headless Arch base. Do not remove the current GUI or alter boot/network configuration yet.
- Provisional strategy: stage a minimal root in a new Btrfs subvolume, reuse the existing `@home` and `@snapshots` mounts, securely copy the system Wi-Fi profile and SSH access, and stage a separate kernel/initramfs and systemd-boot entry. Keep `arch.conf` as default and use a one-shot test boot only after network and rollback checks. AX201/iwlwifi and Intel firmware are identified, and the DHCP reservation is user-confirmed. Boot artifact listing and effective SSH settings still need a corrected privileged inspection: the prior zsh glob did not expand because `/boot` is root-only, and the filtered `sshd -T` command returned no lines.
- No host configuration has been changed. The inventory script was read-only.

## Next action

Run the corrected read-only checks in `docs/HEADLESS_REINSTALL.md` for `/boot` artifacts, `bootctl list`, effective SSH configuration, and the installed Wi-Fi supplicant. Do not run `pacstrap`, create subvolumes, edit boot files, uninstall packages, or reboot yet.

## Acceptance pending

M0 requires final confirmation of boot artifacts, SSH effective settings, wireless supplicant, and a credible rollback path. Btrfs layout, fstab, systemd-boot entries, ESP free space, and the system-level Wi-Fi profile have now been inspected. H0 remains blocked until the remaining checks are complete.

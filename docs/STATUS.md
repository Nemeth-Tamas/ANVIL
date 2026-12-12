# Current project state

Updated: 2026-12-12

- Active milestone: **H0 — staged headless Arch installation** (M0 inventory substantially complete; final boot/SSH checks and recovery gate remain open).
- Repository: `Nemeth-Tamas/ANVIL`, default branch `master`. Agent instructions and handover docs are in place; no application code or services yet.
- Bootstrap CI passed on the initial repository seed. Later documentation-only changes are subject to their own CI runs.
- **Live M0 inventory received.** Nimbus is Arch Linux on an Intel i7-11700 (8 cores / 16 threads), 8 GB RAM, 3.8 GiB zram swap, one 111.8 GiB SSD. Current memory available at inspection: about 6.4 GiB.
- Disk: GPT-style layout as reported by `lsblk`: 1 GiB FAT32 ESP mounted at `/boot` (about 923 MiB free), plus a 110.8 GiB Btrfs partition (about 99.9 GiB free). Current root is Btrfs subvolume `@`; `@home` and `@snapshots` are separate subvolumes. The list also shows `var/lib/portables` and `var/lib/machines` nested under `@`; no child snapshot subvolumes were listed.
- Boot: UEFI, systemd-boot 262.2, current entry `arch.conf`; Secure Boot disabled. Boot counting and one-shot entry features are available. `efibootmgr` is not installed, but systemd-boot reports the firmware entries.
- Network: current SSH access works. Management connectivity is currently over Wi-Fi interface `wlo1` using DHCP; Ethernet interface `eno2` has no carrier. The active `Nemeth_home_5G` profile has autoconnect enabled, unrestricted permissions (`--`), and a root-owned mode-600 file under `/etc/NetworkManager/system-connections`, confirming a system-level profile. Its secret was not displayed. Wi-Fi hardware is confirmed as Intel AX201 (PCI 8086:43f0), using `iwlwifi`; `linux-firmware-intel` is installed on the current host. User confirms a DHCP reservation for Nimbus. The clean root must include the matching driver/firmware and wireless supplicant.
- Services: `sshd` and NetworkManager are active/enabled. Current system still boots to `graphical.target`; SDDM is active. The inventory found a large desktop stack (about 1,031 installed packages), confirming that a clean root is preferable to package-by-package removal.
- Target: a genuinely headless Arch base. Do not remove the current GUI or alter boot/network configuration yet.
- Provisional strategy: stage a minimal root in a new Btrfs subvolume, reuse the existing `@home` and `@snapshots` mounts, securely copy the system Wi-Fi profile and SSH access, and stage a separate kernel/initramfs and systemd-boot entry. Keep `arch.conf` as default and use a one-shot test boot only after network and rollback checks. AX201/iwlwifi and Intel firmware are identified, and the DHCP reservation is user-confirmed. Boot artifact listing and effective SSH settings still need a corrected privileged inspection: the prior zsh glob did not expand because `/boot` is root-only, and the filtered `sshd -T` command returned no lines.
- Host staging changes: created Btrfs subvolume `@anvil-headless` at `/mnt/anvil` (ID 261); existing `@home` and `@snapshots` were previously verified mounted there. Installed host-side `arch-install-scripts`, then ran `pacstrap -K` for the minimal package set. The transcript shows all 181 packages installed and both standard/LTS initramfs images generated successfully. Mirror timeout messages for two packages were followed by successful integrity checks; remaining warnings concern missing vconsole configuration and locale not yet generated. User subsequently verified all three mountpoints individually: `/mnt/anvil` is Btrfs subvolume ID 261 (`@anvil-headless`), `/mnt/anvil/home` is subvolume ID 257 (`@home`), and `/mnt/anvil/.snapshots` is subvolume ID 258 (`@snapshots`). Target package database also confirms all requested core packages. ESP/boot files remain untouched and no reboot performed.

## Next action

Next: preview `genfstab -U /mnt/anvil` and inspect the staged root's `/boot` contents and existing fstab state. Once reviewed, write the generated fstab. Then configure timezone, locale, hostname, user/password, NetworkManager Wi-Fi profile and SSH access. Keep the ESP unmounted until the dedicated boot-artifact layout is prepared.

## Acceptance pending

M0 evidence: Btrfs layout, fstab, systemd-boot entries, ESP capacity, system-level Wi-Fi profile, Intel AX201/iwlwifi firmware and DHCP reservation verified. Still pending: corrected boot artifact and SSH effective-settings inspection, installed supplicant check, and explicit physical/automatic recovery plan before any reboot.

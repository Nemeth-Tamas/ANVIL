# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — Nimbus baseline and headless recovery plan**.
- Repository: `Nemeth-Tamas/ANVIL`, default branch `master`. Agent instructions and handover docs are in place; no application code or services yet.
- Bootstrap CI passed on the initial repository seed. Later documentation-only changes are subject to their own CI runs.
- **Live M0 inventory received.** Nimbus is Arch Linux on an Intel i7-11700 (8 cores / 16 threads), 8 GB RAM, 3.8 GiB zram swap, one 111.8 GiB SSD. Current memory available at inspection: about 6.4 GiB.
- Disk: GPT-style layout as reported by `lsblk`: 1 GiB FAT32 ESP mounted at `/boot` (about 923 MiB free), plus a 110.8 GiB Btrfs partition (about 99.9 GiB free). Current root is Btrfs subvolume `@`; `@home` is mounted separately. Full subvolume list and snapshot layout still need root privileges to verify.
- Boot: UEFI, systemd-boot 262.2, current entry `arch.conf`; Secure Boot disabled. Boot counting and one-shot entry features are available. `efibootmgr` is not installed, but systemd-boot reports the firmware entries.
- Network: current SSH access works. Management connectivity is currently over Wi-Fi interface `wlo1` using DHCP; Ethernet interface `eno2` has no carrier. This is a **cutover blocker until a system-level, autoconnecting Wi-Fi profile is verified in the staged root, or wired Ethernet is made available**.
- Services: `sshd` and NetworkManager are active/enabled. Current system still boots to `graphical.target`; SDDM is active. The inventory found a large desktop stack (about 1,031 installed packages), confirming that a clean root is preferable to package-by-package removal.
- Target: a genuinely headless Arch base. Do not remove the current GUI or alter boot/network configuration yet.
- Provisional strategy: stage a minimal root in a new Btrfs subvolume, copy/stage a separate kernel/initramfs and systemd-boot entry on the existing ESP, then test via one-shot boot while retaining the current root and default boot entry. Feasibility still depends on privileged subvolume/mount inspection and reliable network/recovery validation.
- No host configuration has been changed. The inventory script was read-only.

## Next action

Run the read-only inspection commands in `docs/HEADLESS_REINSTALL.md` to verify Btrfs subvolumes, fstab, boot entries, and the Wi-Fi connection profile without exposing its password. Do not run `pacstrap`, create subvolumes, edit boot files, uninstall packages, or reboot.

## Acceptance pending

M0 requires verified root/snapshot subvolumes, fstab and boot-entry contents, ESP free space, a system-level network profile or wired recovery path, SSH authentication continuity, and a credible rollback path. H0 (staged clean headless root) remains blocked until then.

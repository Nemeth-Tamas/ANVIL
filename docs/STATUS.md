# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — inventory and recovery gate**; H0 staged root is ready for isolated EFI preparation. First boot is not yet approved.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. New agents: read `AGENTS.md`, this file, roadmap and architecture first.
- Hardware: Intel i7-11700 (8C/16T), 8 GB RAM, 3.8 GiB zram, 111.8 GB SSD. Existing OS is Arch; UEFI + systemd-boot; 1 GiB ESP.
- Staged root: Btrfs subvolume `@anvil-headless` (ID 261), mounted at `/mnt/anvil`; shared `@home` and `@snapshots` mounted at `/mnt/anvil/home` and `/mnt/anvil/.snapshots`. Existing root/ESP remain intact.
- Base OS: minimal Arch with `base`, `linux`, `linux-lts`, `linux-firmware-intel`, `intel-ucode`, NetworkManager, wpa_supplicant, OpenSSH, sudo, zsh and diagnostics. Fstab, Budapest timezone, en_US.UTF-8 locale, hostname `nimbus` configured.
- Btrfs root driver: **built into both kernels**, verified via `modules.builtin` for `6.18.67-1-lts` and `7.3.8-arch1-1`. No `btrfs` module injection or initramfs rebuild required.
- Default target: `multi-user.target`. `systemd-timesyncd.service`, `NetworkManager.service`, and `sshd.service` enabled in staged root.
- Network: Intel AX201 / iwlwifi. System-level `Nemeth_home_5G` profile copied byte-for-byte, root:root mode 600; DHCP/autoconnect confirmed; user confirms DHCP reservation. Live first-boot association/DNS still untested.
- Account: `notmikee` UID/GID 1000, supplementary `wheel` 998, `render` 987, `video` 983; shared home remains 1000:1000 mode 700. Password status `P`. Sudo configured and validated.
- SSH: port 22, existing RSA host identity preserved and fingerprint matched; password auth yes, pubkey auth no, root login no, PAM yes, MaxAuthTries 20. Staged `sshd -t` and effective settings verified.
- ESP: current existing system mounts ESP at `/boot`; existing loader default is `arch.conf`, existing `arch.conf` and `arch-lts.conf` must remain untouched. Planned ANVIL artifacts under ESP `/anvil/`; new root will mount ESP at `/efi` and bind `/efi/anvil` to `/boot`. No ESP files have been changed yet.
- Recovery: systemd-boot supports one-shot selection. Keep persistent default `arch.conf`; use one-shot `anvil.conf` for first boot only after confirming physical power-cycle/recovery access. If SSH/Wi-Fi fails, next boot should return to old default.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git.

## Next actions

1. Re-audit live ESP mount, `bootctl status/list`, current loader default and old entries; confirm capacity and source kernel/initramfs artifacts.
2. Copy standard and LTS ANVIL kernel/initramfs plus Intel microcode into ESP `/anvil/`; create separate `anvil.conf` and `anvil-lts.conf`. Do not modify existing entries or loader.conf.
3. Add ESP `/efi` and bind `/efi/anvil` → `/boot` entries to staged `/etc/fstab`; mount/test this layout in the staging root.
4. Verify `bootctl list` sees both entries and persistent default remains `arch.conf`; validate boot entry root UUID/subvolume and artifact hashes.
5. Confirm physical power-cycle access and then set a one-shot ANVIL boot. Do not change persistent default or reboot without explicit user go-ahead.
6. After first boot, independently verify DHCP reservation, SSH, root subvolume, kernel, DNS, clock, and a return boot to old Arch.

## Acceptance pending

M0/H0 first-boot acceptance remains pending until ANVIL boots, SSH is independently verified, and rollback to the old Arch entry is demonstrated.

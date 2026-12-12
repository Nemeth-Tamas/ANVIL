# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — inventory and recovery gate**; H0 staged root and isolated EFI deployment are complete. First boot is not yet approved.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. New agents: read `AGENTS.md`, this file, roadmap and architecture first.
- Hardware: Intel i7-11700 (8C/16T), 8 GB RAM, 3.8 GiB zram, 111.8 GB SSD. Existing OS is Arch; UEFI + systemd-boot 262.2; 1 GiB ESP.
- Staged root: Btrfs subvolume `@anvil-headless` (ID 261), mounted at `/mnt/anvil`; shared `@home` and `@snapshots` mounted at `/mnt/anvil/home` and `/mnt/anvil/.snapshots`. Existing root remains intact.
- Base OS: minimal Arch with `base`, `linux`, `linux-lts`, `linux-firmware-intel`, `intel-ucode`, NetworkManager, wpa_supplicant, OpenSSH, sudo, zsh and diagnostics. Fstab, Budapest timezone, en_US.UTF-8 locale, hostname `nimbus` configured.
- Btrfs root driver: built into both kernels (`6.18.67-1-lts`, `7.3.8-arch1-1`). AHCI, libata and sd_mod also built into both kernels. No Btrfs module injection or initramfs rebuild required.
- Default target: `multi-user.target`. `systemd-timesyncd.service`, `NetworkManager.service`, and `sshd.service` enabled in staged root.
- Network: Intel AX201 / iwlwifi. System-level `Nemeth_home_5G` profile copied byte-for-byte, root:root mode 600; DHCP/autoconnect confirmed; user confirms DHCP reservation. Live first-boot association/DNS still untested.
- Account: `notmikee` UID/GID 1000, supplementary `wheel` 998, `render` 987, `video` 983; shared home remains 1000:1000 mode 700. Password status `P`. Sudo configured and validated.
- SSH: port 22, existing RSA host identity preserved and fingerprint matched; password auth yes, pubkey auth no, root login no, PAM yes, MaxAuthTries 20. Staged `sshd -t` and effective settings verified.
- EFI: copied standard/LTS kernels, both initramfs images and Intel microcode to ESP `/anvil/`; created `anvil.conf` and `anvil-lts.conf`. `bootctl list` sees both entries. Existing `arch.conf`, `arch-lts.conf`, and `loader.conf` hashes were unchanged; persistent default remains `arch.conf`.
- New-root fstab now mounts ESP at `/efi` and bind-mounts `/efi/anvil` at `/boot`. Both mounts were exercised under `/mnt/anvil`; kernel/initramfs files are visible through the bind mount. ESP currently reports 825 MiB free.
- Recovery: one-shot systemd-boot selection is supported. Keep persistent default `arch.conf`; do not set one-shot or reboot until user confirms physical access/power-cycle recovery and explicitly approves.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git.

## Next actions

1. Run final read-only validation of staged fstab, mount dependencies, EFI artifacts and boot-entry options; do not change the existing default.
2. Confirm physical power-cycle access (or keyboard/monitor access) if Wi-Fi/SSH does not come up.
3. With explicit user approval, run `bootctl set-oneshot anvil.conf`, verify `bootctl status`, then reboot. The persistent default must remain `arch.conf`.
4. After first boot, independently verify DHCP reservation, SSH, root subvolume, kernel, DNS, clock, and a return boot to old Arch.

## Acceptance pending

M0/H0 first-boot acceptance remains pending until ANVIL boots, SSH is independently verified, and rollback to the old Arch entry is demonstrated.

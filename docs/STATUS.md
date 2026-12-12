# Current project state

Updated: 2026-12-12

- Active milestone: **M1 — minimal application foundation**. M0/H0 are CLOSED: headless Arch is the permanent Nimbus OS, the ANVIL boot entry is the persistent default, the old Arch root and legacy boot artifacts have been removed, and the post-cleanup host state was confirmed by the completed cleanup transcript.
- Repository: Nemeth-Tamas/ANVIL; default branch master. New agents: read AGENTS.md, this file, roadmap and architecture first.
- Hardware: Intel i7-11700 (8C/16T), 8 GB RAM, 111.8 GB SSD. UEFI + systemd-boot 262.2; 1 GiB ESP.
- Active root: Btrfs subvolume @anvil-headless; Arch Linux, hostname nimbus, kernel 7.3.8-arch1-1. The former @ root and nested system subvolumes were deleted after successful reboot validation.
- Preserved storage: shared @home and @snapshots remain. Do not delete or recreate either. ESP is mounted at /efi; ANVIL's isolated ESP directory /anvil is bind-mounted at /boot.
- Boot: systemd-boot persistent default is anvil.conf (verified by bootctl status, title ANVIL - Nimbus Headless Arch). Legacy arch.conf, arch-lts.conf, and old root-level kernel/initramfs/microcode artifacts were removed. ANVIL standard and LTS entries/artifacts remain under /anvil/.
- Base OS: minimal headless Arch, multi-user.target; no failed systemd units in the post-reboot report. Last measured idle memory: 493 MiB used / 7.0 GiB available.
- Swap: 4 GiB zram, zstd, priority 100; active after reboot, 0 used at measurement.
- Network: Intel AX201 / iwlwifi. Wi-Fi connected through NetworkManager; DHCP reservation is configured. SSH independently verified from Windows; sshd active on port 22. NTP active and synchronized; DNS assigned by NetworkManager.
- Account: notmikee UID/GID 1000, groups wheel, render, video; shared home reused unchanged.
- Shell: Zsh retained. Installed fzf, zoxide, starship, zsh-autosuggestions, zsh-syntax-highlighting, zsh-completions, bat, eza, and btop. Interactive checks for autosuggestions, syntax highlighting and completion passed. Existing shared .zshrc preserved.
- M0/H0 cleanup: user-approved deletion of old nested subvolumes and old root completed; legacy EFI entries and old root-level boot artifacts removed. Shared @home and @snapshots were preserved. No old-Arch rollback path remains.
- M1 implementation: Rust/Axum service, public liveness endpoint, Argon2id login, signed session cookie, SQLite v1 migration, React/TypeScript static shell, systemd template and CI checks are now in the repository. CI and Nimbus deployment validation are tracked separately in docs/VALIDATION.md; the service has **not** been installed or run on Nimbus.
- Security: never commit Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys, host keys, customer data, or machine-specific reports. Application secrets are provisioned out of band.

## Next action

Review the first M1 CI run and commit the generated Rust/npm lockfiles. Then run the documented build and local smoke tests; only after those pass should we plan a controlled Nimbus deployment. Keep the listener loopback-only until a TLS reverse proxy and trusted-LAN/WireGuard allowlist are independently configured.

## Acceptance

- **M0: PASS / CLOSED.** ANVIL booted through the staged entry, independently accepted SSH, survived an ordinary reboot as the persistent default, and passed mount/network/NTP/service/zram checks. Zsh tooling and interactive plugins were restored and verified. User waived rollback to the old Arch installation.
- **H0: PASS / CLOSED.** Headless host migration and user-approved removal of the old Arch root/legacy boot artifacts completed. Shared home and snapshots preserved.
- **M1: ACTIVE.** Initial application vertical slice is committed; automated build/test evidence and real-host validation remain outstanding.

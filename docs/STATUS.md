# Current project state

Updated: 2026-12-13

- Active milestone: **M2 — shared job coordinator (ACTIVE)**. M0/H0/M1 are CLOSED. M1 installer is now confirmed working on Nimbus.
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
- M1 application foundation: one Rust/Axum binary; public liveness endpoint; Argon2id password verification; HMAC-signed HttpOnly/SameSite session; login throttling; SQLite v1 transactional migration; React/TypeScript static UI; systemd service template; locked Cargo/npm dependencies. Latest Application checks run #9 passed Justfile parsing/dry-run shell syntax, formatting, Clippy, Rust tests, release build, npm ci, npm audit (high threshold), and frontend build.
- Deployment recipe 58823382: Application checks #12 and Bootstrap checks #112 passed.
- Nimbus deployment (2026-12-13, user transcript): existing credentials preserved without prompt, service enabled and active, health returned ok (0.1.0), IPv4 wildcard listener confirmed in startup log. Service memory 10.4 MiB and 17 tasks at startup, 512 MiB/64-task ceilings. Remote browser reachability and effective IP filter have not been independently tested.
- Security: never commit Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys, host keys, customer data, or machine-specific reports. Application secrets are provisioned out of band.

- M2 implementation: internal synthetic-only job store, FIFO claim, database-enforced single running lease, cancellation intent, fenced completion and explicit post-cleanup interruption. Unit tests added for concurrent claim, cancellation, recovery and migration. No actual job execution yet.

## Next action

M2 slice 1 adds durable SQLite queue and exclusive lease primitives (migration v2). CI pending. No worker or API is enabled. Next: implement a fail-closed worker supervisor, enforce real memory/process and workspace disk bounds, and wire recovery/cancellation only after worker termination and cleanup are verifiable. Do not deploy customer workloads. No host action required for this slice.

## Acceptance

- **M0: PASS / CLOSED.** ANVIL booted through the staged entry, independently accepted SSH, survived an ordinary reboot as the persistent default, and passed mount/network/NTP/service/zram checks. Zsh tooling and interactive plugins were restored and verified. User waived rollback to the old Arch installation.
- **H0: PASS / CLOSED.** Headless host migration and user-approved removal of the old Arch root/legacy boot artifacts completed. Shared home and snapshots preserved.
- **M1: PASS / CLOSED.** Rust formatting, Clippy, unit tests, release build, npm dependency audit at high severity, and React/TypeScript production build all passed in GitHub Actions. Cargo.lock and web/package-lock.json are committed. The static route, health endpoint, authentication boundary and SQLite migration have automated tests. The initial Nimbus deployment and authenticated UI were confirmed by the user; direct-LAN binding and local health now confirmed; remote browser access still unverified.

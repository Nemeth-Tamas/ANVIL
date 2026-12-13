# Current project state

Updated: 2026-12-13

- Active milestone: **M2 — shared job coordinator (PAUSED)**. M0/H0/M1 are CLOSED. M1 installer is now confirmed working on Nimbus.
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

- M2 implementation: synthetic-only durable queue, migrations v2/v3, exclusive FIFO lease, admission, independent socket-activated worker with kernel limits, fenced cancellation/recovery, authenticated API/SSE, and browser dashboard. New worker starts only after verifying its cgroup and private tmpfs; no customer inputs or arbitrary commands. Application checks #15 passed formatting, Clippy, Rust tests and release build; actual systemd worker isolation failed with worker start dependency errors. Frontend steps were skipped. M2 is not accepted.

## Next action

The operator is repurposing Nimbus for a telecommunications appliance. ANVIL development is paused; retain the repository and all work. Run `cd ~/src/ANVIL && git pull --ff-only origin master && just uninstall` on Nimbus. This removes the runtime, stops and disables the app and worker socket, and preserves state, credentials, accounts, checkout, packages and OS/network/boot configuration. Real-host uninstall is not yet verified.

On resumption, re-establish a suitable host, investigate the failed M2 systemd isolation integration in Application checks #15, and complete the remaining CI/real-host acceptance gates before deployment or M3. Do not assume Nimbus is still allocated to ANVIL.

## Acceptance

- **M0: PASS / CLOSED.** ANVIL booted through the staged entry, independently accepted SSH, survived an ordinary reboot as the persistent default, and passed mount/network/NTP/service/zram checks. Zsh tooling and interactive plugins were restored and verified. User waived rollback to the old Arch installation.
- **H0: PASS / CLOSED.** Headless host migration and user-approved removal of the old Arch root/legacy boot artifacts completed. Shared home and snapshots preserved.
- **M1: PASS / CLOSED.** Rust formatting, Clippy, unit tests, release build, npm dependency audit at high severity, and React/TypeScript production build all passed in GitHub Actions. Cargo.lock and web/package-lock.json are committed. The static route, health endpoint, authentication boundary and SQLite migration have automated tests. The initial Nimbus deployment and authenticated UI were confirmed by the user; direct-LAN binding and local health now confirmed; remote browser access still unverified.

- **M2: PAUSED / NOT ACCEPTED.** Runnable synthetic coordinator implemented; actual systemd isolation CI failed and real Nimbus execution remains unverified. M3+ customer workloads require disk-backed bounded workspaces and encrypted transport; the 64 MiB tmpfs is intentionally synthetic-only.

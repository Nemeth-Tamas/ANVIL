# Current project state

Updated: 2026-12-12

- Active milestone: **M2 — shared job coordinator** is next; M0, H0 and M1 are CLOSED at their defined milestone gates. M1's application foundation is implemented and CI-validated. The first Nimbus deployment and authenticated UI are confirmed; remaining direct-LAN validation is tracked under M11.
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
- M1/deployment commit sequence: initial application foundation, follow-up formatting/auth fixes, Vite security update, lockfile commit, direct-LAN deployment recipe and corrected Just working-directory handling. Current deployment commit: see latest master commit; the first Nimbus buildinstall attempt exposed a credential-file permission check and a health-check race, now corrected in the deployment recipe.
- Nimbus deployment: user ran `just buildinstall`; npm audit and frontend/Rust release builds passed, and the installer reached service restart. The immediate one-shot `/health` check failed to connect, so service startup/direct-LAN access is not yet validated. The old recipe output still showed `First installation:` and the immediate unsuppressed curl error. This proves the process was executing the recipe loaded before the pull, not the updated one. Just parses a justfile before running its recipe; pulling a new justfile during that recipe does not hot-reload the already-running process. The current recipe now detects a changed justfile and re-executes Just, then uses a privileged credentials-file check, preserves valid existing credentials, retries health readiness, and prints service status/journal logs on failure. The new credential and health-diagnostic paths have not yet been exercised on Nimbus.
- Security: never commit Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys, host keys, customer data, or machine-specific reports. Application secrets are provisioned out of band.

## Next action

Run `just buildinstall` once more from `~/src/ANVIL`. The current checkout is already at the recipe-fix commit; the next invocation will use the corrected recipe, preserve `/etc/anvil/anvil.env` if it exists, and produce the service/journal diagnostics if ANVIL still fails to start. Future invocations that pull a changed justfile will automatically re-execute the updated recipe.

## Acceptance

- **M0: PASS / CLOSED.** ANVIL booted through the staged entry, independently accepted SSH, survived an ordinary reboot as the persistent default, and passed mount/network/NTP/service/zram checks. Zsh tooling and interactive plugins were restored and verified. User waived rollback to the old Arch installation.
- **H0: PASS / CLOSED.** Headless host migration and user-approved removal of the old Arch root/legacy boot artifacts completed. Shared home and snapshots preserved.
- **M1: PASS / CLOSED.** Rust formatting, Clippy, unit tests, release build, npm dependency audit at high severity, and React/TypeScript production build all passed in GitHub Actions. Cargo.lock and web/package-lock.json are committed. The static route, health endpoint, authentication boundary and SQLite migration have automated tests. The initial Nimbus deployment and authenticated UI were confirmed by the user; direct-LAN access via the updated unit remains pending.

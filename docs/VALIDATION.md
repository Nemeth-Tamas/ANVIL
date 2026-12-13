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
| 2026-12-12 | M0 | GitHub Actions bootstrap checks | PASS on initial repository seed; latest pre-M1 documentation cleanup commit b381231 passed Bootstrap checks run #100. Application CI is added in M1. |
| 2026-12-12 | M0 | NetworkManager Wi-Fi profile inspection | PASS: autoconnect enabled, unrestricted permissions, root-owned mode-600 system connection file; secret not displayed |
| 2026-12-12 | M0 | Review fstab, Btrfs subvolumes, loader.conf and boot entries | PASS: existing root/home/snapshots mounts and systemd-boot entries inspected |
| 2026-12-12 | M0 | Wi-Fi hardware and firmware identification | PASS: Intel AX201 PCI 8086:43f0, `iwlwifi`, Intel firmware package present |
| 2026-12-12 | M0 | DHCP reservation | PASS: user confirms reservation for Nimbus; address/MAC intentionally not stored in repository |
| 2026-12-12 | M0 | Earlier privileged boot/SSH/network inspection checklist | CLOSED: later validation rows record successful bootloader, SSH, NetworkManager and live host checks |
| 2026-12-12 | H0 | Staged headless root build, boot, SSH and reboot | PASS: completed in subsequent H0 validation rows; rollback test explicitly waived by user |

Do not record sensitive host output here. Record only sanitized measurements and concise test results. Never commit network credentials, MAC addresses, IP configuration, UUIDs/PARTUUIDs, SSH keys, or machine-specific reports.

| 2026-12-12 | H0 | Create staged Btrfs subvolume | PASS: created `@anvil-headless` (subvolume ID 261), mounted at `/mnt/anvil`; existing roots and ESP untouched |
| 2026-12-12 | H0 | Mount existing home and snapshots into staged root | PASS: `@home` at `/mnt/anvil/home` and `@snapshots` at `/mnt/anvil/.snapshots`; both verified with `findmnt` |
| 2026-12-12 | H0 | Invoke `pacstrap` on Nimbus | BLOCKED at first attempt; RESOLVED below: host-side arch-install-scripts was installed, then the full package installation completed successfully |
| 2026-12-12 | H0 | Install host-side `arch-install-scripts` | PASS: `pacstrap`, `arch-chroot`, and `genfstab` resolved under `/usr/bin` |
| 2026-12-12 | H0 | Minimal Arch package installation via `pacstrap -K` | PASS based on transcript: all 181 packages installed; both `linux` and `linux-lts` initramfs images generated successfully. Two mirror timeout messages were followed by package integrity checks passing; vconsole and locale warnings are configuration items, not fatal install errors |
| 2026-12-12 | H0 | Verify staged root package database | PASS: `base`, `linux`, `linux-lts`, `linux-firmware-intel`, `networkmanager`, `wpa_supplicant`, and `openssh` all present at expected versions |
| 2026-12-12 | H0 | Verify exact staged root/home/snapshots mountpoints | PASS: `@anvil-headless` subvolid 261 at `/mnt/anvil`; `@home` subvolid 257 at `/mnt/anvil/home`; `@snapshots` subvolid 258 at `/mnt/anvil/.snapshots` |
| 2026-12-12 | H0 | New-root network/SSH configuration and boot artifact isolation | PASS: later rows verify Wi-Fi profile migration, SSH policy, isolated ESP layout and successful first boot |
| 2026-12-12 | H0 | First boot and independent SSH verification | PASS in later rows; old-root rollback explicitly waived by user |
| 2026-12-12 | H0 | Review generated fstab preview | PASS: correct root, shared home and snapshots subvolumes; ESP intentionally absent |
| 2026-12-12 | H0 | Write staged `/etc/fstab` | PASS: root, shared home and snapshots entries written; ESP intentionally absent |
| 2026-12-12 | H0 | Configure staged timezone, locale and hostname | PASS: `Europe/Budapest`, `en_US.UTF-8` generated, hostname `nimbus` |
| 2026-12-12 | H0 | Audit existing user and shared home | PASS: `notmikee` UID/GID 1000; supplementary `wheel` 998, `render` 987, `video` 983; home owner 1000:1000 mode 700; no `.ssh` directory |
| 2026-12-12 | H0 | Audit current sshd effective configuration and key metadata | PASS: port 22, password auth yes, public-key auth no, root login no, PAM yes, MaxAuthTries 20; RSA host key active; RSA/ECDSA/Ed25519/MLDSA key files exist |
| 2026-12-12 | H0 | Audit target account/groups/host keys | PASS: target has wheel 998, render 987, video 983; no GID 1000 group, no notmikee user, no SSH host keys |
| 2026-12-12 | H0 | Create staged account and primary group | PASS: `notmikee` UID/GID 1000, supplementary groups `wheel`, `render`, `video`; existing home ownership unchanged |
| 2026-12-12 | H0 | Configure staged sudo | PASS: `%wheel ALL=(ALL:ALL) ALL`; `visudo -cf` validated main file and drop-in |
| 2026-12-12 | H0 | Preserve SSH RSA host identity | PASS: existing RSA private/public host key copied locally with 0600/0644 permissions; fingerprints matched |
| 2026-12-12 | H0 | Inspect staged sshd Include configuration | PARTIAL at inspection; RESOLVED below: the systemd drop-in symlink target was identified and the final policy was validated |
| 2026-12-12 | H0 | Inspect staged sshd main config and drop-ins | PARTIAL at inspection; RESOLVED below: symlink target and effective configuration were subsequently checked |
| 2026-12-12 | H0 | Staged `sshd -T` filtered inspection | INCONCLUSIVE at first attempt; RESOLVED below: case-sensitive filtering was corrected and the effective policy was verified |
| 2026-12-12 | H0 | Resolve staged systemd SSH drop-in | PASS: `20-systemd-userdb.conf` is a symlink to `/usr/lib/systemd/sshd_config.d/20-systemd-userdb.conf` |
| 2026-12-12 | H0 | Validate staged sshd baseline | PASS: `sshd -t` and `sshd -T` both exit 0; baseline differs from old host (MaxAuthTries 6, PermitRootLogin prohibit-password, PubkeyAuthentication yes); explicit ANVIL drop-in still required |
| 2026-12-12 | H0 | Diagnose empty filtered sshd output | PASS: unfiltered output uses capitalized directive names; prior case-sensitive lowercase grep matched nothing |
| 2026-12-12 | H0 | Configure staged SSH policy | PASS: `sshd -t` exit 0; `sshd -T` confirms port 22, RSA-only HostKey, MaxAuthTries 20, PermitRootLogin no, PubkeyAuthentication no, PasswordAuthentication yes, KbdInteractiveAuthentication no, UsePAM yes |
| 2026-12-12 | H0 | Migrate staged Wi-Fi profile | PASS: active `Nemeth_home_5G` profile copied byte-for-byte; root:root mode 600; autoconnect yes, IPv4 DHCP, unrestricted permissions |
| 2026-12-12 | H0 | Enable staged network and SSH services | PASS: `NetworkManager.service` and `sshd.service` enabled; NM dispatcher and wait-online dependencies created |
| 2026-12-12 | H0 | Staged account password status | PASS: `passwd -S notmikee` reports `P` (password set); hash not exposed |
| 2026-12-12 | H0 | Staged default target inspection | NEEDS CHANGE at inspection; RESOLVED below: multi-user.target was selected and verified |
| 2026-12-12 | H0 | Staged resolver inspection | PARTIAL before first boot; RESOLVED below: NetworkManager obtained DNS configuration after association |
| 2026-12-12 | H0 | Staged timesync and initramfs inspection | PARTIAL at inspection; RESOLVED below: timesync was enabled and Btrfs built-in support was verified in both kernels |
| 2026-12-12 | H0 | Verify Btrfs root driver in both staged kernels | PASS: `btrfs` is built into `6.18.67-1-lts` and `7.3.8-arch1-1` per each `modules.builtin`; no separate module or initramfs injection required |
| 2026-12-12 | H0 | Set staged default target | PASS: `systemctl --root=/mnt/anvil get-default` returns `multi-user.target` |
| 2026-12-12 | H0 | Enable staged time synchronization | PASS: `systemd-timesyncd.service` enabled |
| 2026-12-12 | H0 | Verify staged base services | PASS: `NetworkManager`, `sshd`, and `systemd-timesyncd` all report enabled |
| 2026-12-12 | H0 | Correct initial Btrfs module assumption | PASS: initial `lsinitcpio` search only looked for a module file; follow-up `modules.builtin` confirms Btrfs is built into both kernels, so no change to `MODULES` or initramfs needed |
| 2026-12-12 | H0 | Verify SATA driver availability in both staged kernels | PASS: AHCI, libata and sd_mod are built into both `6.18.67-1-lts` and `7.3.8-arch1-1` |
| 2026-12-12 | H0 | Audit live systemd-boot and existing ESP entries | PASS: systemd-boot 262.2; existing default `arch.conf`; standard and LTS legacy entries present; one-shot selection supported |
| 2026-12-12 | H0 | Stage isolated ANVIL EFI artifacts | PASS: standard/LTS kernels, both initramfs images and Intel microcode copied to ESP `/anvil/`; each copy byte-compared with staged source |
| 2026-12-12 | H0 | Create ANVIL boot entries | PASS: `anvil.conf` and `anvil-lts.conf` created; `bootctl list` recognizes both and shows expected kernel/initrd paths and Btrfs root subvolume options |
| 2026-12-12 | H0 | Add isolated ESP mount layout to staged fstab | PASS: ESP mounted at `/efi`, `/efi/anvil` bind-mounted at `/boot`; both mounts exercised and expected artifacts visible |
| 2026-12-12 | H0 | Verify old boot configuration unchanged | PASS: hashes of `loader.conf`, `arch.conf`, and `arch-lts.conf` unchanged; persistent default remains `arch.conf` |
| 2026-12-12 | H0 | First boot via one-shot entry and independent SSH verification | PASS in later rows; user approved reboot and explicitly waived old-root rollback |
| 2026-12-12 | H0 | First ANVIL boot | PASS: system reports Arch Linux, hostname `nimbus`, kernel `7.3.8-arch1-1`; `/` is Btrfs subvolume `@anvil-headless` |
| 2026-12-12 | H0 | Independent SSH after first boot | PASS: fresh Windows SSH login to Nimbus DHCP reservation succeeded with password authentication; preserved RSA fingerprint matched the known host identity under the previous address; `sshd` active/listening on port 22 |
| 2026-12-12 | H0 | First-boot system health | PASS: `systemctl --failed` returned zero loaded failed units; first-boot memory report approximately 496 MiB used and 7.0 GiB available |
| 2026-12-12 | H0 | First-boot swap status | NEEDS CONFIGURATION at first boot; RESOLVED below: 4 GiB zram was configured and verified after reboot |
| 2026-12-12 | H0 | Shared zsh startup compatibility | COSMETIC at first boot; RESOLVED below: dependencies were installed and interactive initialization checks passed |
| 2026-12-12 | M0 | Verify live `/efi` and `/boot` mounts, DNS, NTP, and persistent systemd-boot default | PASS: later live-host and boot-default validation rows |
| 2026-12-12 | M0 | Boot old Arch via one-shot entry and return to ANVIL | WAIVED by explicit user decision; old Arch root was subsequently deleted |
| 2026-12-12 | M0 | Live ANVIL mount verification over SSH | PASS: `/` is `@anvil-headless`; `/home` is shared `@home`; `/efi` is the ESP; `/boot` is the ESP `/anvil` bind mount |
| 2026-12-12 | M0 | Live Wi-Fi and DNS assignment | PASS: NetworkManager reports `Nemeth_home_5G` connected and two DNS servers assigned; addresses intentionally omitted from repository |
| 2026-12-12 | M0 | Live time synchronization | PASS: timezone `Europe/Budapest`; NTP active; system clock synchronized |
| 2026-12-12 | M0 | Live default target and failed units | PASS: `multi-user.target`; `systemctl --failed` reports zero loaded failed units |
| 2026-12-12 | M0 | Unprivileged bootloader status | EXPECTED PERMISSION LIMIT: `/efi` and `/boot` are mounted with restrictive FAT masks (`fmask=0077,dmask=0077`); unprivileged `bootctl status` cannot read ESP metadata. Repeat with `sudo`; do not loosen mount permissions |
| 2026-12-12 | M0 | Live swap status | PENDING at that checkpoint; RESOLVED below: zram-generator was configured and verified |
| 2026-12-12 | M0 | Verify `bootctl status`/`bootctl list` as root | PASS: persistent default ANVIL entry verified; rollback portion waived by user |
| 2026-12-12 | M0 | Configure zram-generator | PASS: `/dev/zram0` active as 4 GiB swap, zstd compression, priority 100; `swapon --show`, `zramctl`, and `free -h` verified; no swap used at test time |
| 2026-12-12 | M0 | Inspect systemd-boot after ANVIL first boot | PASS at that checkpoint: current entry ANVIL, persistent default still arch.conf; later set to anvil.conf and verified below |
| 2026-12-12 | M0 | Set persistent systemd-boot default to `anvil.conf` and verify | PASS: privileged `bootctl status` reports ANVIL as default |
| 2026-12-12 | M0 | Restore interactive Zsh packages and verify `.zshrc` initialization | PASS: all required packages installed; autosuggestions, syntax highlighting and completion checks all return 1 |
| 2026-12-12 | M0 | One ordinary reboot using persistent ANVIL default | PASS: host returned over SSH with current entry `anvil.conf` |
| 2026-12-12 | M0 | Ordinary reboot after ANVIL first boot | PASS: host returned over SSH; current boot entry `anvil.conf`; root is `@anvil-headless`; kernel `7.3.8-arch1-1` |
| 2026-12-12 | M0 | Post-reboot memory and zram | PASS: 493 MiB RAM used / 7.0 GiB available; `/dev/zram0` active, 4 GiB, zstd, priority 100, 0 used |
| 2026-12-12 | M0 | Post-reboot service health | PASS: zero failed units; `sshd`, `NetworkManager`, `systemd-timesyncd` all active |
| 2026-12-12 | M0 | Install interactive shell dependencies | PASS: `zsh`, `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, `zsh-completions`, `bat`, `eza`, `btop` all installed per `pacman -Q` |
| 2026-12-12 | M0 | Attempt `bootctl get-default` | EXPECTED CLI MISMATCH: systemd-boot 262 does not implement `get-default`; use `bootctl status` or `bootctl list` to inspect default marker; `bootctl set-default anvil.conf` to set it |
| 2026-12-12 | M0 | Verify persistent boot default and Zsh widgets/plugins | PASS: default entry ANVIL; autosuggestions, syntax highlighting and completion all present |

| 2026-12-12 | M0 | Verify persistent systemd-boot default | PASS: privileged `bootctl status` reports default entry title `ANVIL - Nimbus Headless Arch`, ID `anvil.conf` |
| 2026-12-12 | M0 | Verify interactive Zsh initialization | PASS: `zsh -ic` reports `Autosuggestions: 1`, `Syntax highlighting: 1`, `Completion: 1` |
| 2026-12-12 | M0 | Verify required shell packages | PASS: `pacman -Q` confirms zsh, fzf, zoxide, starship, zsh-autosuggestions, zsh-syntax-highlighting, zsh-completions, bat, eza and btop |
| 2026-12-12 | H0 | User-approved removal of old Arch Btrfs root | PASS: cleanup command completed; nested subvolumes 259 (`var/lib/portables`) and 260 (`var/lib/machines`) deleted, followed by old root subvolume 256 (`@`) |
| 2026-12-12 | H0 | Remove legacy boot entries and artifacts | PASS: cleanup command completed; `arch.conf`, `arch-lts.conf`, old root-level kernel/initramfs images and Intel microcode removed; ANVIL `anvil.conf` and `/anvil/` artifacts retained |
| 2026-12-12 | H0 | Preserve shared data | PASS by completed cleanup script: `@home` and `@snapshots` were not targeted for deletion |
| 2026-12-12 | H0 | Close headless host migration | PASS: user confirms the complete cleanup sequence returned `CLEANUP COMPLETE`; no old-Arch rollback path remains by design |

| 2026-12-12 | M1 | Application checks run #3 on 15add02 | PASS: Rust formatting, Clippy, unit tests, release binary build and React/TypeScript frontend build. This run preceded the Vite security-version update and explicit npm audit gate. |
| 2026-12-12 | M1 | Application checks run #4 on 7703fed | FAIL: rustfmt requested a one-line SIGTERM handler assignment; corrected in 6921dc5. No compile/test failure. |
| 2026-12-12 | M1 | Application checks run #5 on 6921dc5 | PASS: rustfmt, Clippy, Rust tests, release build, npm ci, npm audit --audit-level=high, and React/TypeScript production build. Lockfiles were generated by this successful run and committed in 4a1ba98. |
| 2026-12-12 | M1 | Reproducible dependency resolution | PASS: Cargo.lock and web/package-lock.json committed; final CI uses cargo --locked and npm ci without lockfile-generation fallback. |

| 2026-12-12 | M1 | Nimbus deployment, service hardening, loopback and browser/TLS boundary | NOT RUN: application code is not deployed; no service or network exposure changes have been made. This is intentionally deferred to real-host acceptance (M11). |
| 2026-12-12 | M1 | First Application checks attempts #1 and #2 | FAIL then corrected: initial run required rustfmt formatting; second run found PasswordHash parse errors were not compatible with anyhow::Context. Both were fixed before the successful run #3. |
| 2026-12-12 | M1 | Final locked Application checks run #6 on b450fde | PASS: cargo fmt, Clippy, all Rust tests including static index serving, release build, npm ci, npm audit --audit-level=high, and React/TypeScript production build. No lockfile-generation or write-permission bootstrap remains in CI. |

| 2026-12-12 | M1 / M11 | First Nimbus application installation | PASS: user supplied screenshot showing ANVIL 0.1.0 authenticated in the browser through the original localhost SSH tunnel. This confirms the application UI and authenticated session; direct-LAN access is not yet validated. |
| 2026-12-12 | M1 / M11 | `just buildinstall` and direct-LAN HTTP configuration | IMPLEMENTED IN REPOSITORY, NOT YET RUN ON NIMBUS: recipe builds/installs and restarts the service; direct IPv4 binding and systemd private-address filtering are configured in the unit. |
| 2026-12-12 | M1 / deploy | Application checks run #8 on df6ee75 | FAIL: `justfile` parser rejected a function call in the `working-directory` setting. Removed the unnecessary setting; Just already runs recipes from the directory containing the justfile. |
| 2026-12-12 | M1 / deploy | Application checks run #9 on a8e8a5f | PASS: Just 1.59.0 parsed the justfile and `just --dry-run buildinstall | bash -n` passed; Rust formatting, Clippy, Rust tests, release build, npm ci, npm audit --audit-level=high, and frontend production build all passed. |
| 2026-12-12 | M1 / deploy | Bootstrap checks run #109 on a8e8a5f | PASS: repository shell syntax and handover-file checks. |
| 2026-12-12 | M1 / deploy | First Nimbus `just buildinstall` execution | PARTIAL: npm audit reported zero vulnerabilities; frontend and Rust release builds passed; installer installed files and attempted service restart. One immediate health request failed to connect. Root cause of service startup failure is not yet known; collect unit journal before changing service hardening. |
| 2026-12-12 | M1 / deploy | Credential persistence review | BUG CONFIRMED: `/etc/anvil` is root-owned mode 0700, but the recipe tested `[[ -e /etc/anvil/anvil.env ]]` as the unprivileged operator. The inaccessible parent caused a false "missing" result and would reprompt/rewrite secrets. Replaced with `sudo test -e`, explicit preserve message, and validation before restart. |
| 2026-12-12 | M1 / deploy | Health readiness and failure diagnostics | IMPLEMENTED, NOT YET RUN ON NIMBUS: retry `/health` for up to 15 seconds; if the service exits or remains unhealthy, print systemd status and the latest 80 journal lines. |
| 2026-12-12 | M1 / deploy | Second Nimbus `just buildinstall` attempt after pulling 2a61a3c | DID NOT EXERCISE THE FIX: output still contained the old `First installation:` prompt and immediate unsuppressed curl error. Just parses the recipe before execution, so the running old recipe continued after its own `git pull`; the newly downloaded credential check and health diagnostics were not yet executed. |
| 2026-12-12 | M1 / deploy | Self-updating Just recipe | IMPLEMENTED: compare the tracked `justfile` blob before/after fast-forward; if changed, `exec just --justfile "$PWD/justfile" buildinstall` to reload and run the new recipe. Application CI must validate syntax; Nimbus execution pending. |

| 2026-12-13 | M1 / deploy | Application checks #12 and Bootstrap checks #112 on 58823382 | PASS: both GitHub workflows completed successfully. |
| 2026-12-13 | M1 / deploy | Nimbus buildinstall after recipe fixes | PASS: existing credentials preserved with no prompt; service active/enabled, health ok, startup log confirms IPv4 wildcard binding. 10.4 MiB service memory and 17 tasks at startup; not a steady-state host benchmark. Remote LAN browser access and effective IP filtering remain unverified. |
| 2026-12-13 | M2 | Queue/lease slice | IMPLEMENTED; CI pending. Tests added for v1 upgrade, migration idempotence, FIFO, simultaneous claims, database uniqueness, cancellation and explicit interrupted recovery. No worker process, resource isolation, disk quota or real-host job execution yet. |

| 2026-12-13 | M2 | Slice 1 CI on 5aad75e | PASS: Application checks #13 and Bootstrap checks #113 completed successfully. |
| 2026-12-13 | M2 | Full runnable synthetic coordinator | IMPLEMENTED; CI pending. Tests added for capacity rejection, bounded queue, instance lock, worker failure before claim, fenced completion, protected job routes, real systemd isolation, tmpfs ENOSPC, cgroup memory pressure, cancellation and restart reconciliation. Real Nimbus job execution not yet run. |

| 2026-12-13 | M2 | Application checks #14 on 2cf2e0a | FAIL: rustfmt; corrected in 114b0376. |
| 2026-12-13 | M2 | Application checks #15 on 114b0376 | PARTIAL / FAIL: formatting, Clippy, Rust tests and release build passed; real systemd worker isolation failed with worker start dependency errors. Frontend stages skipped. M2 remains unaccepted. Bootstrap #115 passed. |
| 2026-12-13 | deploy | Safe uninstall recipe | IMPLEMENTED; real host execution pending. Stop/disable app and socket, stop worker instances, remove installed runtime only. Preserve database, credentials, accounts, packages, source and OS. Development paused at operator request. |

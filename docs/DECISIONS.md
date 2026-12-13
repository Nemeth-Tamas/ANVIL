# Decision log

| ID | Status | Decision / rationale |
|---|---|---|
| D001 | Accepted | Nimbus is a dedicated Rescue + Forge appliance, not a lab, AI host, media server, or generic container node. |
| D002 | Accepted | Existing hardware only: Intel i7-11700, 8 GB RAM, 120 GB nominal SSD; zero hardware spending; spare SSD is unverified and optional. |
| D003 | Accepted | Single operator; serialize heavy jobs globally. Keep idle footprint small and preserve host headroom during jobs. |
| D004 | Accepted | No customer infrastructure or external processing of customer files; originals remain unchanged. |
| D005 | Accepted | Repository is `Nemeth-Tamas/ANVIL`; Nimbus is the host, Rescue and Forge are application modules. |
| D006 | Proposed | Final host is headless Arch Linux; remove the GUI by staging a clean root rather than blindly uninstalling packages. |
| D007 | Proposed | If live layout permits, build a new root in a separate Btrfs subvolume using the running Arch system; retain the old root and boot entry as rollback. |
| D008 | Accepted | Repository-based agent handover, explicit milestone gates, actual test evidence, synthetic fixtures only. |
| D009 | Proposed | Keep at least 20 GiB free disk and begin with a 5 GiB heavy-job memory cap; validate against the real host. |
| D010 | Proposed | No remote OS cutover until a second-device SSH test and a boot/network rollback procedure are verified. |

| D011 | Accepted | Nimbus currently depends on Wi-Fi for SSH (`wlo1`); Ethernet has no carrier. A system-level autoconnecting NetworkManager profile is verified (root-owned mode 600); the clean root must receive a secure copy and matching driver/firmware. |
| D012 | Accepted | UEFI + systemd-boot, a 1 GiB ESP with about 923 MiB free, and a Btrfs root with about 99.9 GiB free are verified. Btrfs subvolumes `@`, `@home`, `@snapshots` and two nested system subvolumes are identified. A staged root is promising. |

| D013 | Accepted | Nimbus Wi-Fi hardware is Intel AX201 (PCI 8086:43f0), driven by `iwlwifi`; current host has `linux-firmware-intel`. New root must include the firmware and a working NetworkManager Wi-Fi supplicant. |
| D014 | Accepted | User confirms a DHCP reservation for Nimbus. Do not store its LAN address or MAC address in the public repository. |

| D015 | Accepted | Staged root subvolume `@anvil-headless` was created as Btrfs subvolume ID 261 and mounted at `/mnt/anvil`; existing root, home, snapshots and ESP were left intact. |
| D016 | Accepted | During initial `pacstrap`, do not mount the shared ESP at the new root's `/boot`. Use a dedicated ESP namespace for ANVIL kernel/initramfs files so package installation and updates cannot overwrite the existing Arch boot artifacts. |

| D017 | Accepted | Reuse existing shared `/home/notmikee` without changing ownership; recreate account as UID/GID 1000 with `wheel`, `render`, `video` supplementary groups. |
| D018 | Accepted | Preserve current SSH management compatibility: password auth enabled, public-key auth disabled, root login disabled, port 22, MaxAuthTries 20, and retain the active RSA host key identity for the first ANVIL boot. |

| D019 | Accepted | Staged account created as `notmikee` UID/GID 1000 with `wheel`, `render`, `video`; use `useradd -M` to preserve shared home contents/ownership. |
| D020 | Accepted | Sudo enabled for `wheel` through a dedicated validated drop-in; preserve passworded sudo. |
| D021 | Accepted | Existing RSA SSH host key pair copied to staged root and fingerprint matched; configure that key explicitly to preserve the management host identity. |

| D022 | Accepted | Btrfs is built into both staged kernels (verified in `modules.builtin`); do not force-load it as an external initramfs module or rebuild images unnecessarily. |
| D023 | Accepted | Keep the existing systemd-boot persistent default `arch.conf`; stage ANVIL kernel artifacts under ESP `/anvil/`, add separate standard/LTS entries, and use one-shot selection for initial testing only. |
| D024 | Accepted | Use the existing systemd-boot ESP without replacing the loader: keep legacy Arch entries/default unchanged and place ANVIL kernels/initramfs/microcode in `/anvil/` with separate standard/LTS entries. |
| D025 | Accepted | New ANVIL root mounts ESP at `/efi` and bind-mounts `/efi/anvil` at `/boot`, isolating future kernel updates from the existing Arch boot artifacts. |
| D026 | Accepted | First ANVIL boot must use systemd-boot one-shot selection while persistent default remains `arch.conf`; require explicit approval and practical physical recovery before reboot. |
| D027 | Accepted | User explicitly waives the old-Arch rollback test and wants ANVIL to become the permanent Nimbus OS. Set `anvil.conf` as persistent default; do not spend time booting the old installation for acceptance. Keep old root until the new persistent default has survived one normal reboot, then it may be removed as cleanup. |
| D028 | Accepted | Preserve the existing shared Zsh configuration and restore its interactive tools (`fzf`, `zoxide`, `starship`, autosuggestions, syntax highlighting, completion definitions, and `bat`) rather than replacing the user's shell or dotfiles. |
| D029 | Accepted | ANVIL is the permanent Nimbus OS. The user waived the old-Arch rollback test; after ANVIL survived an ordinary reboot and its persistent default was verified, the former Arch root and legacy boot entries/artifacts were intentionally removed. Do not treat the deleted root as a recovery option. |
| D030 | Accepted | Preserve shared Btrfs subvolumes `@home` and `@snapshots` during final host cleanup. ANVIL root remains `@anvil-headless`; ANVIL boot artifacts remain isolated under ESP `/anvil/`. |

| D031 | Accepted | M1 uses one Cargo package and one Rust service binary with responsibility-separated modules; do not create a multi-crate workspace before module boundaries justify it. |
| D032 | Accepted | SQLite is embedded via bundled SQLite. Ordered SQL migrations are compiled into the binary and applied transactionally using PRAGMA user_version; no database daemon or ORM is needed for the foundation. |
| D033 | Accepted | Operator authentication uses an Argon2id PHC password hash and a random 32-byte HMAC-SHA256 signing key provisioned outside Git. Sessions use an eight-hour HttpOnly, SameSite=Strict cookie, Secure by default; login attempts are capped at ten per minute per process. |
| D034 | Superseded by D038 | The original M1 loopback-only listener and tunnel/TLS prerequisite were replaced by the user's explicit direct-LAN access request. |
| D035 | Accepted | Run as dedicated system account anvil with no login shell. Binary/UI live under /opt/anvil, root-owned secrets under /etc/anvil/anvil.env, and private SQLite state under /var/lib/anvil (0700 directory, 0600 database on Unix). |
| D036 | Accepted | The systemd template starts with a 512 MiB process memory ceiling and 64-task ceiling. These are application guardrails, not a substitute for M2 per-job resource enforcement. |

| D037 | Accepted | Commit Cargo.lock and web/package-lock.json; CI uses locked Cargo builds/tests and npm ci, runs npm audit at high severity, and builds the React/TypeScript static UI. Vite was raised to 6.4.5 after the initial 6.2.6 line was found to have published advisories. |

| D038 | Accepted | At the user's explicit request, Nimbus serves ANVIL directly on IPv4 `0.0.0.0:8080`. The systemd unit restricts source/destination IP traffic to loopback and RFC1918 private IPv4 ranges with `IPAddressAllow=` plus `IPAddressDeny=any`. Direct access uses HTTP and therefore `ANVIL_COOKIE_SECURE=false`; passwords and session cookies are unencrypted in transit. Trusted private LAN/WireGuard only; no router port forwarding or untrusted Wi-Fi. A future TLS proxy should restore Secure cookies. |
| D039 | Accepted | `just buildinstall` is the canonical Nimbus build/install/update entrypoint. It fast-forwards a clean master checkout, installs Arch build dependencies, builds locked frontend/backend artifacts, installs the binary/UI/systemd unit, creates the service account and first-run credentials only when absent, preserves existing credentials, then restarts and checks service health. |
| D040 | Accepted | Because Just parses a recipe before executing it, `buildinstall` must detect whether its own `justfile` changed during fast-forward and re-exec Just from the updated file. This preserves the promised one-command update behavior rather than requiring a second manual invocation after the recipe updates itself. |

| D041 | Accepted | M2 starts with an internal SQLite v2 job state machine. Immediate FIFO claim plus partial unique index enforce global running-job exclusivity across connections; random lease token fences completion; running cancellation retains the lease until cleanup. Reopen does not release leases automatically. Worker isolation, supervisor ownership and verified termination/cleanup are prerequisites to enabling execution or automatic recovery. Numeric job IDs are ordering keys; future workspaces use separate UUIDs. |

| D042 | Accepted | Use an on-demand systemd Unix socket-activated worker under a separate non-login account. MaxConnections=1 and a root-created independent kernel lock prevent concurrent workers; the API coordinator also holds an instance lock. A new successful worker probe is required before releasing or recovering a running lease. No root control interface is exposed to the API. |
| D043 | Accepted | For synthetic M2 use a 256 MiB/no-swap/8-task/200% CPU/45-second worker cgroup and private 64 MiB tmpfs. Verify kernel limits and no IP sockets before READY. Admit only with at least 1 GiB physical memory headroom beyond worker budget and 20 GiB free SSD. Future customer workloads require measured larger disk-backed limits; no customer inputs yet. |
| D044 | Accepted | Use Rust >=1.89 for standard-library kernel file locks. Persist progress; cap outstanding jobs at 20 and retain latest 200 terminal synthetic rows on enqueue. Authenticated JSON mutations and short bounded SSE snapshots; no uploads, arbitrary commands or paths. Buildinstall installs on-demand worker units and backs up SQLite before migrations, preserving existing authentication. |

| D045 | Accepted | Pause ANVIL development while Nimbus is repurposed for telecommunications. Keep the repository and all milestones intact. Provide `just uninstall` for M1/M2 runtime removal, retaining persistent state, credentials, non-login accounts, packages and the source checkout. Never remove the host OS, boot artifacts, SSH or network configuration. Resume M2 validation on a suitable host. |

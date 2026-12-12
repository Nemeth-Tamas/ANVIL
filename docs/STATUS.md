# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — post-first-boot validation and recovery**. ANVIL's first boot succeeded and independent SSH login from Windows succeeded. Rollback to old Arch and live EFI mount validation remain pending.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. New agents: read `AGENTS.md`, this file, roadmap and architecture first.
- Hardware: Intel i7-11700 (8C/16T), 8 GB RAM, 111.8 GB SSD. UEFI + systemd-boot 262.2; 1 GiB ESP.
- Active root: Btrfs subvolume `@anvil-headless`; first boot reported kernel `7.3.8-arch1-1`, hostname `nimbus`, Arch Linux. Existing `@` root remains intact.
- Base OS: minimal headless Arch; `multi-user.target`; no failed systemd units in first-boot report. First-boot idle memory was about 496 MiB used / 7.0 GiB available.
- Btrfs root driver and AHCI/libata/sd_mod are built into both staged kernels; no module injection or initramfs rebuild required.
- Network: Intel AX201 / iwlwifi. First independent SSH login from Windows succeeded using DHCP reservation; sshd active and listening on port 22. Wi-Fi profile was copied byte-for-byte, root:root mode 600, DHCP/autoconnect enabled. DNS and time synchronization still need live verification.
- Account: `notmikee` UID/GID 1000, `wheel`, `render`, `video`; shared home reused unchanged. Password status was confirmed set.
- SSH: existing RSA host identity preserved; Windows reported the same fingerprint previously known for Nimbus under its former address. Password auth yes, pubkey auth no, root login no, PAM yes, MaxAuthTries 20.
- EFI: ANVIL standard/LTS kernels, initramfs images and Intel microcode staged under ESP `/anvil/`; entries `anvil.conf` and `anvil-lts.conf` recognized. Existing Arch entries and `loader.conf` hashes were unchanged before first boot; persistent default remained `arch.conf`. ANVIL one-shot boot succeeded.
- **Pending live verification:** confirm `/efi` is the ESP and `/boot` is the bind mount of ESP `/anvil`; confirm current `bootctl status` default remains `arch.conf`.
- Resource note: first boot reports **no active swap/zram** (Swap 0). The old installation had about 3.8 GiB zram; configure a modest zram device on ANVIL before heavy Rescue/Forge jobs. Zram is compressed swap, not extra physical RAM.
- Shell note: shared `~/.zshrc` references `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, and `zsh-syntax-highlighting`, none installed in the minimal root; login warnings are cosmetic, not boot/service failures. Decide whether to install these small CLI dependencies or guard their initialization.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git.

## Next actions

1. Read-only live validation: `findmnt / /home /.snapshots /efi /boot`, `bootctl status`, `timedatectl`, NetworkManager connection/DNS state, and `systemctl --failed`.
2. Configure zram (initial target 4 GiB, zstd, priority 100) and verify `swapon --show`/ `zramctl`; this is compressed swap, not an increase to physical memory.
3. Resolve shared zsh startup warnings by installing the five referenced packages or making the existing config conditional; do not rewrite the user's shared dotfiles without review.
4. Demonstrate rollback by selecting `arch.conf` one-shot and booting the original root, then return to ANVIL with a one-shot entry. Physical power-button access is confirmed by the user.
5. After recovery is demonstrated, close M0/H0 and begin M1: minimal Rust/Axum service skeleton, health endpoint and SQLite migrations.

## Acceptance pending

First boot and SSH are **PASS**. M0/H0 remain open until live ESP mounts, DNS/clock, zram baseline, and an actual rollback to the old Arch entry are verified.

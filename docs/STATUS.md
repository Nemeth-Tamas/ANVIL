# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — post-first-boot validation and recovery**. ANVIL first boot and independent Windows SSH login succeeded. Live root/home/ESP/isolated-boot mounts, Wi-Fi association, DNS assignment, NTP synchronization, multi-user target and zero failed units are now verified. Rollback to old Arch and zram remain pending.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. New agents: read `AGENTS.md`, this file, roadmap and architecture first.
- Hardware: Intel i7-11700 (8C/16T), 8 GB RAM, 111.8 GB SSD. UEFI + systemd-boot 262.2; 1 GiB ESP.
- Active root: Btrfs subvolume `@anvil-headless`; first boot reported kernel `7.3.8-arch1-1`, hostname `nimbus`, Arch Linux. Existing `@` root remains intact.
- Base OS: minimal headless Arch; `multi-user.target`; no failed systemd units in first-boot report. First-boot idle memory was about 496 MiB used / 7.0 GiB available.
- Btrfs root driver and AHCI/libata/sd_mod are built into both staged kernels; no module injection or initramfs rebuild required.
- Network: Intel AX201 / iwlwifi. First independent SSH login from Windows succeeded using DHCP reservation; sshd active and listening on port 22. Wi-Fi connected to `Nemeth_home_5G`; NetworkManager reports DNS servers configured. `timedatectl` confirms NTP active and clock synchronized.
- Account: `notmikee` UID/GID 1000, `wheel`, `render`, `video`; shared home reused unchanged. Password status was confirmed set.
- SSH: existing RSA host identity preserved; Windows reported the same fingerprint previously known for Nimbus under its former address. Password auth yes, pubkey auth no, root login no, PAM yes, MaxAuthTries 20.
- EFI: ANVIL standard/LTS kernels, initramfs images and Intel microcode staged under ESP `/anvil/`; entries `anvil.conf` and `anvil-lts.conf` recognized. Existing Arch entries and `loader.conf` hashes were unchanged before first boot; persistent default remained `arch.conf`. ANVIL one-shot boot succeeded.
- EFI live mounts verified: `/efi` is the ESP; `/boot` is the bind mount of ESP `/anvil`. Mount masks `fmask=0077,dmask=0077` intentionally restrict ESP access to root. Unprivileged `bootctl status` therefore reports permission denied; rerun as `sudo bootctl status` to inspect loader default and one-shot state.
- Resource note: first boot reports **no active swap/zram** (Swap 0). The old installation had about 3.8 GiB zram; configure a 4 GiB zram device (zstd, priority 100) before heavy Rescue/Forge jobs. Zram is compressed swap, not extra physical RAM.
- Shell note: shared `~/.zshrc` references `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, and `bat` (the `cat` alias target), none installed in the minimal root; login warnings are cosmetic, not boot/service failures. Decide whether to install these small CLI dependencies or guard their initialization.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git.

## Next actions

1. Run `sudo bootctl status` and `sudo bootctl list` to verify persistent default remains `arch.conf` and inspect the consumed one-shot entry; use `/usr/bin/cat /etc/resolv.conf` because shared zsh config aliases `cat` to missing `bat`.
2. Configure zram (initial target 4 GiB, zstd, priority 100) and verify `swapon --show`/ `zramctl`; this is compressed swap, not an increase to physical memory.
3. Resolve shared zsh startup warnings by installing `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, and `bat`, or by making existing initialization conditional; do not rewrite shared dotfiles without review.
4. Demonstrate rollback by selecting `arch.conf` one-shot and booting the original root, then return to ANVIL with a one-shot entry. Physical power-button access is confirmed by the user.
5. After recovery is demonstrated, close M0/H0 and begin M1: minimal Rust/Axum service skeleton, health endpoint and SQLite migrations.

## Acceptance pending

First boot, independent SSH, root/home/EFI mounts, Wi-Fi/DNS assignment, NTP synchronization and zero failed units are **PASS**. M0/H0 remain open until zram is restored and an actual rollback to the old Arch entry is demonstrated.

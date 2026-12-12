# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — base OS closeout**. ANVIL first boot and independent Windows SSH login succeeded. Live root/home/ESP/isolated-boot mounts, Wi-Fi/DNS, NTP, multi-user target and zero failed units are verified. User explicitly waives the old-Arch rollback test; configure ANVIL as persistent boot default and restore shell tooling.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. New agents: read `AGENTS.md`, this file, roadmap and architecture first.
- Hardware: Intel i7-11700 (8C/16T), 8 GB RAM, 111.8 GB SSD. UEFI + systemd-boot 262.2; 1 GiB ESP.
- Active root: Btrfs subvolume `@anvil-headless`; first boot reported kernel `7.3.8-arch1-1`, hostname `nimbus`, Arch Linux. Existing `@` root remains intact.
- Base OS: minimal headless Arch; `multi-user.target`; no failed systemd units in first-boot report. First-boot idle memory was about 496 MiB used / 7.0 GiB available.
- Btrfs root driver and AHCI/libata/sd_mod are built into both staged kernels; no module injection or initramfs rebuild required.
- Network: Intel AX201 / iwlwifi. First independent SSH login from Windows succeeded using DHCP reservation; sshd active and listening on port 22. Wi-Fi connected to `Nemeth_home_5G`; NetworkManager reports DNS servers configured. `timedatectl` confirms NTP active and clock synchronized.
- Account: `notmikee` UID/GID 1000, `wheel`, `render`, `video`; shared home reused unchanged. Password status was confirmed set.
- SSH: existing RSA host identity preserved; Windows reported the same fingerprint previously known for Nimbus under its former address. Password auth yes, pubkey auth no, root login no, PAM yes, MaxAuthTries 20.
- EFI: ANVIL standard/LTS kernels, initramfs images and Intel microcode staged under ESP `/anvil/`; entries `anvil.conf` and `anvil-lts.conf` recognized. Existing Arch entries and `loader.conf` hashes were unchanged before first boot; persistent default was still `arch.conf` at last inspection. ANVIL one-shot boot succeeded; user has waived rollback testing and wants ANVIL as the permanent system. Next run `sudo bootctl set-default anvil.conf` and verify with `sudo bootctl status`.
- EFI live mounts verified: `/efi` is the ESP; `/boot` is the bind mount of ESP `/anvil`. Mount masks `fmask=0077,dmask=0077` intentionally restrict ESP access to root. Unprivileged `bootctl status` therefore reports permission denied; rerun as `sudo bootctl status` to inspect loader default and one-shot state.
- Resource note: **4 GiB zram is active**, algorithm zstd, priority 100; `swapon --show` and `zramctl` verified `/dev/zram0` at 4 GiB with zero swap used. This is compressed swap, not extra physical RAM.
- Shell note: preserve the existing Zsh environment and shared `~/.zshrc`. It expects `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, and `bat` (the `cat` alias target). These are not installed yet; install them plus `zsh-completions`, then verify completion initialization and plugin order. User specifically wants interactive autosuggestions, syntax highlighting, fuzzy history, smart directory jumping and Starship.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git.

## Next actions

1. Run `sudo bootctl status` and `sudo bootctl list` to verify persistent default remains `arch.conf` and inspect the consumed one-shot entry; use `/usr/bin/cat /etc/resolv.conf` because shared zsh config aliases `cat` to missing `bat`.
2. Configure zram (initial target 4 GiB, zstd, priority 100) and verify `swapon --show`/ `zramctl`; this is compressed swap, not an increase to physical memory.
3. Resolve shared zsh startup warnings by installing `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, and `bat`, or by making existing initialization conditional; do not rewrite shared dotfiles without review.
4. Demonstrate rollback by selecting `arch.conf` one-shot and booting the original root, then return to ANVIL with a one-shot entry. Physical power-button access is confirmed by the user.
5. After recovery is demonstrated, close M0/H0 and begin M1: minimal Rust/Axum service skeleton, health endpoint and SQLite migrations.

## Acceptance pending

First boot, independent SSH, root/home/EFI mounts, Wi-Fi/DNS, NTP, zero failed units and 4 GiB zram are **PASS**. User waives rollback testing. M0/H0 closeout remains: persistent ANVIL default, Zsh tooling and one normal reboot.

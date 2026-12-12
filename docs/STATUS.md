# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — base OS closeout**. ANVIL has survived an ordinary reboot; current entry is `anvil.conf`. Live root/home/ESP/isolated-boot mounts, Wi-Fi/DNS, NTP, multi-user target, zero failed units and 4 GiB zram are verified. All requested Zsh packages are installed. User explicitly waives old-Arch rollback; still set/verify persistent ANVIL default and verify interactive plugin loading.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. New agents: read `AGENTS.md`, this file, roadmap and architecture first.
- Hardware: Intel i7-11700 (8C/16T), 8 GB RAM, 111.8 GB SSD. UEFI + systemd-boot 262.2; 1 GiB ESP.
- Active root: Btrfs subvolume `@anvil-headless`; first boot reported kernel `7.3.8-arch1-1`, hostname `nimbus`, Arch Linux. Existing `@` root remains intact.
- Base OS: minimal headless Arch; `multi-user.target`; no failed systemd units in first-boot report. Post-reboot memory: 493 MiB used / 7.0 GiB available; swap 4 GiB zram, 0 used.
- Btrfs root driver and AHCI/libata/sd_mod are built into both staged kernels; no module injection or initramfs rebuild required.
- Network: Intel AX201 / iwlwifi. First independent SSH login from Windows succeeded using DHCP reservation; sshd active and listening on port 22. Wi-Fi connected to `Nemeth_home_5G`; NetworkManager reports DNS servers configured. `timedatectl` confirms NTP active and clock synchronized.
- Account: `notmikee` UID/GID 1000, `wheel`, `render`, `video`; shared home reused unchanged. Password status was confirmed set.
- SSH: existing RSA host identity preserved; Windows reported the same fingerprint previously known for Nimbus under its former address. Password auth yes, pubkey auth no, root login no, PAM yes, MaxAuthTries 20.
- EFI: ANVIL standard/LTS kernels, initramfs images and Intel microcode staged under ESP `/anvil/`; entries `anvil.conf` and `anvil-lts.conf` recognized. Existing Arch entries and `loader.conf` hashes were unchanged before first boot; ANVIL survived an ordinary reboot and `Current Entry` is `anvil.conf`. `bootctl get-default` is not a supported verb on installed systemd 262; use `sudo bootctl status` (Default Boot Loader Entry section) or `sudo bootctl list` (`(default)` marker). Persistent default still needs explicit verification/set via `sudo bootctl set-default anvil.conf`.
- EFI live mounts verified: `/efi` is the ESP; `/boot` is the bind mount of ESP `/anvil`. Mount masks `fmask=0077,dmask=0077` intentionally restrict ESP access to root. Unprivileged `bootctl status` therefore reports permission denied; rerun as `sudo bootctl status` to inspect loader default and one-shot state.
- Resource note: **4 GiB zram is active**, algorithm zstd, priority 100; `swapon --show` and `zramctl` verified `/dev/zram0` at 4 GiB with zero swap used. This is compressed swap, not extra physical RAM.
- Shell note: preserve the existing Zsh environment and shared `~/.zshrc`. It expects `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, and `bat` (the `cat` alias target). All expected packages are now installed: `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, `zsh-completions`, `bat`, `eza`, and `btop`. `.zshrc` order is `compinit`, fzf, zoxide, Starship, autosuggestions, syntax highlighting. Verify actual interactive plugin/widget loading. User specifically wants interactive autosuggestions, syntax highlighting, fuzzy history, smart directory jumping and Starship.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git.

## Next actions

1. Set persistent systemd-boot default to `anvil.conf` with `sudo bootctl set-default anvil.conf`; verify with `sudo bootctl status` or `sudo bootctl list` (systemd 262 has no `bootctl get-default` verb). User explicitly waives an old-Arch rollback test.
2. Verify interactive Zsh widgets/plugins and completion; all required packages are installed and shared `.zshrc` is preserved.
3. Optional destructive cleanup: inspect nested Btrfs subvolumes, then remove old `@` and legacy Arch ESP entries/artifacts only after confirming ANVIL persistent default. Keep shared `@home` and `@snapshots`.
4. Close M0/H0 and begin M1: minimal Rust/Axum service skeleton, health endpoint and SQLite migrations.

## Acceptance pending

First boot, ordinary reboot, independent SSH, root/home/EFI mounts, Wi-Fi/DNS, NTP, zero failed units, 4 GiB zram and installation of Zsh tooling are **PASS**. User waives rollback testing. M0/H0 closeout remains: verify/set persistent ANVIL default and test interactive Zsh plugin loading.

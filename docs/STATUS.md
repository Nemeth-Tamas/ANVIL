# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — inventory and recovery gate**. The clean root is staged under H0, but first boot remains blocked until SSH/network validation and a practical recovery route are confirmed.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. Read `AGENTS.md` and this file first in every new chat.
- Nimbus: Intel i7-11700 (8C/16T), 8 GB RAM, 3.8 GiB zram, 111.8 GB SSD. Existing OS is Arch; UEFI + systemd-boot; 1 GiB ESP; Btrfs.
- Existing Btrfs subvolumes: `@`, `@home`, `@snapshots`. Staged `@anvil-headless` is subvolume ID 261, mounted at `/mnt/anvil`; shared `@home` and `@snapshots` are mounted at `/mnt/anvil/home` and `/mnt/anvil/.snapshots`.
- Staged OS: minimal Arch installed with `base`, `linux`, `linux-lts`, Intel firmware/microcode, NetworkManager, wpa_supplicant, OpenSSH, sudo, zsh and diagnostics. Both initramfs images generated. Fstab, `Europe/Budapest`, `en_US.UTF-8`, hostname `nimbus` configured. ESP has not been modified.
- Network: Intel AX201 (iwlwifi), system-level NetworkManager profile `Nemeth_home_5G` verified on old root, user confirms DHCP reservation. Ethernet currently has no carrier.
- Account: new root now has `notmikee` UID/GID 1000, supplementary `wheel` 998, `render` 987, `video` 983. Shared home remains owned 1000:1000 mode 700. Password-setting command was not included in the latest output; verify/set it before first boot.
- Sudo: `%wheel ALL=(ALL:ALL) ALL` configured in `/etc/sudoers.d/10-wheel`; `visudo -cf` passed.
- SSH identity: existing RSA host key copied into new root and fingerprint matched. Existing server uses port 22, password auth on, pubkey auth off, root login off, PAM on, MaxAuthTries 20. New root's config includes `/etc/ssh/sshd_config.d/*.conf`. `99-archlinux.conf` sets `KbdInteractiveAuthentication no`, `UsePAM yes`, and `PrintMotd no`; `20-systemd-userdb.conf` is a symlink to `/usr/lib/systemd/sshd_config.d/20-systemd-userdb.conf`. Staged `sshd -t` and `sshd -T` both exit 0. Effective defaults currently differ from the old host: MaxAuthTries 6, PermitRootLogin prohibit-password, PubkeyAuthentication yes, PasswordAuthentication yes, KbdInteractiveAuthentication no, UsePAM yes; default HostKey list includes RSA/ECDSA/Ed25519/MLDSA paths. Output is capitalized, explaining why the earlier lowercase grep returned no matches. Next add `00-anvil.conf` to explicitly set the old management policy and RSA-only host identity, then revalidate.
- Boot isolation plan: keep ESP unmounted at `/boot` during staging. Eventually mount ESP at `/efi`, stage files under `/efi/anvil`, bind that directory to new root `/boot`, and create a separate systemd-boot entry. Existing `arch.conf` remains default.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git or chat.

## Next action

1. If not already done, set the new root's password interactively: `sudo arch-chroot /mnt/anvil passwd notmikee`.
2. Add early `/etc/ssh/sshd_config.d/00-anvil.conf` with port 22, explicit RSA HostKey, root login disabled, MaxAuthTries 20, password auth on, pubkey auth off, keyboard-interactive off, PAM on.
3. Validate with `sshd -t` and inspect `sshd -T` using case-insensitive filtering; require all values to match the old host and only the RSA HostKey to be active.
4. Confirm the new account password is set. Copy the existing NetworkManager system profile into the staged root with root:root 0600; enable NetworkManager and sshd in the staged root; verify profile metadata without displaying secrets.
5. Inspect initramfs hooks and boot artifact layout, then prepare the isolated ESP directory and boot entry without changing the default.
6. Confirm a practical physical/automatic recovery route before any one-shot boot. No reboot/cutover yet.

## Acceptance pending

M0 is not accepted until SSH access, stable DHCP, and a credible recovery path from a failed headless boot are demonstrated. H0 first-boot validation is blocked by that gate.

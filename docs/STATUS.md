# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — inventory and recovery gate**. The clean root is staged under H0, but first boot remains blocked until SSH/network validation and a practical recovery route are confirmed.
- Repository: `Nemeth-Tamas/ANVIL`; default branch `master`. Read `AGENTS.md` and this file first in every new chat.
- Nimbus: Intel i7-11700 (8C/16T), 8 GB RAM, 3.8 GiB zram, 111.8 GB SSD. Existing OS is Arch; UEFI + systemd-boot; 1 GiB ESP; Btrfs.
- Existing Btrfs subvolumes: `@`, `@home`, `@snapshots`. Staged `@anvil-headless` is subvolume ID 261, mounted at `/mnt/anvil`; shared `@home` and `@snapshots` are mounted at `/mnt/anvil/home` and `/mnt/anvil/.snapshots`.
- Staged OS: minimal Arch installed with `base`, `linux`, `linux-lts`, Intel firmware/microcode, NetworkManager, wpa_supplicant, OpenSSH, sudo, zsh and diagnostics. Both initramfs images generated; current listing shows `fsck.btrfs` and the Btrfs udev rule but no `btrfs.ko` path, so root filesystem driver inclusion is not yet demonstrated and must be fixed/verified before boot. Fstab, `Europe/Budapest`, `en_US.UTF-8`, hostname `nimbus` configured. ESP has not been modified.
- Network: Intel AX201 (iwlwifi), system-level NetworkManager profile `Nemeth_home_5G` copied byte-for-byte into staged root with root:root mode 600. `NetworkManager.service` and `sshd.service` enabled in staged root. User confirms DHCP reservation. Staged `/etc/resolv.conf` is a regular 65-byte comments-only file; NetworkManager has no DNS override, so expected DHCP-provided DNS should be written by NetworkManager on association; verify after first boot. Live first-boot DHCP/DNS still untested. Ethernet currently has no carrier.
- Account: new root now has `notmikee` UID/GID 1000, supplementary `wheel` 998, `render` 987, `video` 983. Shared home remains owned 1000:1000 mode 700. `passwd -S notmikee` reports status `P` (password set).
- Sudo: `%wheel ALL=(ALL:ALL) ALL` configured in `/etc/sudoers.d/10-wheel`; `visudo -cf` passed.
- SSH identity: existing RSA host key copied into new root and fingerprint matched. Existing server uses port 22, password auth on, pubkey auth off, root login off, PAM on, MaxAuthTries 20. New root's config includes `/etc/ssh/sshd_config.d/*.conf`. `99-archlinux.conf` sets `KbdInteractiveAuthentication no`, `UsePAM yes`, and `PrintMotd no`; `20-systemd-userdb.conf` is a symlink to `/usr/lib/systemd/sshd_config.d/20-systemd-userdb.conf`. Staged `sshd -t` and `sshd -T` both exit 0. Effective defaults currently differ from the old host: MaxAuthTries 6, PermitRootLogin prohibit-password, PubkeyAuthentication yes, PasswordAuthentication yes, KbdInteractiveAuthentication no, UsePAM yes; default HostKey list includes RSA/ECDSA/Ed25519/MLDSA paths. Output is capitalized, explaining why the earlier lowercase grep returned no matches. Created `/etc/ssh/sshd_config.d/00-anvil.conf`; staged `sshd -t` passed and `sshd -T` confirms port 22, MaxAuthTries 20, PermitRootLogin no, PubkeyAuthentication no, PasswordAuthentication yes, KbdInteractiveAuthentication no, UsePAM yes, and exactly the existing RSA HostKey.
- Boot isolation plan: keep ESP unmounted at `/boot` during staging. Eventually mount ESP at `/efi`, stage files under `/efi/anvil`, bind that directory to new root `/boot`, and create a separate systemd-boot entry. Existing `arch.conf` remains default.
- Sensitive values (Wi-Fi credentials, IP/MAC, disk UUID inventory, SSH private keys) must never enter Git or chat.

## Next action

1. Confirm the staged account password is set (`passwd -S`); set interactively if needed.
2. Wi-Fi profile `Nemeth_home_5G` copied and byte-verified at `/mnt/anvil/etc/NetworkManager/system-connections/`, root:root mode 600; `NetworkManager.service` and `sshd.service` enabled in staged root.
3. Set staged default target to `multi-user.target`; enable `systemd-timesyncd.service`.
4. Add `btrfs` to mkinitcpio `MODULES`, rebuild both initramfs images, and verify each contains its matching `btrfs.ko` kernel module. Current images only show fsck/udev support, not the kernel driver.
5. Prepare isolated ESP layout under `/efi/anvil` with a bind mount to `/boot`; create a separate boot entry while preserving current default and entries.
6. Verify one-shot boot/recovery mechanism and confirm a practical physical recovery route before any boot attempt. No reboot/cutover yet.

## Acceptance pending

M0 is not accepted until SSH access, stable DHCP, and a credible recovery path from a failed headless boot are demonstrated. H0 first-boot validation is blocked by that gate.

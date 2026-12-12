# Headless Arch migration and reinstall plan

Status: **proposed; no host changes authorized or performed**.

## Goal

Turn Nimbus into a genuinely headless Arch appliance without attaching a monitor, keyboard, USB installer, or relying on a desktop session. The current Arch installation is the staging environment. Build a clean minimal root instead of surgically uninstalling desktop packages from the running system.

## Live first-pass findings (2026-12-12)

- Host: Arch Linux, Intel i7-11700, 8 cores / 16 threads, 8 GB RAM; about 6.4 GiB available at inspection; 3.8 GiB zram swap.
- One 111.8 GiB SSD. Partition 1: 1 GiB FAT32 ESP mounted at `/boot`, about 923 MiB free. Partition 2: 110.8 GiB Btrfs, about 99.9 GiB free.
- Current root mount: Btrfs subvolume `@`; `@home` is separately mounted. The unprivileged subvolume listing failed with permission denied; other subvolumes/snapshot layout are **not yet verified**.
- UEFI boot, systemd-boot 262.2, current entry `arch.conf`, Secure Boot disabled. Boot counting and one-shot entry support are available. `efibootmgr` is absent, but `bootctl` can inspect systemd-boot state.
- Network path is currently Wi-Fi (`wlo1`) with DHCP; wired `eno2` reports no carrier. SSH works and `sshd` plus NetworkManager are enabled. The exact NetworkManager profile scope/autoconnect and secret availability are not yet verified.
- Current OS boots to `graphical.target` with SDDM; the package database contains about 1,031 packages including the KDE/Wayland/Xorg/audio stack.
- Inventory was read-only. No host files, services, packages, network, boot entries or partitions were changed.

## Preferred method: staged Btrfs root

If privileged inspection confirms the layout and available space, create a new Btrfs subvolume (candidate: `@anvil-headless`) while the existing OS remains running. Keep `@`, `@home`, all snapshots and the current boot entry intact.

1. Complete M0 read-only inspection: full Btrfs subvolume list, `/etc/fstab`, `/boot/loader/loader.conf`, current entry files, kernel/initramfs paths, mount options and free-space accounting.
2. Establish the network recovery path. Current SSH uses Wi-Fi, not Ethernet. Verify the active Wi-Fi connection is a **system-level NetworkManager profile** with autoconnect enabled and that its credentials are stored in a root-readable system connection file (do not display or share secrets). If it is user/keyring-only, safely create/convert a system profile while preserving the current working connection, or connect Ethernet and test it before cutover. Prefer a DHCP reservation for the Wi-Fi MAC so the management address remains stable.
3. Verify SSH from a second device and confirm the exact login method. Keep the existing SSH host keys and authorized access available to the new root through a secure local copy; never put secrets in Git or chat.
4. Back up the current boot entries, loader configuration, fstab, NetworkManager profile (securely), SSH host keys and authorized access locally. Confirm the old root can still boot.
5. Create `@anvil-headless`; do not rename, overwrite, or delete existing subvolumes.
6. Use the existing Arch environment and official packages (`pacstrap`/`arch-chroot`) to build a minimal root with base, kernel, firmware, Btrfs tools, NetworkManager, OpenSSH, sudo and administration tools. No KDE/Plasma, SDDM, Xorg, Wayland desktop, Sunshine, audio stack or remote desktop.
7. Configure the new root's NetworkManager profile and SSH before boot. Ensure NetworkManager is enabled, Wi-Fi firmware is available, the correct interface can associate headlessly, DHCP and DNS work, and SSH starts on boot. Test the profile as far as possible without disconnecting the live host.
8. Generate a new initramfs with Btrfs root support. Stage the new kernel/initramfs under a unique directory on the existing ESP (for example `/boot/anvil/`) and create a separate systemd-boot entry with the Btrfs root UUID and `rootflags=subvol=@anvil-headless`. Do not overwrite the old kernel, initramfs or boot entry. Do not format the ESP or reinstall systemd-boot.
9. Keep the existing Arch entry as the default. Use a one-shot selection for the first new-root boot so the next normal boot returns to the old default unless we explicitly promote the new entry after successful remote validation. The precise one-shot/boot-count procedure must be confirmed against the installed systemd-boot version and rehearsed; do not rely on an untested automatic rollback claim.
10. Before cutover, user explicitly approves the exact command and timing and confirms a physical recovery option (power cycle/keyboard) if the new root boots but Wi-Fi/SSH does not. If no reliable recovery is available, do not perform a remote cutover.
11. After the approved first boot, connect from a second device and verify SSH, IP, root subvolume, kernel, NetworkManager autoconnect, DNS, clock, and reboot behavior. Only then consider making the new entry default.
12. Keep the old root and boot entry through an agreed validation period. Remove old desktop packages or delete the old root only after multiple successful reboots and explicit user approval.

## Why this is preferred

The existing disk has substantial reported free space, and the ESP has room for a second kernel/initramfs. A second Btrfs root can potentially be built without overwriting the running installation and can preserve the old root as rollback. This remains conditional on privileged subvolume/fstab inspection, Wi-Fi profile availability, and a real recovery route. The user mentioned a possible spare 240 GB SSD, but its existence and health are unverified and it is not required for this plan.

## Stop conditions

Do not proceed if:

- Root is not Btrfs, or the subvolume/mount layout is not understood.
- Btrfs snapshots or other subvolumes would be overwritten or mounted incorrectly.
- ESP/bootloader arrangement cannot safely hold a second kernel/initramfs and entry.
- Staging would consume required Btrfs free-space headroom.
- Wi-Fi cannot be configured as a system-level autoconnect profile and Ethernet is unavailable.
- The management address/SSH authentication cannot be reproduced.
- There is no practical recovery path for a boot that fails before SSH becomes available.
- Current root or boot files are unhealthy, or backup/recovery state is unclear.

If staging is unsafe, stop and evaluate the verified spare SSD or another recovery approach. Do not improvise remote `kexec`, repartition, format, or in-place root overwrite as a shortcut.

## Minimal target service set

- Arch base, kernel, firmware, Btrfs utilities
- NetworkManager, Wi-Fi support/firmware, resolver and time synchronization
- OpenSSH and a non-root administrative user
- sudo, git, basic diagnostics and required storage utilities
- systemd/cgroup v2 support

Everything else is opt-in. The final host has no graphical target, display manager, desktop, Sunshine or permanent VM.

## Next read-only inspection

Run the following on Nimbus. These commands inspect configuration only; **do not paste Wi-Fi secrets**. The first block uses sudo only to read protected Btrfs/boot files.

```bash
echo '=== BTRFS SUBVOLUMES ==='
sudo btrfs subvolume list -t /

echo '=== FSTAB ==='
cat /etc/fstab

echo '=== SYSTEMD-BOOT LOADER CONFIG ==='
sudo sed -n '1,160p' /boot/loader/loader.conf

echo '=== SYSTEMD-BOOT ENTRIES ==='
sudo find /boot/loader/entries -maxdepth 1 -type f -printf '%f\n'
sudo sh -c 'for f in /boot/loader/entries/*.conf; do echo "--- $f"; sed -n "1,160p" "$f"; done'

echo '=== MOUNTS ==='
findmnt -R / -o TARGET,SOURCE,FSTYPE,OPTIONS

echo '=== NETWORKMANAGER PROFILES (NO SECRETS) ==='
nmcli -f NAME,TYPE,DEVICE,AUTOCONNECT connection show
WIFI_CONN="$(nmcli -g GENERAL.CONNECTION device show wlo1)"
printf 'Active Wi-Fi profile: %s\n' "$WIFI_CONN"
nmcli -f connection.id,connection.type,connection.interface-name,connection.autoconnect,connection.permissions,ipv4.method,ipv4.addresses,ipv4.gateway connection show "$WIFI_CONN"

echo '=== SYSTEM CONNECTION FILE METADATA (NO CONTENTS) ==='
sudo find /etc/NetworkManager/system-connections -maxdepth 1 -type f -printf '%f %m %u:%g\n' 2>/dev/null
```

If `WIFI_CONN` is empty, stop and report that rather than running the final `nmcli` command with an empty name. Review the output and redact SSIDs/profile names if desired. Do not run `pacstrap`, create subvolumes, edit boot files, uninstall packages or reboot yet.

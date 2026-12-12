# Headless Arch migration and reinstall plan

Status: **proposed; no host changes authorized or performed**.

## Goal

Turn Nimbus into a genuinely headless Arch appliance without attaching a monitor, keyboard, USB installer, or relying on a desktop session. The current Arch installation is the staging environment. Remove the desktop stack by replacing the OS root with a clean minimal installation, not by blindly uninstalling packages from the running system.

## Preferred method: staged Btrfs root

Prior context suggests the current system uses Btrfs subvolumes `@`, `@home`, and `@snapshots`, plus systemd-boot. These facts must be confirmed on the live machine before using this method.

If the live layout supports it and enough space is available:

1. Complete M0 inventory. Confirm UEFI mode, actual bootloader, ESP mountpoint and free space, root filesystem/device UUID, Btrfs subvolume layout, kernel/initramfs paths, network interface/configuration, SSH access, and available disk space.
2. Verify SSH from a second device on the same trusted network. Record the exact working address and ensure it is stable (static address or DHCP reservation) before rebooting.
3. Back up the current boot entries, relevant network configuration, SSH host keys and authorized access locally. Secrets must never enter Git or chat. Confirm the old root can still boot.
4. Create a new Btrfs subvolume for the clean root (candidate name: `@anvil-headless`). Do not rename, overwrite, or delete the current `@` root or `@home`.
5. Use the existing Arch environment and official Arch packages (`pacstrap`/`arch-chroot`) to build a minimal root with only the required base, kernel, firmware, Btrfs tools, networking, SSH, and administration tools. No KDE/Plasma, SDDM, Xorg, Wayland desktop, Sunshine, audio stack, or remote desktop.
6. Configure a verified network path and SSH access in the new root. Preserve the current management address and working authentication method where possible; do not guess interface names, gateways, or credentials.
7. Generate the new initramfs with Btrfs root support. Stage the new kernel/initramfs under a separate directory on the existing ESP and create a separate bootloader entry. Do not overwrite the old kernel, initramfs, or boot entry. Do not format the ESP or run `bootctl install` unless inventory proves it is necessary and the user explicitly approves.
8. Prepare and rehearse a rollback path to the original root. A boot counter or one-shot entry alone is not sufficient if a failed boot leaves the machine unreachable; the rollback mechanism must be tested, including network/SSH failure cases.
9. Only after the user approves the cutover, boot the new root once. From a second device, verify SSH, IP address, root subvolume, kernel, networking, DNS, clock, and reboot behavior.
10. Keep the old root and its boot entry intact through an agreed validation period. Delete old desktop packages or the old root only after the new system has survived multiple reboots and the user explicitly approves cleanup.

## Why this is preferred

A separate Btrfs root can be built while the current OS remains operational. It avoids overwriting the running root and can preserve the old installation as a rollback target. It also avoids needing a USB installer or a persistent VM. The exact feasibility depends on the real partition layout and free space; it is not guaranteed by the remembered configuration.

## Stop conditions

Do not proceed with the staged-root method if any of these apply:

- Root is not Btrfs, or the expected subvolume layout is absent and no equally safe target is available.
- The ESP/bootloader arrangement cannot safely hold a second kernel/initramfs and entry.
- Free space is insufficient to stage the new root while retaining operating headroom.
- The management IP or SSH authentication cannot be reproduced and verified.
- There is no tested recovery path for a boot that fails before SSH becomes available.
- The current root or boot files are already unhealthy, or backup/recovery state is unclear.

If staging on the existing disk is not safe, evaluate a verified spare SSD (if one is actually available) or a network-boot/recovery approach. Do not improvise a remote `kexec`, repartition, format, or in-place root overwrite as a shortcut.

## Minimal target service set

The exact packages and network stack are selected after inventory. Expected categories only:

- Arch base, kernel, firmware, Btrfs utilities
- OpenSSH and a non-root administrative user
- One network manager (`systemd-networkd` or NetworkManager), resolver and time synchronization
- sudo, git, basic diagnostics, and required storage utilities
- cgroup v2/systemd support

Everything else is opt-in. The final host has no graphical target, display manager, desktop, Sunshine, or permanent VM.

## User action for M0

Run `bash scripts/headless-preflight.sh` from the repository checkout on Nimbus and share the reviewed output. No root privileges are required for the script; some optional diagnostics may be unavailable to an unprivileged user. Separately test SSH from another device. This is inventory only and does not change the host.

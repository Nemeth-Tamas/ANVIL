# Headless Arch migration and reinstall plan

Status: **COMPLETE — ANVIL is the permanent headless Nimbus OS; post-boot validation, persistent boot-default selection, Zsh restoration, and user-approved old-root/legacy-boot cleanup all completed.**

## Goal

Historical goal (completed): turn Nimbus into a genuinely headless Arch appliance without attaching a monitor, keyboard, USB installer, or relying on a desktop session. A clean minimal root was staged and promoted; the original Arch root was subsequently removed.

## Live first-pass findings (2026-12-12)

- Host: Arch Linux, Intel i7-11700, 8 cores / 16 threads, 8 GB RAM; about 6.4 GiB available at inspection; 3.8 GiB zram swap.
- One 111.8 GiB SSD. Partition 1: 1 GiB FAT32 ESP mounted at `/boot`, about 923 MiB free. Partition 2: 110.8 GiB Btrfs, about 99.9 GiB free.
- Verified Btrfs subvolumes: `@` (root), `@home`, `@snapshots`, plus `var/lib/portables` and `var/lib/machines` nested under `@`. No child snapshot subvolumes appeared in the listing.
- UEFI boot, systemd-boot 262.2, current entry `arch.conf`, Secure Boot disabled. Boot counting and one-shot entry support are available. `efibootmgr` is absent, but `bootctl` can inspect systemd-boot state.
- Network path is currently Wi-Fi (`wlo1`) with DHCP; wired `eno2` reports no carrier. SSH works and `sshd` plus NetworkManager are enabled. The active `Nemeth_home_5G` profile has autoconnect enabled and unrestricted connection permissions (`--`). Its file is in `/etc/NetworkManager/system-connections`, owned by root with mode `600`, confirming a system-level profile. Its secret was not displayed. Wi-Fi hardware is Intel AX201 (PCI 8086:43f0), kernel driver `iwlwifi`; the current host has `linux-firmware-intel` installed. User confirms a DHCP reservation for Nimbus. The clean root must include the driver, firmware and a wireless supplicant.
- Current OS boots to `graphical.target` with SDDM; the package database contains about 1,031 packages including the KDE/Wayland/Xorg/audio stack.
- Inventory was read-only. No host files, services, packages, network, boot entries or partitions were changed.

## Preferred method: staged Btrfs root

If privileged inspection confirms the layout and available space, create a new Btrfs subvolume (`@anvil-headless`) while the existing OS remains running. This was created successfully on 2026-12-12 as subvolume ID 261 and mounted at `/mnt/anvil`. Keep `@`, `@home`, `@snapshots` and the current boot entry intact.

1. Btrfs subvolumes, `/etc/fstab`, `/boot/loader/loader.conf`, and current entry files have been inspected. Wi-Fi chipset/driver and firmware package are identified, and the user confirms a DHCP reservation. The previous boot-artifact check did not run because zsh could not expand a glob into the root-only `/boot`; the filtered SSH configuration command returned no lines. Re-run the corrected checks below.
2. The system-level NetworkManager Wi-Fi profile is verified: autoconnect enabled, unrestricted permissions, root-owned mode-600 file. Copy it into the new root with root ownership and mode 600 without printing its secret. Verify the Wi-Fi chipset/driver and install its required firmware in the new root. Arrange a DHCP reservation for Nimbus's Wi-Fi MAC (or otherwise guarantee a known management address) before cutover.
3. Verify SSH from a second device and confirm the exact login method. Keep the existing SSH host keys and authorized access available to the new root through a secure local copy; never put secrets in Git or chat.
4. Back up the current boot entries, loader configuration, fstab, NetworkManager profile (securely), SSH host keys and authorized access locally. Confirm the old root can still boot.
5. **Completed:** create `@anvil-headless`; subvolume ID 261 is mounted at `/mnt/anvil`. No existing subvolume was renamed, overwritten or deleted.
6. **Completed, pending verification:** `@home` and `@snapshots` were mounted into the staged root in the preceding step. Host-side `arch-install-scripts` was installed and `pacstrap -K` was run for a minimal root including `base`, `linux`, `linux-lts`, `linux-firmware-intel`, `intel-ucode`, `btrfs-progs`, `networkmanager`, `wpa_supplicant`, `openssh`, `sudo`, `zsh`, `git`, `nano`, `iw`, `ethtool` and `pciutils`. The supplied transcript shows all 181 packages installed and both standard/LTS initramfs images generated successfully. Two mirror timeout messages were followed by successful key/integrity checks. `sd-vconsole` default-value and Perl locale warnings are non-fatal configuration warnings. User subsequently verified the target package database and all three mountpoints individually: `@anvil-headless` (subvolid 261) at `/mnt/anvil`, `@home` (subvolid 257) at `/mnt/anvil/home`, and `@snapshots` (subvolid 258) at `/mnt/anvil/.snapshots`. All expected packages are present. Next, preview and inspect generated fstab and the target `/boot` contents. **Do not mount the ESP at `/boot` during pacstrap**, because that would overwrite the existing system's kernel/initramfs names. No KDE/Plasma, SDDM, Xorg, Wayland desktop, Sunshine, audio stack or remote desktop.
7. Configure the new root's NetworkManager profile and SSH before boot. Ensure NetworkManager is enabled, Wi-Fi firmware is available, the correct interface can associate headlessly, DHCP and DNS work, and SSH starts on boot. Test the profile as far as possible without disconnecting the live host.
8. Keep the ESP isolated from the existing `/boot` paths. Proposed new-root layout: mount the existing ESP at `/efi`, create `/efi/anvil`, and bind-mount `/efi/anvil` to `/boot` in the new root. This lets Arch kernel/mkinitcpio updates write only inside the dedicated `/anvil/` ESP directory. The systemd-boot entry will reference `/anvil/vmlinuz-linux` and `/anvil/initramfs-linux.img` (plus Intel microcode). Create the entry under `/efi/loader/entries/`; do not overwrite existing kernel/initramfs files, `arch.conf`, `arch-lts.conf`, or `loader.conf`. Do not format the ESP or reinstall systemd-boot. Confirm actual kernel preset paths before enabling this mount layout.
9. Keep the existing Arch entry as the default. Use a one-shot selection for the first new-root boot so the next normal boot returns to the old default unless we explicitly promote the new entry after successful remote validation. The precise one-shot/boot-count procedure must be confirmed against the installed systemd-boot version and rehearsed; do not rely on an untested automatic rollback claim.
10. Before cutover, user explicitly approves the exact command and timing and confirms a physical recovery option (power cycle/keyboard) if the new root boots but Wi-Fi/SSH does not. If no reliable recovery is available, do not perform a remote cutover.
11. After the approved first boot, connect from a second device and verify SSH, IP, root subvolume, kernel, NetworkManager autoconnect, DNS, clock, and reboot behavior. Only then consider making the new entry default.
12. Keep the old root and boot entry through an agreed validation period. Remove old desktop packages or delete the old root only after multiple successful reboots and explicit user approval.

## Why this is preferred

The existing disk has substantial reported free space, and the ESP has room for a second kernel/initramfs. A second Btrfs root can potentially be built without overwriting the running installation and can preserve the old root as rollback. The Btrfs layout and system-level Wi-Fi profile are verified. The `@anvil-headless` staging subvolume has been created and populated with the minimal package set; existing boot files remain untouched. Remaining conditions are target mount/fstab verification, timezone/locale/hostname/user setup, Wi-Fi and SSH identity/access setup, isolated boot-artifact staging, stable addressing, and a real recovery route. The user mentioned a possible spare 240 GB SSD, but its existence and health are unverified and it is not required for this plan.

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

## Remaining read-only checks

Run these commands and share the output. They do not change configuration and do not display Wi-Fi secrets.

```bash
echo '=== WIFI CHIPSET AND DRIVER ==='
lspci -nnk | grep -A4 -Ei 'network controller|wireless|ethernet controller'
readlink -f /sys/class/net/wlo1/device/driver
ethtool -i wlo1 2>/dev/null || true

echo '=== KERNEL / FIRMWARE PACKAGES ==='
pacman -Q | grep -E '^(linux|linux-lts|linux-firmware|intel-ucode|networkmanager|openssh|sudo)( |-)'

echo '=== BOOT ARTIFACTS ==='
ls -lh /boot/vmlinuz-* /boot/initramfs-*.img
bootctl list --no-pager

echo '=== SSH EFFECTIVE SETTINGS ==='
sudo sshd -T | grep -E '^(port|listenaddress|passwordauthentication|pubkeyauthentication|permitrootlogin|authorizedkeysfile|maxauthtries) '

echo '=== USER IDENTITY AND GROUPS ==='
id notmikee
getent passwd notmikee
getent group wheel

echo '=== NETWORKMANAGER SERVICE ==='
systemctl is-enabled NetworkManager
systemctl is-active NetworkManager
```

Do not paste `/etc/shadow`, private keys, Wi-Fi profile contents, or any secret. Also confirm whether `192.168.1.43` is reserved for Nimbus's Wi-Fi MAC in the router's DHCP configuration. Do not change router configuration as part of this inspection.

## Corrected final read-only checks

The previous boot-artifact command ran as an unprivileged user under zsh, so its glob could not traverse the root-only ESP mount. Use explicit `sudo` and `find` instead. The previous filtered SSH command returned no lines, so capture its error/output before filtering.

```bash
echo '=== ESP CONTENTS ==='
sudo find /boot -maxdepth 3 -type f -printf '%p %s bytes\n' | sort

echo '=== SYSTEMD-BOOT ENTRIES ==='
sudo bootctl list --no-pager
sudo find /boot/loader/entries -maxdepth 1 -type f -name '*.conf' -printf '%f\n'

echo '=== SSH EFFECTIVE SETTINGS ==='
sudo /usr/bin/sshd -T 2>&1 | grep -E '^(port|listenaddress|passwordauthentication|pubkeyauthentication|permitrootlogin|authorizedkeysfile|maxauthtries)( |$)' || true

echo '=== SSH HOST KEY FILE METADATA (NO KEY CONTENTS) ==='
sudo find /etc/ssh -maxdepth 1 -type f -name 'ssh_host_*' -printf '%f %m %u:%g\n' | sort

echo '=== WIFI SUPPLICANT ==='
pacman -Q wpa_supplicant iwd 2>&1 || true

echo '=== INITRAMFS CONFIG ==='
grep -E '^(MODULES|HOOKS)=' /etc/mkinitcpio.conf
pacman -Q arch-install-scripts
```

The user identity is `notmikee`, UID/GID 1000, in `wheel`, with shell `/usr/bin/zsh`. Install zsh in the new root if preserving that shell. Do not display private SSH keys, password hashes, Wi-Fi profile contents or any credentials.


## Staging subvolume result (2026-12-12)

- Command completed successfully: Btrfs top-level mounted temporarily, subvolume `@anvil-headless` created, top-level unmounted, new subvolume mounted at `/mnt/anvil`.
- Subvolume ID: 261. Btrfs filesystem has about 100 GiB available.
- No existing subvolume, EFI file, boot entry, package, service or network setting was changed.
- Next package installation must keep the existing ESP unmounted at first. The new root's kernel files will initially be generated under its own Btrfs `/boot`; they will be transferred into a dedicated ESP directory only after their actual paths and sizes are inspected.


## Host-side bootstrap tooling blocker (2026-12-12)

- Both shared subvolumes were mounted successfully into `/mnt/anvil`.
- `pacstrap` invocation returned `bash: pacstrap: command not found`; this is a missing host-side installation tool, not a failure of the staged Btrfs filesystem. No pacstrap operation began.
- On the existing Arch host, install `arch-install-scripts` using `sudo pacman -S --needed arch-install-scripts`. Verify `command -v pacstrap arch-chroot genfstab` before retrying. Do not rerun the mount commands unnecessarily; check with `findmnt /mnt/anvil /mnt/anvil/home /mnt/anvil/.snapshots` first.
- ArchWiki documents `arch-install-scripts` as the required tooling for bootstrapping from an existing Arch installation.


## Minimal package installation result (2026-12-12)

- Host-side `arch-install-scripts` installed; `pacstrap`, `arch-chroot`, and `genfstab` resolved under `/usr/bin`.
- `pacstrap -K /mnt/anvil` ran with the intended base/headless package set. The transcript shows all 181 packages installed, both `linux` and `linux-lts` initramfs images generated successfully, and all 17 post-transaction hooks reached the final locale check.
- Two download-timeout messages from one mirror for `diffutils` and `gpgme` were followed by successful key, integrity, conflict and disk-space checks. No package-integrity failure is shown.
- Non-fatal warnings: missing `/etc/vconsole.conf` uses defaults; Perl reports `en_US.UTF-8` not generated yet. Configure these in the new root.
- The transcript's `findmnt /mnt/anvil /mnt/anvil/home /mnt/anvil/.snapshots` displayed no output. Recheck each exact mountpoint separately before running `genfstab`; do not infer mount state from that multi-argument invocation.
- The ESP was intentionally not mounted during pacstrap. Kernel and initramfs artifacts were generated under the staged root's own `/boot`; the existing ESP and current boot entries were not touched.


## Staged mount and package verification (2026-12-12)

- Target package database verified: `base 3-3`, `linux 7.3.8.arch1-1`, `linux-lts 6.18.67-1`, `linux-firmware-intel 20261124-1`, `networkmanager 1.58.1-3`, `wpa_supplicant 2:2.12-2`, and `openssh 10.6p2-1`.
- Exact mountpoints verified individually: `/mnt/anvil` → Btrfs `@anvil-headless`, subvolume ID 261; `/mnt/anvil/home` → `@home`, subvolume ID 257; `/mnt/anvil/.snapshots` → `@snapshots`, subvolume ID 258.
- Next: inspect `genfstab -U /mnt/anvil` output and staged `/boot` contents before writing the new root's fstab or configuring boot artifacts. The ESP remains unmounted inside the staged root.


## Fstab preview verified (2026-12-12)

- `genfstab -U /mnt/anvil` preview contains exactly the expected Btrfs mounts: `/` → `@anvil-headless`, `/home` → `@home`, and `/.snapshots` → `@snapshots`.
- The ESP is correctly absent because it is not mounted in the staged root yet. The staged `/etc/fstab` currently contains only the generated Arch header, ready to be populated.
- Next write the generated fstab and configure `Europe/Budapest`, `en_US.UTF-8`, and hostname `nimbus`. Then inspect home ownership, group IDs and current SSH effective settings before creating the account and transferring authentication material.


## Base system configuration completed (2026-12-12)

- Generated `/mnt/anvil/etc/fstab` successfully with exactly three Btrfs entries: `/` → `@anvil-headless`, `/home` → `@home`, and `/.snapshots` → `@snapshots`. No ESP entry was added.
- Configured `/mnt/anvil/etc/localtime` to `/usr/share/zoneinfo/Europe/Budapest`.
- Enabled `en_US.UTF-8 UTF-8` in the staged `/etc/locale.gen`, ran `locale-gen` successfully, and wrote `LANG=en_US.UTF-8` to `/etc/locale.conf`.
- Set staged hostname to `nimbus` and populated `/etc/hosts`.
- Next: read-only audit of existing `/home/notmikee` ownership and SSH directory metadata, old host's effective sshd configuration and host-key metadata, and group IDs in the old/new roots. Then create matching account and arrange SSH authentication without exposing secrets. ESP remains unmounted and no boot files were changed.


## Existing account and SSH audit (2026-12-12)

- Existing account: `notmikee`, UID/GID 1000, shell `/usr/bin/zsh`; supplementary groups: `wheel` 998, `render` 987, `video` 983.
- Shared `/home/notmikee` is owned by UID:GID 1000:1000, mode 0700. No `.ssh` directory exists; current SSH access is password-based.
- Existing sshd effective configuration: port 22, `PermitRootLogin no`, `PasswordAuthentication yes`, `PubkeyAuthentication no`, `UsePAM yes`, `MaxAuthTries 20`; effective HostKey list includes `/etc/ssh/ssh_host_rsa_key` only.
- Existing host contains RSA, ECDSA, Ed25519 and MLDSA+Ed25519 host-key pairs (private mode 0600, public mode 0644). Target root currently has no SSH host keys. Preserve the active RSA key in the new root to avoid changing the server identity; other key pairs can also be copied for later use, but configure RSA as the active host key initially to match the old server.
- Target already has `wheel` GID 998, `render` GID 987 and `video` GID 983. It has no GID 1000 primary group or `notmikee` user.
- Next: create `notmikee` primary group GID 1000 and user UID 1000 with supplementary groups `wheel,render,video`, using `useradd -M` so the existing shared home is neither recreated nor chowned. Enable standard passworded sudo for `%wheel`. Set the account password interactively (use the current SSH password if continuity is desired; never paste it into chat). Copy existing SSH host keys locally, mode-preserving, and explicitly configure the RSA host key plus password-based login. Inspect target sshd Include handling before selecting a drop-in.


## Account and SSH identity configuration (2026-12-12)

- Created primary group `notmikee` GID 1000 and user `notmikee` UID 1000, shell `/usr/bin/zsh`, supplementary groups `wheel`, `render`, `video`. Used `useradd -M`; existing shared home was not recreated or chowned. Verified it remains owner 1000:1000, mode 0700.
- Added `%wheel ALL=(ALL:ALL) ALL` in `/etc/sudoers.d/10-wheel`; `visudo -cf` passed.
- Copied the existing active RSA SSH host private/public key pair to the staged root with mode 0600/0644 and verified matching fingerprints. No key material entered Git or chat.
- New `sshd_config` includes `/etc/ssh/sshd_config.d/*.conf`; the inspection found one drop-in directive `UsePAM yes`. Need inspect exact drop-in filename/content and effective settings before adding an early `00-anvil.conf`.
- Password command was given separately but is not present in the submitted output; do not assume the account password has been set. Run `sudo arch-chroot /mnt/anvil passwd notmikee` interactively if not already completed.
- Next: set/confirm password, inspect drop-in list, configure staged sshd to match existing port 22/password auth/PAM/MaxAuthTries 20/root-login disabled/public-key auth disabled, validate with `sshd -t` and `sshd -T`. Then copy the NetworkManager Wi-Fi profile securely and enable services.


## Staged SSH configuration inspection (2026-12-12)

- Main staged `sshd_config` includes `/etc/ssh/sshd_config.d/*.conf` at the top. Other active directives shown in the main file are `AuthorizedKeysFile .ssh/authorized_keys` and the SFTP subsystem.
- The regular-file listing showed `99-archlinux.conf`, whose content sets `KbdInteractiveAuthentication no`, `UsePAM yes`, and `PrintMotd no`.
- The shell glob also displayed `20-systemd-userdb.conf`, containing `AuthorizedKeysCommand /usr/bin/userdbctl ssh-authorized-keys %u` and its root command user. It was omitted from `find -type f`; likely a symlink, but confirm with `ls -la` and `readlink -f`.
- The filtered `arch-chroot ... sshd -T | grep ...` produced no matching output. This is not a pass. Run `sshd -t` and unfiltered `sshd -T -f /etc/ssh/sshd_config` inside the staged root, capturing stderr and exit status. Do not mask errors with grep.
- Once parsing succeeds, add `00-anvil.conf` so its values are read before Arch's `99-archlinux.conf`: port 22, explicit RSA HostKey, root login disabled, MaxAuthTries 20, password authentication enabled, public-key authentication disabled, keyboard-interactive disabled, PAM enabled.


## Staged SSH parser baseline validated (2026-12-12)

- Confirmed `20-systemd-userdb.conf` is a symlink to `/usr/lib/systemd/sshd_config.d/20-systemd-userdb.conf`; it enables the systemd user database authorized-key command. Retain the package-provided symlink.
- Staged `sshd -t -f /etc/ssh/sshd_config` and `sshd -T -f /etc/ssh/sshd_config` both exited 0 with no stderr.
- Current staged effective baseline: port 22, MaxAuthTries 6, PermitRootLogin prohibit-password, PubkeyAuthentication yes, PasswordAuthentication yes, KbdInteractiveAuthentication no, UsePAM yes. It also lists default host key paths for RSA, ECDSA, Ed25519 and MLDSA+Ed25519; only the RSA private/public pair has been copied so far.
- The previous grep produced no output because the `sshd -T` output in this environment has capitalized directive names. Use `grep -iE` or inspect with `awk tolower($1)`.
- Next create `00-anvil.conf` (lexically before the package drop-ins) to set port 22, RSA HostKey only, `PermitRootLogin no`, `MaxAuthTries 20`, `PasswordAuthentication yes`, `PubkeyAuthentication no`, `KbdInteractiveAuthentication no`, and `UsePAM yes`; then re-run syntax/effective validation.


## SSH and Wi-Fi staged configuration complete (2026-12-12)

- Added `/mnt/anvil/etc/ssh/sshd_config.d/00-anvil.conf` with port 22, RSA-only host key, `PermitRootLogin no`, `MaxAuthTries 20`, `PasswordAuthentication yes`, `PubkeyAuthentication no`, `KbdInteractiveAuthentication no`, and `UsePAM yes`.
- Staged SSH syntax validation passed. Effective `sshd -T` output exactly confirmed the intended settings and one HostKey path (`/etc/ssh/ssh_host_rsa_key`).
- Active host Wi-Fi profile `Nemeth_home_5G` was identified on `wlo1`; autoconnect yes, IPv4 method auto (DHCP), permissions unrestricted. The matching root-owned mode-600 NetworkManager profile was copied byte-for-byte into the staged root. Secret was not displayed.
- Enabled `NetworkManager.service` and `sshd.service` in the staged root; systemd created the NetworkManager dispatcher and wait-online dependencies. This does not start/alter services on the currently running old root.
- Resolver file in staged root is a regular file, 65 bytes, dated Oct 12 2025; contents have not yet been inspected. Inspect nameserver/search lines with values redacted. Also inspect target NetworkManager DNS manager config and decide whether NetworkManager should manage `/etc/resolv.conf` or use a runtime symlink.
- Next read-only checks: target default systemd target, password status, resolver file sanitized, NetworkManager config, systemd-timesyncd availability, mkinitcpio config/presets and initramfs contents (confirm Btrfs support). Then prepare isolated ESP staging and boot entry.


## Final pre-boot checks (2026-12-12)

- Staged `passwd -S notmikee` reports `P`, confirming a password hash is set (no hash exposed).
- Staged default target currently resolves to `graphical.target`; change it to `multi-user.target` before first boot. No desktop packages are installed in the target; the target symlink still needs correction.
- `systemd-timesyncd.service` unit is available; enable it in the staged root.
- Staged `/etc/resolv.conf` is a regular 65-byte comments-only file. No NetworkManager `dns`, `rc-manager`, or `wifi.backend` overrides were found. Leave DNS dynamic rather than hard-coding a resolver; NetworkManager should populate resolver data from DHCP when the Wi-Fi connection activates. Verify `/etc/resolv.conf` after first boot.
- mkinitcpio uses `HOOKS=(base systemd autodetect microcode modconf kms keyboard sd-vconsole block filesystems fsck)` and both kernel presets exist. The initial `lsinitcpio` grep found `fsck.btrfs` and `64-btrfs.rules` in each image but did not show a `btrfs.ko` kernel module. This is insufficient to prove the Btrfs root driver is available in initramfs. Explicitly set `MODULES=(btrfs)`, rebuild both presets, and confirm each resulting image contains the matching kernel-version `btrfs.ko*` before copying boot artifacts to the ESP.


## Corrected Btrfs verification and headless target (2026-12-12)

- Initial preflight incorrectly treated absence of `btrfs.ko` as missing support. Verified each kernel's `modules.builtin`: Btrfs is built into both `6.18.67-1-lts` and `7.3.8-arch1-1`. Do not add `MODULES=(btrfs)`; no initramfs rebuild was necessary for Btrfs.
- Staged default target changed to `multi-user.target`.
- Enabled `systemd-timesyncd.service`; it, `NetworkManager.service`, and `sshd.service` all report enabled.
- Both kernels and their initramfs images already exist in staged `/boot`; ESP has not yet been modified.
- Next: re-audit ESP/systemd-boot and artifact sizes, then copy both kernel variants and Intel microcode under ESP `/anvil/`; add separate ANVIL boot entries without changing existing Arch entries or persistent default. Add staged fstab mounts for ESP at `/efi` and bind `/efi/anvil` to `/boot`. Verify one-shot boot and physical recovery before any reboot.


## Isolated EFI deployment completed (2026-12-12)

- Re-audited the live ESP and systemd-boot 262.2. Existing persistent default is `arch.conf`; `arch.conf` and `arch-lts.conf` are present. One-shot entry selection is supported.
- Confirmed AHCI, libata and sd_mod are built into both staged kernels; no storage-module injection or initramfs rebuild is required.
- Copied `vmlinuz-linux`, `initramfs-linux.img`, `vmlinuz-linux-lts`, `initramfs-linux-lts.img`, and `intel-ucode.img` into ESP `/anvil/`; all five copies were compared byte-for-byte with staged sources.
- Created `/loader/entries/anvil.conf` and `anvil-lts.conf`. `bootctl list` recognizes both entries and reports expected `/anvil/` artifact paths and `rootflags=subvol=@anvil-headless`.
- Appended staged fstab entries mounting the ESP at `/efi` and bind-mounting `/efi/anvil` at `/boot`. Mounted both paths under `/mnt/anvil` and verified the expected kernel/initramfs files through the bind mount.
- Verified hashes of existing `loader.conf`, `arch.conf`, and `arch-lts.conf` remained unchanged; persistent default remains `arch.conf`. ESP has 825 MiB available after staging.
- Do not set the one-shot entry or reboot until the user confirms practical physical recovery access and explicitly approves the cutover. After approval, use `bootctl set-oneshot anvil.conf`; verify the persistent default remains `arch.conf` before reboot. Validate SSH/network and rollback after boot.


## First boot succeeded (2026-12-12)

- ANVIL booted successfully through the one-shot `anvil.conf` entry. Host reports Arch Linux, hostname `nimbus`, kernel `7.3.8-arch1-1`, and root Btrfs subvolume `@anvil-headless`.
- Fresh SSH login from Windows to the DHCP reservation succeeded. The RSA fingerprint matched the previously known Nimbus identity; `sshd` is active and listening on port 22.
- `systemctl --failed` returned zero loaded failed units. First-boot `free -h` showed approximately 496 MiB used and 7.0 GiB available.
- First-boot swap report is zero. The old installation had 3.8 GiB zram; add a modest zram configuration before heavy Rescue/Forge workloads.
- Shared `/home/notmikee/.zshrc` attempts to invoke `fzf`, `zoxide`, `starship`, and source zsh autosuggestions/syntax-highlighting files. Those packages are not installed in the minimal root, producing harmless interactive-shell warnings. Decide to install the referenced packages or make the config conditional; do not overwrite shared dotfiles blindly.
- Still verify live `/efi` and `/boot` mount sources, DNS, NTP synchronization, and persistent systemd-boot default. Then test a one-shot boot to the preserved old `arch.conf` root and return to ANVIL. User confirms physical power-button access.


## Live post-boot verification (2026-12-12)

- Verified `multi-user.target`, root `@anvil-headless`, shared `@home`, ESP at `/efi`, and isolated ESP subdirectory `/anvil` bind-mounted at `/boot`.
- Mount options include `fmask=0077,dmask=0077`; this intentionally restricts ESP access to root. The unprivileged `bootctl status` permission errors are expected under these masks. Use `sudo bootctl status` and `sudo bootctl list`; do not relax ESP permissions.
- NetworkManager reports Wi-Fi connected to `Nemeth_home_5G` and DHCP-provided DNS servers. Addresses are omitted from this repository.
- `timedatectl` reports Europe/Budapest, NTP active and system clock synchronized.
- `systemctl --failed` reports zero loaded failed units.
- `cat /etc/resolv.conf` was intercepted by the shared zsh alias and attempted to execute missing `bat`. Use `/usr/bin/cat /etc/resolv.conf` or install the `bat` package alongside the other shared shell dependencies.
- No active swap is configured. Restore a 4 GiB zram swap device with zstd and priority 100 before heavy jobs.
- Next: inspect bootloader state as root, configure zram and shell dependencies, then demonstrate one-shot rollback to the preserved old Arch entry and return to ANVIL.


## Resource and user-preference closeout (2026-12-12)

- User explicitly waives the old-Arch rollback test and wants ANVIL to be the permanent Nimbus OS. Last observed bootloader state: current entry `anvil.conf`, persistent default still `arch.conf`. Set persistent default to `anvil.conf`; verify and perform one ordinary reboot before any deletion of the old `@` subvolume or legacy EFI entries.
- Restored compressed swap: `zram-generator` config `/etc/systemd/zram-generator.conf` sets 4096 MiB, zstd, priority 100. Verified active `/dev/zram0`, 4 GiB, 0 used, priority 100.
- Preserve the shared Zsh setup. Install `fzf`, `zoxide`, `starship`, `zsh-autosuggestions`, `zsh-syntax-highlighting`, `zsh-completions`, and `bat` (the existing `cat` alias target); inspect the current `.zshrc` for `fpath`/ `compinit` and plugin ordering rather than replacing it.


## Final migration and cleanup outcome (2026-12-12)

This final section supersedes earlier planning text that says to preserve the old root or perform a rollback test.

- ANVIL booted from Btrfs subvolume `@anvil-headless`, accepted independent SSH, and survived an ordinary reboot. Its persistent systemd-boot default was explicitly set and verified as `anvil.conf` (title: **ANVIL - Nimbus Headless Arch**).
- Live host validation passed for root/home/ESP/isolated boot mounts, Wi-Fi/DNS, NTP, `multi-user.target`, zero failed units, and 4 GiB zstd zram.
- Zsh dependencies were installed and interactive initialization verified: autosuggestions widget, syntax-highlighting version, and compinit function all returned present.
- With explicit user approval, the old nested Btrfs subvolumes `var/lib/portables` (ID 259) and `var/lib/machines` (ID 260) were deleted, followed by the former Arch root subvolume `@` (ID 256).
- Legacy EFI entries `arch.conf` and `arch-lts.conf` and old root-level kernel/initramfs/Intel-microcode artifacts were removed. ANVIL entries and artifacts under ESP `/anvil/` were retained.
- Shared `@home` and `@snapshots` were preserved.
- The user explicitly waived the old-Arch rollback test. The former root no longer exists and must not be presented as a rollback option.
- M0/H0 are closed. The next project milestone is M1: implement the minimal Rust/Axum service foundation, health endpoint, authenticated access boundary, SQLite migrations, and static UI shell.

# Current project state

Updated: 2026-12-12

- Active milestone: **M0 — Nimbus baseline and headless recovery plan**.
- Repository seed: agent rules, architecture, roadmap, decision log, validation log, and read-only host scripts pushed to the default branch (`master`). Bootstrap commit: `4bc4a9b`. No application code or services yet.
- GitHub Actions bootstrap workflow: run #9 passed on the seed commit.
- Nimbus context from prior work (not yet re-verified in this milestone): Arch Linux, Btrfs with `@`, `@home`, and `@snapshots` subvolumes; KDE Plasma 6 Wayland, SDDM and Sunshine; Intel i7-11700, 8 GB RAM, 120 GB SATA SSD.
- Target: a genuinely headless host. A clean Arch base is preferred over trying to surgically uninstall desktop packages from an unknown system state.
- Leading reinstall strategy (provisional): build a fresh minimal Arch root in a new Btrfs subvolume from the currently running Arch system, stage its kernel/initramfs and a separate boot entry, then perform a controlled one-shot boot while retaining the existing root as rollback. This depends on verified Btrfs layout, ESP capacity, bootloader, and free space.
- Validation: scripts have local syntax/smoke checks only. Nimbus inventory, independent SSH verification, and unattended rollback are not yet tested.

## Next action

On Nimbus, from a checkout of this repository, run:

```bash
bash scripts/headless-preflight.sh
```

Review the output before sharing it. It reports disk/boot/mount/network/service details but does not change the host. Also verify from a second device that SSH works and note the address used. Do not uninstall the GUI, edit boot entries, alter networking, or reboot yet.

## Acceptance pending

M0 is complete only after the actual root/ESP layout, Btrfs subvolumes, free space, bootloader, network configuration, SSH recovery path, and backup/rollback options are verified and documented. Then H0 can implement the staged headless base installation. See [`HEADLESS_REINSTALL.md`](HEADLESS_REINSTALL.md).

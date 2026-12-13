# Milestones

Work one milestone at a time. A milestone passes only after its acceptance evidence is recorded in `VALIDATION.md`. Hardware checks must be performed on the real host. Keep `STATUS.md` current.

| ID | State | Deliverable / acceptance gate |
|---|---|---|
| M0 | **Complete** | First boot, independent SSH, correct root/home/ESP/boot mounts, Wi-Fi/DNS, NTP, zero failed units, 4 GiB zram, ordinary reboot, persistent ANVIL default, Zsh package installation and interactive plugin checks PASS. |
| H0 | **Complete** | Minimal headless Arch booted and survived ordinary reboot; SSH, root/home and isolated EFI mounts, Wi-Fi/DNS, NTP, zero failed units, 4 GiB zram and Zsh verified. User-approved removal of old root and legacy boot artifacts completed; shared home/snapshots preserved. No GUI/monitor/USB. |
| M1 | **Complete** | Rust/Axum service, public health endpoint, Argon2id/HMAC session boundary, SQLite v1 migration, React/TypeScript static UI, systemd template, automated tests, locked reproducible build and CI validation. Nimbus deployment remains M11 acceptance. |
| M2 | **Paused — not accepted** | Shared exclusive job runner, bounded workspaces, hard resource limits, cancellation, restart reconciliation; concurrent claim, memory pressure and disk rejection tests. |
| M3 | Planned | Rescue streamed upload, hash, format identification, metadata, bounded hex/text inspection; synthetic fixtures and safe download/delete. |
| M4 | Planned | ZIP and OOXML diagnostics and recoverable-member extraction; integrity report, no original modification, malicious archive rejection. |
| M5 | Planned | Synthetic corruption generator and recovery regression suite; known expected recoveries and partial/failure cases. |
| M6 | Planned | PDF and JPEG/PNG diagnosis and recovery adapters; per-format acceptance fixtures and sandbox tests. |
| M7 | Planned | Forge profile editor, HU/EN presets, schema validation; save/edit/export/import tests. |
| M8 | Planned | Windows unattend XML and explicit post-install script generator; schema and safe default tests, test installation externally. |
| M9 | Planned | ISO import/rebuild with measured scratch limits and legitimate source media; verify boot and installation externally, preserve original ISO. |
| M10 | Planned | Application presets and deployment automation; trusted sources, explicit selection and install error reporting. |
| M11 | Planned | Real Nimbus acceptance: idle footprint, peak resource use, cancellation, restart recovery, UI and two sequential end-to-end jobs. |
| M12+ | Backlog | More formats, video recovery, carving, WinPE, offline drivers, conditional PXE; individually scoped. |

No dependency on extra hardware. No concurrent heavy jobs. No customer data used until isolation, access controls and retention are verified.

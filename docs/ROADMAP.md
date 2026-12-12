# Milestones

Work one milestone at a time. A milestone passes only after its acceptance evidence is recorded in `VALIDATION.md`. Hardware checks must be performed on the real host. Keep `STATUS.md` current.

| ID | State | Deliverable / acceptance gate |
|---|---|---|
| M0 | Active | Nimbus inventory and recovery gate. Staged headless Arch, SSH, Wi-Fi, DHCP reservation, built-in Btrfs support and services verified; isolate EFI entries and confirm physical recovery before one-shot first boot. |
| H0 | Staging in progress; EFI preparation next | Minimal Arch root, SSH, Wi-Fi, headless target and time sync configured. Isolated ESP artifacts/entries next; first-boot acceptance requires independent SSH verification and rollback to old root; no USB, monitor, or GUI. |
| M1 | Planned | Minimal Rust service, health endpoint, authenticated access boundary, SQLite migrations, static UI shell; smoke tests and reproducible build. |
| M2 | Planned | Shared exclusive job runner, bounded workspaces, hard resource limits, cancellation, restart reconciliation; concurrent claim, memory pressure and disk rejection tests. |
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

# Agent operating instructions

## Session startup (mandatory)

1. Read this file, `docs/STATUS.md`, `docs/ROADMAP.md`, and `docs/ARCHITECTURE.md` from the repository's **current default branch**. Read relevant entries in `docs/DECISIONS.md` and `docs/VALIDATION.md`.
2. Check repository metadata, default branch, latest commit, changed files, and relevant CI status. Do not assume the default branch is named `main`.
3. Identify the single active milestone and its next concrete action. Resolve discrepancies between roadmap and status before starting work. Do not silently skip blocked milestones.
4. Treat repository files as authoritative over chat history. If a chat claim conflicts with the repository, report the discrepancy and follow the repository after resolving it.

## Working agreement

- Tamas owns Nimbus and performs real host commands. Never claim access to Nimbus unless an actual connected session/tool provides it.
- Prefer small, reviewable, milestone-sized changes on the default branch (or a user-approved branch). Never overwrite unrelated changes or force-push. Fetch the current file revision before connector writes.
- Propose a plan, implement, run available tests, and record actual evidence. Never report CI or live-host success based on an assumption. If tests cannot run, say why and keep acceptance pending.
- Give exact commands, expected observations, and rollback steps for host changes. Do not issue destructive or connectivity-changing commands without explicit approval and a recovery plan.
- Prefer minimal dependencies, reproducible builds, strict limits, and deterministic synthetic fixtures. Use official documentation for format-specific or platform-sensitive claims.
- Keep all customer data and generated binaries out of Git, CI, logs, and chats. Never use live customer files as fixtures. Never commit credentials, private keys, SSH host keys, network secrets, disk serials, UUID inventories, or machine-specific reports.
- Do not add persistent services, an external cloud dependency, or a VM without explaining its cost and obtaining agreement if it changes the resource model.

## Headless host migration safety

- The headless migration is COMPLETE. Nimbus boots the minimal ANVIL Arch root from Btrfs subvolume `@anvil-headless`; systemd-boot persistent default is `anvil.conf`.
- The former Arch root `@`, its nested `var/lib/portables` and `var/lib/machines` subvolumes, legacy `arch.conf` / `arch-lts.conf` entries, and old root-level kernel/initramfs artifacts were intentionally removed with the user's explicit approval after ANVIL survived an ordinary reboot. Do not refer to the old Arch root as a rollback option; it no longer exists.
- Shared Btrfs subvolumes `@home` and `@snapshots` were preserved. ANVIL boot artifacts remain isolated under ESP `/anvil/`; the ESP and systemd-boot installation remain in place.
- For future boot, filesystem, network, SSH, or service changes, inspect the current live layout and maintain an independently verified recovery route. Do not assume systemd-boot, Btrfs subvolume names, mountpoints, interface names, IP, gateway, or free space from old chat context; verify on Nimbus.
- Never format, repartition, delete retained data, overwrite the ESP bootloader, disable SSH, or change the management path without explicit user approval and a concrete recovery plan.
- The user explicitly waived an old-Arch rollback test. Do not reopen that gate or suggest restoring the deleted root. Future changes need their own proportionate validation and recovery plan.

## Implementation constraints

- Rust backend/worker, Axum HTTP API, SQLite for metadata; React/TypeScript static frontend proposed, not installed. No framework change without recording the rationale.
- Global exclusive heavy-job lease; bounded disk/RAM/CPU, timeouts, cancellation, and cleanup. Crash/reboot recovery is part of the design. Fail closed if capacity or isolation cannot be guaranteed.
- Uploads are untrusted bytes: isolated workers, no network by default, safe paths, archive-bomb limits, original read-only, no execution of uploaded content, and no raw command interpolation.
- Forge must use legitimate user-provided or official media and must not bypass activation/licensing or silently weaken security defaults. Prove UEFI/BIOS boot support rather than assuming it. Windows-only servicing is deferred until validated.

## Session close / handover (mandatory)

Update `docs/STATUS.md` in the same logical change as implementation: active milestone, implemented work, test evidence, blockers, next action, and exact user commands if required. Update `docs/VALIDATION.md` with actual results and `docs/DECISIONS.md` with durable choices; keep roadmap acceptance statuses consistent. Record commit references when known; do not fabricate them. Keep STATUS short and link to detail. If the work was not committed, say so explicitly in chat.

A fresh agent should be able to resume with just:

> Continue ANVIL. Read AGENTS.md and docs/STATUS.md on the default branch.

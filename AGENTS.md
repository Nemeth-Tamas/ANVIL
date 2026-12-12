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

- The intended final Nimbus host is headless. Do not equate that with immediately uninstalling the current desktop packages.
- Prefer a staged, reversible replacement root built from the currently running Arch installation, if the verified disk layout supports it. A separate Btrfs subvolume is the leading candidate, not an assumption.
- Before any boot, partition, filesystem, network, SSH, or service change, inspect the live layout and establish a verified recovery route from a second device.
- Preserve the existing root, boot files, bootloader entry, network configuration, SSH access, and user access until the new headless root has booted and remote access has been independently verified.
- Never format a disk, repartition, delete the old root, overwrite the existing EFI System Partition contents, disable SSH, change the management IP, or reboot remotely without explicit user approval and a documented rollback.
- Do not assume systemd-boot, UEFI, Btrfs subvolume names, mountpoints, interface names, static IP, gateway, or free space from prior chat context. Verify each on Nimbus.
- A headless cutover must include a tested boot-selection and rollback procedure. If reliable unattended rollback cannot be demonstrated, do not perform a remote cutover.

## Implementation constraints

- Rust backend/worker, Axum HTTP API, SQLite for metadata; React/TypeScript static frontend proposed, not installed. No framework change without recording the rationale.
- Global exclusive heavy-job lease; bounded disk/RAM/CPU, timeouts, cancellation, and cleanup. Crash/reboot recovery is part of the design. Fail closed if capacity or isolation cannot be guaranteed.
- Uploads are untrusted bytes: isolated workers, no network by default, safe paths, archive-bomb limits, original read-only, no execution of uploaded content, and no raw command interpolation.
- Forge must use legitimate user-provided or official media and must not bypass activation/licensing or silently weaken security defaults. Prove UEFI/BIOS boot support rather than assuming it. Windows-only servicing is deferred until validated.

## Session close / handover (mandatory)

Update `docs/STATUS.md` in the same logical change as implementation: active milestone, implemented work, test evidence, blockers, next action, and exact user commands if required. Update `docs/VALIDATION.md` with actual results and `docs/DECISIONS.md` with durable choices; keep roadmap acceptance statuses consistent. Record commit references when known; do not fabricate them. Keep STATUS short and link to detail. If the work was not committed, say so explicitly in chat.

A fresh agent should be able to resume with just:

> Continue ANVIL. Read AGENTS.md and docs/STATUS.md on the default branch.

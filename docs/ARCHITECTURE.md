# Architecture

## Scope

ANVIL is an internal, single-operator service-engineering appliance on Nimbus. Rescue and Forge are modules within one application, with one job coordinator. They are not separate always-running compute platforms.

```text
Browser (trusted LAN / WireGuard)
          |
Authenticated web/API service
          |
 SQLite job state + bounded artifact store
          |
 Exclusive heavy-job coordinator
      /                    \
 Rescue worker          Forge worker
      \                    /
     isolated, quota-bound workspace
```

## Target host and stack (proposed)

Headless Arch Linux, Rust/Axum API and worker, SQLite, React/TypeScript static UI, server-sent events for job progress, systemd and cgroup v2 for resource enforcement. One service process while idle; expensive helpers are started on demand. No desktop environment, display manager, remote desktop, permanent VM, Kubernetes, external processing, or external storage dependency.

The headless Arch cutover and cleanup are complete. ANVIL is the persistent systemd-boot default, the former Arch root and legacy boot artifacts were removed with explicit user approval, and shared `@home` / `@snapshots` were preserved. SSH, live mount layout, Wi-Fi/DNS, NTP, zram, Zsh plugins and ordinary reboot were verified. The user explicitly waived old-root rollback testing; that root no longer exists. See [`HEADLESS_REINSTALL.md`](HEADLESS_REINSTALL.md) for the migration record. M0/H0 are closed; M1 is the active application-foundation milestone.

## Resource contract

| Item | Initial target (not measured) |
|---|---|
| Hardware | Intel i7-11700, 8 GB physical RAM, 120 GB nominal SSD |
| Idle | Headless host plus ANVIL under 1.5 GiB; validate before committing |
| Heavy work | At most one job globally, up to 5 GiB memory initially, all 16 logical CPUs available subject to host protection |
| Disk | Keep at least 20 GiB free; budget input + expansion + output + scratch before admitting jobs |
| Retention | Explicit artifact expiry, workspace cleanup on success/failure/cancel and startup reconciliation |

Use measured `MemAvailable` and available filesystem bytes at admission, enforce hard cgroup memory limits, and consider swap/zram separately rather than pretending it is physical RAM. Bound decompression and output. Per-job disk enforcement must be real (e.g. quota, dedicated bounded filesystem or equivalent), not only an initial free-space check. Reject oversized jobs rather than filling the OS disk. Verify with synthetic pressure tests.

## Job contract

Proposed states: queued, running, succeeded, failed, canceled, interrupted. Use an atomic claim/lease across all workers, never two heavy jobs at once. Store state and metadata in SQLite; originals/artifacts on disk outside the repo. Use per-job UUID workspace, streamed uploads, SHA-256 integrity, immutable originals, bounded stdout/stderr, and explicit error reporting. Reconcile stale jobs at service restart. Provide download and deletion controls.

## Rescue

Phase one: content-based format ID, SHA-256, metadata, ZIP/OOXML structure inspection, extraction of intact members, then repair attempts where possible. PDF and JPEG/PNG later. Classify outputs: recovered, partial, unsupported, or failed; no guarantees of recovery. Do not silently overwrite or label partial outputs as repaired. Create synthetic damaged fixtures and verify extracted payloads against known originals.

## Forge

Phase one: profile editor and validated Windows unattended answer-file generation, localized Hungarian/English profiles, optional explicit post-install scripts and trusted user-provided source ISO. Then Linux-based ISO reconstruction with wimlib/xorriso where applicable. Test UEFI and legacy boot in an appropriate external environment; no permanently running VM on Nimbus. Do not bundle Windows installers or licenses in repository. Driver/offline servicing, WinPE and PXE remain conditional on platform validation and space.

## Security and privacy

Authenticated, non-public service behind trusted LAN/WireGuard; TLS for live data, role/service account separation, filesystem access controls and request limits. Treat every input as hostile. Worker sandbox: no network by default, no host mounts beyond exact input/output, no privileged execution, no shell interpolation, no device access, restrict process count and time. Prevent path traversal, symlink escapes, archive bombs, unsafe rendering and accidental sensitive logging. Forge can get explicitly scoped outbound access only for an approved download step. Use synthetic fixtures in CI. Deletion policy must not claim secure physical erasure on SSDs.

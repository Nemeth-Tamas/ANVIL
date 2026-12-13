# Architecture

## Scope

ANVIL is an internal, single-operator service-engineering appliance originally deployed on Nimbus; host allocation is paused while Nimbus is repurposed. Rescue and Forge are modules within one application, with one job coordinator. They are not separate always-running compute platforms.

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

## Target host and stack

Headless Arch Linux, one Rust/Axum service process, Tokio, embedded SQLite, React/TypeScript static UI, server-sent events for job progress, systemd and cgroup v2 for resource enforcement. Expensive helpers are started on demand. No desktop environment, display manager, remote desktop, permanent VM, Kubernetes, external processing, or external storage dependency.

The headless Arch cutover and cleanup are complete. ANVIL is the persistent systemd-boot default, the former Arch root and legacy boot artifacts were removed with explicit user approval, and shared `@home` / `@snapshots` were preserved. SSH, live mount layout, Wi-Fi/DNS, NTP, zram, Zsh plugins and ordinary reboot were verified. The user explicitly waived old-root rollback testing; that root no longer exists. See [`HEADLESS_REINSTALL.md`](HEADLESS_REINSTALL.md) for the migration record. M0/H0/M1 are closed; M2 is paused, with its integration gate open.

## M1 application baseline

M1 implements the web/API foundation only. Rescue, Forge, the job coordinator, SSE progress, and cgroup-managed workers are not implemented in this milestone.

- One Cargo package and one service binary; modules are separated by responsibility rather than premature workspace crates.
- Axum/Tokio serves the API and the built React/TypeScript frontend. Static files are served from web/dist; Node is a build-time dependency only, not a Nimbus runtime.
- SQLite is embedded in the process via bundled SQLite. Ordered SQL files are compiled into the binary and applied transactionally using SQLite PRAGMA user_version. The database lives under the configured data directory; the service creates the directory as mode 0700 and the database as mode 0600 on Unix.
- Operator credentials are provisioned out of band. The application requires an Argon2id PHC password hash and a random 32-byte HMAC session key; neither has a default. Sessions use an eight-hour HMAC-SHA256 signed cookie (HttpOnly, SameSite=Strict; Secure by default in code, overridden off for the direct-HTTP systemd deployment). Login is throttled to ten attempts per minute per process. No CORS policy is enabled.
- The Nimbus systemd unit binds to `0.0.0.0:8080` for direct IPv4 access. systemd filters ingress/egress to loopback and RFC1918 private IPv4 ranges, then denies other IPs. This is defense in depth; do not configure router port forwarding.
- Direct-LAN mode uses HTTP, so `ANVIL_COOKIE_SECURE=false` is required for browser sessions. Passwords and session cookies are not encrypted in transit. Use only on a trusted private LAN/WireGuard network, never public/untrusted Wi-Fi. A future TLS reverse proxy should restore Secure cookies.
- Service account: anvil:anvil, system account with no login shell. Binary/UI under /opt/anvil, secrets in root-owned /etc/anvil/anvil.env, private state under /var/lib/anvil. The last confirmed M1 deployment used wildcard IPv4 binding; local health and credential preservation were confirmed. Removal is pending the operator running just uninstall.
- The service unit begins with a 512 MiB memory ceiling and 64-task ceiling. These are service-process guardrails, not the future heavy-job budget; M2 must add separately measured per-job cgroup and disk enforcement.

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

## M2: durable lease store

Migration v2 introduces a synthetic-only jobs table. A partial unique index on running state is a database-level backstop for global exclusivity. An immediate SQLite transaction claims the oldest queued row and assigns a random opaque lease token; terminal updates require the matching token. A queued cancellation is immediate, while a running cancellation retains the lease until its executor confirms cleanup. Reopening the database never silently releases a running lease. Recovery exposes the persisted lease for a future supervisor, which must prove the previous worker is gone and cleanup is safe before interruption.

M2 extends the store with progress, a 20-job outstanding limit and retention of the latest 200 terminal synthetic rows at enqueue. SQLite writes use FULL synchronous mode for job metadata. No job files or customer artifacts exist yet.

### M2 worker and resource enforcement

- A separate, non-login anvil-worker account executes one fixed synthetic workload per Unix socket connection. systemd socket activation uses Accept=yes and MaxConnections=1; idle has no worker process. Socket access is restricted to the web service account. An independent root-created lock inode in /run is locked by the worker for its lifetime, even across socket restarts.
- The coordinator holds its own exclusive instance file lock. It obtains a verified worker-ready byte before claiming the SQLite lease and sends a RUN byte only after the claim. A new probe must obtain the worker lock before completion or interrupted recovery may release the durable lease. No timeout or EOF alone releases the lease.
- The worker is separately sandboxed from the API, with private network, restricted address families, read-only host filesystem, inaccessible application state/configuration, no privileges, 256 MiB cgroup memory, no swap, 8 tasks, 200% CPU quota, and 45-second runtime limit. Its private 64 MiB tmpfs workspace is mounted at /mnt in the worker namespace, not on the host. The worker verifies cgroup v2 ceilings, workspace mount/type/capacity and denial of IP sockets before reporting ready.
- Admission requires measured MemAvailable >= 1 GiB + 256 MiB and at least 20 GiB available bytes on the application-state filesystem. Submission and execution both check admission. The workspace is memory-backed and cannot consume unbounded SSD space; future real file work needs a separately designed hard-bounded disk-backed store. The 5 GiB target remains a future measured heavy-work budget, not the current synthetic cap.
- The synthetic worker writes fixed data only, checks cancellation or socket disconnect, removes its file and exits. Crash/timeout/OOM/cleanup failure leaves the lease held until a fresh isolated worker probe establishes safe recovery. No arbitrary commands, paths or uploads are accepted. Runtime and resource tests use synthetic data.
- Browser routes are authenticated: GET/POST /api/jobs, POST /api/jobs/{id}/cancel, GET /api/jobs/events. Mutations require JSON with no unknown fields; no CORS. SSE sends bounded snapshots and closes after 15 events to revalidate sessions on reconnect; at most four streams and eight concurrent blocking database calls. The UI shows queue, worker state, progress, terminal states and cancel controls.
- `just buildinstall` installs the worker socket, template, lock setup and dedicated account, stops active services for a consistent update, backs up the SQLite database before migration, and retains credentials. Restarts do not discard running leases.

M2 is synthetic-only. Before customer data enters the appliance, verify TLS, input isolation, storage quotas, retention, and real-host measurements. No Rescue or Forge adapters are enabled.

## Rescue

Phase one: content-based format ID, SHA-256, metadata, ZIP/OOXML structure inspection, extraction of intact members, then repair attempts where possible. PDF and JPEG/PNG later. Classify outputs: recovered, partial, unsupported, or failed; no guarantees of recovery. Do not silently overwrite or label partial outputs as repaired. Create synthetic damaged fixtures and verify extracted payloads against known originals.

## Forge

Phase one: profile editor and validated Windows unattended answer-file generation, localized Hungarian/English profiles, optional explicit post-install scripts and trusted user-provided source ISO. Then Linux-based ISO reconstruction with wimlib/xorriso where applicable. Test UEFI and legacy boot in an appropriate external environment; no permanently running VM on Nimbus. Do not bundle Windows installers or licenses in repository. Driver/offline servicing, WinPE and PXE remain conditional on platform validation and space.

## Security and privacy

Authenticated, non-public service behind trusted LAN/WireGuard; TLS for live data, role/service account separation, filesystem access controls and request limits. Treat every input as hostile. Worker sandbox: no network by default, no host mounts beyond exact input/output, no privileged execution, no shell interpolation, no device access, restrict process count and time. Prevent path traversal, symlink escapes, archive bombs, unsafe rendering and accidental sensitive logging. Forge can get explicitly scoped outbound access only for an approved download step. Use synthetic fixtures in CI. Deletion policy must not claim secure physical erasure on SSDs.

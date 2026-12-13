# ANVIL

ANVIL is a headless, single-operator service-engineering appliance hosted on Nimbus. **Rescue** investigates and recovers files; **Forge** creates Windows deployment artifacts. Both use one deliberately lightweight execution engine.

The repository is the project's source of truth. Chat transcripts are not authoritative project state.

## Start here

For every new agent session, read:

1. AGENTS.md
2. docs/STATUS.md
3. docs/ROADMAP.md
4. docs/ARCHITECTURE.md
5. Relevant entries in docs/DECISIONS.md and docs/VALIDATION.md

Then inspect the latest commit and CI state on the repository's default branch before changing anything.

## Current milestone

**M2 — paused; M1 complete.** The repository contains the Rust/Axum service, public liveness endpoint, Argon2id-backed operator login, signed session cookies, SQLite initialization/migration, React/TypeScript browser shell, systemd template, tests and locked CI. The first Nimbus installation was confirmed through the authenticated browser UI. Nimbus is being repurposed for telecommunications. M2 provides a synthetic-only shared job coordinator: persistent queue, resource admission, on-demand isolated worker, cancellation, restart recovery, authenticated API/SSE and job dashboard. Rescue and Forge are not enabled.

## Development

Requirements: stable Rust with rustfmt and clippy, Node.js 22 and npm. Cargo.lock and web/package-lock.json are committed; use the locked commands below.

1. Build the browser application:
   ~~~sh
   cd web
   npm ci
   npm audit --audit-level=high
   npm run build
   cd ..
   ~~~
2. Build the Rust service:
   ~~~sh
   cargo build --release --locked
   ~~~
3. Generate an Argon2id password hash:
   ~~~sh
   cargo run -- hash-password
   ~~~
4. Generate a session signing key:
   ~~~sh
   openssl rand -hex 32
   ~~~
5. Export the generated values and start the service locally:
   ~~~sh
   export ANVIL_BIND=127.0.0.1:8080
   export ANVIL_DATA_DIR=./data
   export ANVIL_WEB_DIR=./web/dist
   export ANVIL_COOKIE_SECURE=false
   export ANVIL_PASSWORD_HASH='<generated Argon2id PHC string>'
   export ANVIL_SESSION_KEY_HEX='<generated 64-character hex key>'
   cargo run
   ~~~
6. Open http://127.0.0.1:8080. The development cookie is not marked Secure because this local-only example uses HTTP.

The service refuses to start without both authentication secrets. Do not commit them. /health is a minimal unauthenticated liveness endpoint; /api/session requires a valid signed session. Login attempts are limited to 10 per minute per process. The session cookie is HttpOnly, SameSite=Strict, and expires after eight hours. CORS is not enabled.

## Nimbus deployment boundary

The checked-in systemd unit is the deployment configuration applied by `just buildinstall`. It runs as the dedicated unprivileged anvil account, uses /var/lib/anvil for private state, reads secrets from /etc/anvil/anvil.env, and serves the built UI from /opt/anvil/web/dist. The previous installation used direct IPv4 binding; its removal is pending the operator running `just uninstall`.

The supplied unit binds to `0.0.0.0:8080` for direct IPv4 access from the trusted LAN. systemd applies an IP source-address allowlist for loopback and RFC1918 private IPv4 ranges, followed by a deny-all rule for other addresses. This is defense in depth, not a replacement for router/firewall controls.

**Direct-LAN mode uses plain HTTP and sets the session cookie's Secure attribute to false.** Passwords and session cookies are not encrypted in transit. Use it only on a trusted private network; do not use public/untrusted Wi-Fi and do not configure router port forwarding. Access it at `http://<Nimbus-LAN-IPv4>:8080`. The listener is IPv4-only. A future TLS reverse proxy can restore Secure cookies and encrypted transport.

The `just buildinstall` recipe performs the Nimbus build and installation/update flow. It fast-forwards master first; if that pull changes the justfile itself, it re-executes Just so the same invocation uses the newly downloaded recipe (Just otherwise keeps executing the recipe it parsed before the pull). On the first installation only, it prompts for the operator password and stores its Argon2id hash plus a random session key in root-owned `/etc/anvil/anvil.env` (mode 0600). Subsequent runs detect that file with a privileged existence check and preserve both values without prompting or rotating them. The SQLite database remains under `/var/lib/anvil`.

## M2 installation and synthetic jobs

On Nimbus, from the existing repository clone:

~~~sh
just buildinstall
~~~

The recipe builds both binaries, installs the systemd socket/template and an unprivileged worker account, retains credentials, and saves the previous SQLite database as `/var/lib/anvil/anvil.sqlite3.pre-buildinstall` before migrating. It stops services for a consistent update. Existing running jobs are reconciled on the next boot only after a worker probe establishes that the old worker is gone.

Open the existing trusted-LAN interface, authenticate, and use **Queue synthetic job** in the coordinator dashboard. You can queue several jobs and cancel queued or running work. Only one worker executes at once. The worker uses a 64 MiB private tmpfs and 256 MiB cgroup; no actual files or customer data may be submitted. A blocked worker is fail-closed; inspect `sudo journalctl -u anvil.service -u 'anvil-worker@*.service' -n 100 --no-pager` for diagnostics.

Normal development without ANVIL_WORKER_SOCKET has the job API/dashboard but execution disabled. The CI worker integration script is designed only for a disposable Linux systemd runner, not for manual execution on Nimbus. Direct HTTP is not appropriate for customer data.

## Uninstall / pause the project

Run on the existing host checkout:

~~~sh
git pull --ff-only origin master
just uninstall
~~~

This stops and disables the web service and worker socket, stops instantiated workers, and removes ANVIL-installed binaries/UI, unit files and ephemeral socket/lock files. It supports both M1-only and M2 installations. It preserves the Git checkout and history, `/var/lib/anvil`, `/etc/anvil`, service accounts, installed packages, boot configuration, SSH, and networking. No database or credentials are purged. No host OS rollback is attempted.

Uninstall does not build or migrate M2. Before resuming on a suitable host, review the open M2 integration gate before using `just buildinstall`. Keep retained state/configuration together and protected; the non-login accounts preserve their original ownership.

## Non-negotiables

- Use the existing host and storage; hardware budget is 0 HUF. A spare SSD is optional and must not be assumed.
- Final host is headless: no desktop environment, display manager, Sunshine, or permanent VM dependency.
- Direct IPv4 browser access is available on the trusted LAN; preserve a working SSH recovery path. Direct-LAN HTTP is unencrypted and must not be exposed through router port forwarding.
- One heavy job at a time; stream data, enforce hard memory/disk limits, and preserve host headroom during jobs.
- Keep original user files unchanged. Never use live customer files as development or CI fixtures.
- No customer infrastructure, external processing of customer files, credentials, installer binaries, or machine-specific reports in Git or CI.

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

**M1 — minimal ANVIL application foundation.** The repository now contains the first Rust/Axum service, public liveness endpoint, Argon2id-backed operator login, signed session cookies, SQLite initialization/migration, and React/TypeScript browser shell. This is application code only: it has not yet been deployed to Nimbus. Rescue, Forge and job execution remain out of scope.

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

The checked-in systemd unit is a deployment template, not evidence that the service is installed. It runs as the dedicated unprivileged anvil account, uses /var/lib/anvil for private state, reads secrets from /etc/anvil/anvil.env, and serves the built UI from /opt/anvil/web/dist.

The application binds to loopback by default and the supplied unit pins it to 127.0.0.1:8080. **Do not expose this port directly to the LAN or internet.** Browser access from other devices must wait for a separately configured TLS reverse proxy with an explicit trusted-LAN/WireGuard allowlist. The service itself is not yet deployed to Nimbus.

A typical host account is created with:

~~~sh
sudo useradd --system --home-dir /var/lib/anvil --create-home --shell /usr/bin/nologin anvil
~~~

On a trusted build machine, run cargo build --release --locked and (inside web/) npm ci && npm run build. Install the release binary at /opt/anvil/bin/anvil, the built frontend at /opt/anvil/web/dist, the unit at /etc/systemd/system/anvil.service, and a root-owned mode-0600 environment file at /etc/anvil/anvil.env. Generate a password hash with the installed binary and a new session key with openssl rand -hex 32. Review the unit and filesystem permissions before enabling it. No deployment commands have been run on Nimbus as part of M1.

## Non-negotiables

- Use the existing host and storage; hardware budget is 0 HUF. A spare SSD is optional and must not be assumed.
- Final host is headless: no desktop environment, display manager, Sunshine, or permanent VM dependency.
- Browser access is over a trusted LAN or WireGuard; preserve a working SSH recovery path.
- One heavy job at a time; stream data, enforce hard memory/disk limits, and preserve host headroom during jobs.
- Keep original user files unchanged. Never use live customer files as development or CI fixtures.
- No customer infrastructure, external processing of customer files, credentials, installer binaries, or machine-specific reports in Git or CI.

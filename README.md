# ANVIL

ANVIL is a headless, single-operator service-engineering appliance hosted on Nimbus. **Rescue** investigates and recovers files; **Forge** creates Windows deployment artifacts. Both use one deliberately lightweight execution engine.

The repository is the project's source of truth. Chat transcripts are not authoritative project state.

## Start here

For every new agent session, read:

1. [`AGENTS.md`](AGENTS.md)
2. [`docs/STATUS.md`](docs/STATUS.md)
3. [`docs/ROADMAP.md`](docs/ROADMAP.md)
4. [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
5. Relevant entries in [`docs/DECISIONS.md`](docs/DECISIONS.md) and [`docs/VALIDATION.md`](docs/VALIDATION.md)

Then inspect the latest commit and CI state on the repository's default branch before changing anything.

## Current milestone

**M1 — minimal ANVIL application foundation.** Nimbus is now running the permanent headless Arch installation. M0/H0 host migration and cleanup are complete. The next deliverable is the Rust/Axum service skeleton, health endpoint, authenticated access boundary, SQLite migrations, and static UI shell. The repository currently contains bootstrap documentation and read-only inventory tooling; the application is not yet implemented or deployed.

## Non-negotiables

- Use the existing host and storage; hardware budget is 0 HUF. A spare SSD is optional and must not be assumed.
- Final host is headless: no desktop environment, display manager, Sunshine, or permanent VM dependency.
- Browser access is over a trusted LAN or WireGuard; preserve a working SSH recovery path.
- One heavy job at a time; stream data, enforce hard memory/disk limits, and preserve host headroom.
- Keep original user files unchanged. Never use live customer files as development or CI fixtures.
- No customer infrastructure, external processing of customer files, credentials, installer binaries, or machine-specific reports in Git or CI.

## Current implementation state

Bootstrap documentation and read-only inventory tooling only. Rescue, Forge, and the ANVIL service are not implemented or deployed.

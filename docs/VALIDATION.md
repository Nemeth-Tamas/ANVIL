# Validation evidence

| Date | Milestone | Test / environment | Result |
|---|---|---|---|
| 2026-12-12 | M0 | `bash -n scripts/inventory.sh`, development container | PASS (syntax only) |
| 2026-12-12 | M0 | `bash scripts/inventory.sh`, development container | PASS (script smoke only; not Nimbus) |
| 2026-12-12 | M0 | `bash -n scripts/headless-preflight.sh`, development container | PASS (syntax only) |
| 2026-12-12 | M0 | `bash scripts/headless-preflight.sh`, development container | PASS (smoke only; host-specific commands correctly reported unavailable) |
| Pending | M0 | Actual Nimbus inventory and independent SSH verification | NOT RUN |
| Pending | M0 | Review of ESP/bootloader, Btrfs layout, free space, and rollback design | NOT RUN |
| Pending | H0 | Staged headless root build, boot, SSH, reboot, and rollback tests on Nimbus | NOT RUN |
| 2026-12-12 | M0 | GitHub Actions `Bootstrap checks`, run #9, seed commit `4bc4a9b` | PASS |

Do not record sensitive host output here. Record sanitized measurements and concise test results. Later milestones should include commands, environment and commit/run reference when available.

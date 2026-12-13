//! Durable coordinator state. No worker or job API is enabled yet.

use std::{path::Path, time::Duration};

use anyhow::Result;
use rand::{RngCore, rngs::OsRng};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

pub struct JobStore {
    connection: Connection,
}

/// Opaque execution lease. Terminal writes require the matching token.
pub struct Lease {
    pub id: i64,
    token: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    Failed,
    Canceled,
}

impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
        }
    }
}

impl JobStore {
    pub fn open(path: &Path) -> Result<Self> {
        let connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        Ok(Self { connection })
    }

    pub fn enqueue_synthetic(&self) -> Result<i64> {
        self.connection
            .execute("INSERT INTO jobs (kind) VALUES ('synthetic')", [])?;
        Ok(self.connection.last_insert_rowid())
    }

    /// Claim the oldest queued job, or return None if empty or busy.
    pub fn claim(&mut self) -> Result<Option<Lease>> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut bytes = [0_u8; 32];
        OsRng.fill_bytes(&mut bytes);
        let token = hex::encode(bytes);
        let id = transaction
            .query_row(
                "UPDATE jobs
                 SET state = 'running', started_at = unixepoch(), lease_token = ?1
                 WHERE id = (
                     SELECT id FROM jobs WHERE state = 'queued' ORDER BY id LIMIT 1
                 ) AND NOT EXISTS (SELECT 1 FROM jobs WHERE state = 'running')
                 RETURNING id",
                [&token],
                |row| row.get::<_, i64>(0),
            )
            .optional()?;
        transaction.commit()?;
        Ok(id.map(|id| Lease { id, token }))
    }

    /// Running cancellation retains the lease until termination and cleanup.
    pub fn request_cancel(&self, id: i64) -> Result<bool> {
        let changed = self.connection.execute(
            "UPDATE jobs
             SET cancel_requested = 1,
                 finished_at = CASE WHEN state = 'queued' THEN unixepoch() ELSE NULL END,
                 state = CASE WHEN state = 'queued' THEN 'canceled' ELSE state END
             WHERE id = ?1 AND state IN ('queued', 'running')",
            [id],
        )?;
        Ok(changed == 1)
    }

    /// None means the lease is no longer valid.
    pub fn cancellation_requested(&self, lease: &Lease) -> Result<Option<bool>> {
        Ok(self
            .connection
            .query_row(
                "SELECT cancel_requested FROM jobs
                 WHERE id = ?1 AND state = 'running' AND lease_token = ?2",
                params![lease.id, lease.token],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Call only after all worker processes have exited and cleanup is complete.
    pub fn finish(&self, lease: &Lease, outcome: Outcome) -> Result<bool> {
        let changed = self.connection.execute(
            "UPDATE jobs
             SET state = CASE WHEN cancel_requested = 1 THEN 'canceled' ELSE ?3 END,
                 finished_at = unixepoch(), lease_token = NULL
             WHERE id = ?1 AND state = 'running' AND lease_token = ?2",
            params![lease.id, lease.token, outcome.as_str()],
        )?;
        Ok(changed == 1)
    }

    /// Recovery must prove the old worker is gone and cleanup is safe before
    /// releasing its lease. Do not call merely because a timer has elapsed.
    pub fn interrupt_after_cleanup(&self, lease: &Lease) -> Result<bool> {
        let changed = self.connection.execute(
            "UPDATE jobs
             SET state = 'interrupted', finished_at = unixepoch(), lease_token = NULL
             WHERE id = ?1 AND state = 'running' AND lease_token = ?2",
            params![lease.id, lease.token],
        )?;
        Ok(changed == 1)
    }

    /// Recovery-only lookup; the supervisor must first establish ownership.
    pub fn running_lease(&self) -> Result<Option<Lease>> {
        Ok(self
            .connection
            .query_row(
                "SELECT id, lease_token FROM jobs WHERE state = 'running'",
                [],
                |row| {
                    Ok(Lease {
                        id: row.get(0)?,
                        token: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::Barrier, thread};

    fn setup() -> Result<(tempfile::TempDir, std::path::PathBuf)> {
        let dir = tempfile::tempdir()?;
        let path = crate::db::initialize(dir.path())?;
        Ok((dir, path))
    }

    fn state(store: &JobStore, id: i64) -> Result<String> {
        Ok(store
            .connection
            .query_row("SELECT state FROM jobs WHERE id = ?1", [id], |row| {
                row.get(0)
            })?)
    }

    #[test]
    fn fifo_and_exclusive_claim() -> Result<()> {
        let (_dir, path) = setup()?;
        let mut a = JobStore::open(&path)?;
        let mut b = JobStore::open(&path)?;
        let first = a.enqueue_synthetic()?;
        let second = a.enqueue_synthetic()?;
        let lease = a.claim()?.expect("first lease");
        assert_eq!(lease.id, first);
        assert!(b.claim()?.is_none());
        assert!(a.finish(&lease, Outcome::Succeeded)?);
        assert!(!a.finish(&lease, Outcome::Failed)?);
        assert_eq!(b.claim()?.expect("second lease").id, second);
        Ok(())
    }

    #[test]
    fn concurrent_connections_claim_only_one_job() -> Result<()> {
        let (_dir, path) = setup()?;
        let mut a = JobStore::open(&path)?;
        let mut b = JobStore::open(&path)?;
        a.enqueue_synthetic()?;
        a.enqueue_synthetic()?;
        let barrier = Barrier::new(2);
        let results = thread::scope(|scope| {
            let first = scope.spawn(|| {
                barrier.wait();
                a.claim().map(|lease| lease.is_some())
            });
            let second = scope.spawn(|| {
                barrier.wait();
                b.claim().map(|lease| lease.is_some())
            });
            (
                first.join().expect("thread a"),
                second.join().expect("thread b"),
            )
        });
        assert_ne!(results.0?, results.1?);
        Ok(())
    }

    #[test]
    fn database_rejects_second_running_job() -> Result<()> {
        let (_dir, path) = setup()?;
        let mut store = JobStore::open(&path)?;
        store.enqueue_synthetic()?;
        let second = store.enqueue_synthetic()?;
        let _lease = store.claim()?.expect("lease");
        let result = store.connection.execute(
            "UPDATE jobs SET state = 'running', started_at = unixepoch(),
             lease_token = 'invalid-second-lease' WHERE id = ?1",
            [second],
        );
        assert!(result.is_err());
        assert_eq!(state(&store, second)?, "queued");
        Ok(())
    }

    #[test]
    fn cancellation_keeps_running_lease_until_finished() -> Result<()> {
        let (_dir, path) = setup()?;
        let mut store = JobStore::open(&path)?;
        let first = store.enqueue_synthetic()?;
        let second = store.enqueue_synthetic()?;
        let third = store.enqueue_synthetic()?;
        assert!(store.request_cancel(first)?);
        assert_eq!(state(&store, first)?, "canceled");
        let lease = store.claim()?.expect("lease");
        assert_eq!(lease.id, second);
        assert!(store.request_cancel(second)?);
        assert_eq!(store.cancellation_requested(&lease)?, Some(true));
        assert!(store.claim()?.is_none());
        assert!(store.finish(&lease, Outcome::Succeeded)?);
        assert_eq!(state(&store, second)?, "canceled");
        assert_eq!(store.claim()?.expect("third lease").id, third);
        Ok(())
    }

    #[test]
    fn reopened_store_retains_lease_until_explicit_recovery() -> Result<()> {
        let (_dir, path) = setup()?;
        let mut store = JobStore::open(&path)?;
        let first = store.enqueue_synthetic()?;
        let second = store.enqueue_synthetic()?;
        let old = store.claim()?.expect("lease");
        drop(store);
        let mut store = JobStore::open(&path)?;
        assert!(store.claim()?.is_none());
        let recovered = store.running_lease()?.expect("persisted lease");
        assert_eq!(recovered.id, first);
        assert!(store.interrupt_after_cleanup(&recovered)?);
        assert_eq!(state(&store, first)?, "interrupted");
        let next = store.claim()?.expect("new lease");
        assert_eq!(next.id, second);
        assert!(!store.finish(&old, Outcome::Succeeded)?);
        assert!(store.finish(&next, Outcome::Succeeded)?);
        Ok(())
    }
}

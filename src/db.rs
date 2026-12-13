use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, TransactionBehavior};

const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("../migrations/0001_initial.sql")),
    (2, include_str!("../migrations/0002_jobs.sql")),
    (3, include_str!("../migrations/0003_job_progress.sql")),
];

pub fn initialize(data_dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(data_dir)
        .with_context(|| format!("creating data directory {}", data_dir.display()))?;
    restrict_permissions(data_dir, 0o700)?;

    let database_path = data_dir.join("anvil.sqlite3");
    let mut connection = Connection::open(&database_path)
        .with_context(|| format!("opening database {}", database_path.display()))?;
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.pragma_update(None, "synchronous", "NORMAL")?;

    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current_version: i64 =
        transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let latest_version = MIGRATIONS.last().map_or(0, |(version, _)| *version);
    if current_version > latest_version {
        bail!(
            "database schema version {current_version} is newer than this ANVIL build ({latest_version})"
        );
    }

    for (version, sql) in MIGRATIONS {
        if *version <= current_version {
            continue;
        }

        transaction
            .execute_batch(sql)
            .with_context(|| format!("applying database migration {version}"))?;
        transaction.pragma_update(None, "user_version", version)?;
    }
    transaction.commit()?;

    restrict_permissions(&database_path, 0o600)?;
    Ok(database_path)
}

#[cfg(unix)]
fn restrict_permissions(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(mode))
        .with_context(|| format!("setting permissions on {}", path.display()))?;
    Ok(())
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path, _mode: u32) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_existing_v1_database_without_losing_metadata() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("anvil.sqlite3");
        let connection = Connection::open(&path)?;
        connection.execute_batch(MIGRATIONS[0].1)?;
        connection.pragma_update(None, "user_version", 1)?;
        connection.execute(
            "INSERT INTO app_metadata (key, value) VALUES ('test', 'preserved')",
            [],
        )?;
        drop(connection);

        initialize(directory.path())?;
        let connection = Connection::open(&path)?;
        let value: String = connection.query_row(
            "SELECT value FROM app_metadata WHERE key = 'test'",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(value, "preserved");
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        assert_eq!(version, 3);
        Ok(())
    }

    #[test]
    fn initial_migration_is_applied_and_idempotent() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let database_path = initialize(directory.path())?;

        let connection = Connection::open(&database_path)?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let instance_name: String = connection.query_row(
            "SELECT value FROM app_metadata WHERE key = 'instance_name'",
            [],
            |row| row.get(0),
        )?;

        assert_eq!(version, 3);
        assert_eq!(instance_name, "ANVIL");
        drop(connection);

        initialize(directory.path())?;
        let connection = Connection::open(&database_path)?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        assert_eq!(version, 3);

        Ok(())
    }
}

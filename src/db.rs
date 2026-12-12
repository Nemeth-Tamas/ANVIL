use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use rusqlite::Connection;

const MIGRATIONS: &[(i64, &str)] = &[(
    1,
    include_str!("../migrations/0001_initial.sql"),
)];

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

    let current_version: i64 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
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

        let transaction = connection.transaction()?;
        transaction
            .execute_batch(sql)
            .with_context(|| format!("applying database migration {version}"))?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }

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
    fn initial_migration_is_applied_and_idempotent() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let database_path = initialize(directory.path())?;

        let connection = Connection::open(&database_path)?;
        let version: i64 =
            connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let instance_name: String = connection.query_row(
            "SELECT value FROM app_metadata WHERE key = 'instance_name'",
            [],
            |row| row.get(0),
        )?;

        assert_eq!(version, 1);
        assert_eq!(instance_name, "ANVIL");
        drop(connection);

        initialize(directory.path())?;
        let connection = Connection::open(&database_path)?;
        let version: i64 =
            connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        assert_eq!(version, 1);

        Ok(())
    }
}

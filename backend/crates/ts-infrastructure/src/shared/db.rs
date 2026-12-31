//! SQLite connection pool and versioned migrations (`backend/migrations/`).

use std::str::FromStr;

use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

/// Migrations embedded at compile time.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

/// Failure while opening or migrating the database.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    /// The URL does not use the `sqlite:` scheme.
    #[error("database URL must start with 'sqlite:'")]
    InvalidUrl,
    /// I/O or SQLite error.
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),
    /// A migration failed.
    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    /// The parent directory of the database file could not be created.
    #[error("cannot create database directory: {0}")]
    Io(#[from] std::io::Error),
}

/// Opens (creating if needed) the SQLite database at `url` and applies the
/// pending migrations. Foreign keys are enforced; WAL journal for file databases.
///
/// # Errors
/// [`DbError`] if the URL is invalid, the file cannot be created or a migration fails.
pub async fn connect(url: &str) -> Result<SqlitePool, DbError> {
    if !url.starts_with("sqlite:") {
        return Err(DbError::InvalidUrl);
    }
    let mut options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true);
    let in_memory = url.contains(":memory:") || url.contains("mode=memory");
    if !in_memory {
        if let Some(parent) = options.get_filename().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        options = options.journal_mode(SqliteJournalMode::Wal);
    }
    // An in-memory database lives as long as its connection: keep exactly one.
    let max_connections = if in_memory { 1 } else { 5 };
    let pool = SqlitePoolOptions::new()
        .max_connections(max_connections)
        .connect_with(options)
        .await
        .inspect_err(|e| tracing::error!(error = %e, "cannot open database"))?;
    MIGRATOR
        .run(&pool)
        .await
        .inspect_err(|e| tracing::error!(error = %e, "migrations failed"))?;
    tracing::info!(migrations = MIGRATOR.iter().count(), "database ready");
    Ok(pool)
}

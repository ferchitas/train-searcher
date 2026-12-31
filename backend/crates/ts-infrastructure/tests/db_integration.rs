//! Integration test: migrations against a temporary SQLite file.

use sqlx::Row;
use ts_infrastructure::shared::db::{DbError, connect};

fn temp_url(dir: &tempfile::TempDir) -> String {
    format!(
        "sqlite://{}",
        dir.path().join("nested/data/test.db").display()
    )
}

#[tokio::test]
async fn creates_the_database_file_and_its_directory() {
    let dir = tempfile::tempdir().unwrap();

    connect(&temp_url(&dir)).await.unwrap();

    assert!(dir.path().join("nested/data/test.db").exists());
}

#[tokio::test]
async fn seeds_the_default_owner() {
    let dir = tempfile::tempdir().unwrap();
    let pool = connect(&temp_url(&dir)).await.unwrap();

    let ids: Vec<i64> = sqlx::query("SELECT id FROM owners")
        .fetch_all(&pool)
        .await
        .unwrap()
        .iter()
        .map(|row| row.get("id"))
        .collect();

    assert_eq!(ids, vec![1]);
}

#[tokio::test]
async fn creates_the_session_table() {
    let dir = tempfile::tempdir().unwrap();
    let pool = connect(&temp_url(&dir)).await.unwrap();

    let columns: Vec<String> = sqlx::query("SELECT name FROM pragma_table_info('tower_sessions')")
        .fetch_all(&pool)
        .await
        .unwrap()
        .iter()
        .map(|row| row.get("name"))
        .collect();

    assert_eq!(columns, vec!["id", "data", "expiry_date"]);
}

#[tokio::test]
async fn reopening_does_not_reapply_migrations() {
    let dir = tempfile::tempdir().unwrap();
    connect(&temp_url(&dir)).await.unwrap().close().await;

    let pool = connect(&temp_url(&dir)).await.unwrap();

    let owners: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM owners")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(owners, 1);
}

#[tokio::test]
async fn enforces_foreign_keys() {
    let pool = connect("sqlite::memory:").await.unwrap();

    let enabled: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(enabled, 1);
}

#[tokio::test]
async fn rejects_invalid_urls() {
    let error = connect("postgres://nope").await.unwrap_err();

    assert!(matches!(error, DbError::InvalidUrl), "{error}");
}

#[tokio::test]
async fn reports_malformed_sqlite_urls() {
    let error = connect("sqlite://?mode=bogus").await.unwrap_err();

    assert!(matches!(error, DbError::Sqlx(_)), "{error}");
}

#[tokio::test]
async fn reports_unwritable_directories() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    let url = format!("sqlite://{}", file.join("sub/test.db").display());

    let error = connect(&url).await.unwrap_err();

    assert!(matches!(error, DbError::Io(_)), "{error}");
}

#[tokio::test]
async fn reports_files_that_cannot_be_opened() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("test.db")).unwrap();
    let url = format!("sqlite://{}", dir.path().join("test.db").display());

    let error = connect(&url).await.unwrap_err();

    assert!(matches!(error, DbError::Sqlx(_)), "{error}");
}

#[tokio::test]
async fn reports_failed_migrations() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.db");
    let url = format!("sqlite://{}", path.display());
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true);
    let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
    sqlx::query("CREATE TABLE owners (unrelated TEXT)")
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;

    let error = connect(&url).await.unwrap_err();

    assert!(matches!(error, DbError::Migrate(_)), "{error}");
}

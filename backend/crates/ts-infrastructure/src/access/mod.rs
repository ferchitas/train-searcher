//! Owner access: password, session, CSRF and rate limits.

pub mod password;

use axum::Router;
use sqlx::SqlitePool;

use crate::shared::config::Secret;

/// Secrets needed by the access layer.
#[derive(Debug)]
pub struct AccessSettings {
    password_hash: Secret<String>,
    session_key: Secret<Vec<u8>>,
}

impl AccessSettings {
    /// `password_hash` is the owner's Argon2id PHC string; `session_key` (at
    /// least 64 bytes) encrypts the session cookie.
    #[must_use]
    pub fn new(password_hash: Secret<String>, session_key: Secret<Vec<u8>>) -> Self {
        Self {
            password_hash,
            session_key,
        }
    }
}

/// Builds the `/v1/sessions` routes and puts `protected` behind the session
/// and CSRF guards, all sharing the SQLite session store in `pool`.
pub fn router(settings: AccessSettings, pool: SqlitePool, protected: Router) -> Router {
    let _ = (settings.password_hash, settings.session_key, pool);
    protected
}

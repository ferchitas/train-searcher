//! Server-side sessions (FR-023): SQLite store, encrypted `ts_session` cookie
//! (`HttpOnly`, `Secure`, `SameSite=Strict`) expiring after 7 days of inactivity.

use std::fmt::Display;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sqlx::SqlitePool;
use tower_sessions::cookie::time::Duration;
use tower_sessions::cookie::{Key, SameSite};
use tower_sessions::service::PrivateCookie;
use tower_sessions::{Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::SqliteStore;

use crate::shared::error_mapping::{ApiError, GENERIC_SERVER_MESSAGE, codes};

/// Session cookie name (contract `sessionCookie`).
pub const COOKIE_NAME: &str = "ts_session";
/// Inactivity period after which a session expires.
pub const INACTIVITY_DAYS: i64 = 7;
/// Session key holding the authenticated owner id.
pub(crate) const OWNER_KEY: &str = "owner_id";
/// Session key holding the synchronizer CSRF token.
pub(crate) const CSRF_KEY: &str = "csrf_token";

/// Builds the session layer over the `tower_sessions` table of `pool`.
/// `key` encrypts and authenticates the cookie.
pub(crate) fn layer(pool: SqlitePool, key: Key) -> SessionManagerLayer<SqliteStore, PrivateCookie> {
    SessionManagerLayer::new(SqliteStore::new(pool))
        .with_name(COOKIE_NAME)
        .with_path("/")
        .with_http_only(true)
        .with_secure(true)
        .with_same_site(SameSite::Strict)
        .with_expiry(Expiry::OnInactivity(Duration::days(INACTIVITY_DAYS)))
        .with_private(key)
}

/// New random CSRF token: 32 bytes from the OS RNG, base64url.
///
/// # Errors
/// Internal [`ApiError`] if the OS RNG fails.
pub(crate) fn new_csrf_token() -> Result<String, ApiError> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(internal)?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Logs an unexpected session failure and returns a generic `500`.
pub(crate) fn internal(error: impl Display) -> ApiError {
    tracing::error!(error = %error, "session failure");
    ApiError::new(codes::OUT_INTERNAL, GENERIC_SERVER_MESSAGE)
}

/// `401` for requests without a valid session.
pub(crate) fn no_session() -> ApiError {
    ApiError::new(codes::IN_ACCESS_NO_SESSION, "Inicia sesión para continuar.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csrf_tokens_are_random_and_long() {
        let first = new_csrf_token().unwrap();

        assert_eq!(first.len(), 43);
        assert_ne!(first, new_csrf_token().unwrap());
    }

    #[test]
    fn internal_errors_are_generic() {
        let error = internal("store down");

        assert_eq!(error.code(), codes::OUT_INTERNAL);
    }
}

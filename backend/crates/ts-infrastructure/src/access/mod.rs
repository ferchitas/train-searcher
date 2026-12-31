//! Owner access: password, session, CSRF and rate limits.

mod controller;
pub mod guard;
pub mod password;
pub mod rate_limit;
pub mod session;

use std::sync::Arc;

use axum::Router;
use axum::middleware::from_fn;
use sqlx::SqlitePool;
use tower_sessions::cookie::Key;

use crate::shared::config::{ConfigError, Secret};
use controller::AccessState;

/// Secrets needed by the access layer.
pub struct AccessSettings {
    password_hash: Secret<String>,
    session_key: Key,
}

impl AccessSettings {
    /// `password_hash` is the owner's Argon2id PHC string; `session_key`
    /// (at least 64 bytes) encrypts the session cookie.
    ///
    /// # Errors
    /// [`ConfigError::Invalid`] if the session key is shorter than 64 bytes.
    pub fn new(
        password_hash: Secret<String>,
        session_key: &Secret<Vec<u8>>,
    ) -> Result<Self, ConfigError> {
        let session_key =
            Key::try_from(session_key.expose().as_slice()).map_err(|_| ConfigError::Invalid {
                var: "TS_SESSION_SECRET",
                reason: "must decode to at least 64 bytes".into(),
            })?;
        Ok(Self {
            password_hash,
            session_key,
        })
    }
}

/// Builds the `/v1/sessions` routes and puts `protected` behind the session
/// and CSRF guards, all sharing the SQLite session store in `pool`.
pub fn router(settings: AccessSettings, pool: SqlitePool, protected: Router) -> Router {
    let state = AccessState {
        password_hash: Arc::new(settings.password_hash),
    };
    let guarded = controller::guarded_routes()
        .merge(protected)
        .route_layer(from_fn(guard::require_csrf))
        .route_layer(from_fn(guard::require_session));
    controller::public_routes(state, Arc::new(rate_limit::LoginThrottle::default()))
        .merge(guarded)
        .layer(session::layer(pool, settings.session_key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_session_keys_shorter_than_64_bytes() {
        let result = AccessSettings::new(Secret::new("hash".into()), &Secret::new(vec![0; 63]));

        assert!(matches!(
            result,
            Err(ConfigError::Invalid {
                var: "TS_SESSION_SECRET",
                ..
            })
        ));
    }
}

//! Composition root of train-searcher: wires configuration, persistence,
//! access control, the CQRS dispatcher and the web app into one HTTPS server.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::any;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use sqlx::SqlitePool;
use tower_http::services::{ServeDir, ServeFile};
use ts_application::shared::Dispatcher;
use ts_infrastructure::access::{AccessSettings, router as access_router};
use ts_infrastructure::shared::config::{Config, ConfigError};
use ts_infrastructure::shared::db::{self, DbError};
use ts_infrastructure::shared::security_headers;

/// Time given to open connections when shutting down.
pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);

/// State shared by the API handlers of the user stories.
#[derive(Clone)]
pub struct AppState {
    /// CQRS dispatcher with every registered handler.
    pub dispatcher: Arc<Dispatcher>,
}

/// Reasons the server cannot start or keep running.
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    /// Invalid secrets or settings.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// The database cannot be opened or migrated.
    #[error(transparent)]
    Db(#[from] DbError),
    /// The TLS certificate or key cannot be loaded.
    #[error("cannot load TLS certificate/key: {0}")]
    Tls(std::io::Error),
    /// The listener failed.
    #[error("server error: {0}")]
    Io(std::io::Error),
}

/// Builds the HTTP application: `/v1` API behind access control, the web app
/// from `static_dir` (unknown paths fall back to `index.html` for client-side
/// routing) and the security headers on every response.
pub fn app(
    access: AccessSettings,
    pool: SqlitePool,
    dispatcher: Arc<Dispatcher>,
    static_dir: &Path,
) -> Router {
    let api = Router::new().with_state(AppState { dispatcher });
    let web = ServeDir::new(static_dir).fallback(ServeFile::new(static_dir.join("index.html")));
    let router = access_router(access, pool, api)
        .route("/v1/{*path}", any(|| async { StatusCode::NOT_FOUND }))
        .fallback_service(web);
    security_headers::apply(router)
}

/// Starts the HTTPS server described by `config` until `handle` shuts it down.
///
/// # Errors
/// [`ServeError`] if the database, the TLS material or the listener fail.
pub async fn serve(config: Config, handle: Handle<SocketAddr>) -> Result<(), ServeError> {
    // Ignored when a provider is already installed (e.g. several test servers).
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let tls = RustlsConfig::from_pem_file(&config.tls_cert, &config.tls_key)
        .await
        .map_err(ServeError::Tls)?;
    let pool = db::connect(&config.database_url).await?;
    let access = AccessSettings::new(config.owner_password_hash, &config.session_secret)?;
    let dispatcher = Arc::new(Dispatcher::new());
    if !config.static_dir.join("index.html").is_file() {
        tracing::warn!(dir = %config.static_dir.display(), "web app not found; run `ng build`");
    }
    let app = app(access, pool, dispatcher, &config.static_dir);
    tracing::info!(addr = %config.bind_addr, "listening (HTTPS)");
    axum_server::bind_rustls(config.bind_addr, tls)
        .handle(handle)
        .serve(app.into_make_service_with_connect_info::<SocketAddr>())
        .await
        .map_err(ServeError::Io)
}

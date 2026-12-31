//! `/v1/sessions` controller: login, current session (CSRF token) and logout.

use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, State};
use axum::http::StatusCode;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use ts_domain::shared::OwnerId;

use super::password::verify_password;
use super::rate_limit::{LoginThrottle, login_throttle};
use super::session::{CSRF_KEY, OWNER_KEY, internal, new_csrf_token, no_session};
use crate::shared::config::Secret;
use crate::shared::error_mapping::{ApiError, codes};

/// Maximum password length accepted by the contract (`LoginRequest`).
const MAX_PASSWORD_LEN: usize = 256;

/// State shared by the session handlers.
#[derive(Clone)]
pub(crate) struct AccessState {
    pub(crate) password_hash: Arc<Secret<String>>,
}

/// Contract `LoginRequest`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoginRequest {
    password: String,
}

/// Contract `SessionInfo`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionInfo {
    csrf_token: String,
}

/// Routes that need no session: login (throttled per IP) and current-session lookup.
pub(crate) fn public_routes(state: AccessState, throttle: Arc<LoginThrottle>) -> Router {
    Router::new()
        .route(
            "/v1/sessions",
            post(login).route_layer(from_fn_with_state(throttle, login_throttle)),
        )
        .route("/v1/sessions/current", get(current))
        .with_state(state)
}

/// Logout route; mounted behind the session and CSRF guards.
pub(crate) fn guarded_routes() -> Router {
    Router::new().route("/v1/sessions/current", axum::routing::delete(logout))
}

/// `POST /v1/sessions`: checks the owner password, rotates the session id
/// and stores the owner and a fresh CSRF token. Errors are generic.
async fn login(
    State(state): State<AccessState>,
    session: Session,
    body: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let malformed = || {
        ApiError::new(
            codes::IN_ACCESS_MALFORMED,
            "Petición de inicio de sesión inválida.",
        )
    };
    let Json(request) = body.map_err(|_| malformed())?;
    let length = request.password.chars().count();
    if length == 0 || length > MAX_PASSWORD_LEN {
        return Err(malformed());
    }
    let hash = Arc::clone(&state.password_hash);
    let valid =
        tokio::task::spawn_blocking(move || verify_password(&request.password, hash.expose()))
            .await
            .map_err(internal)?;
    if !valid {
        tracing::warn!("login rejected");
        return Err(ApiError::new(
            codes::IN_ACCESS_BAD_CREDENTIALS,
            "Credenciales inválidas.",
        ));
    }
    session.cycle_id().await.map_err(internal)?;
    session
        .insert(OWNER_KEY, OwnerId::default().value())
        .await
        .map_err(internal)?;
    session
        .insert(CSRF_KEY, new_csrf_token()?)
        .await
        .map_err(internal)?;
    tracing::info!("login succeeded");
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /v1/sessions/current`: returns the session CSRF token or `401`.
async fn current(session: Session) -> Result<Json<SessionInfo>, ApiError> {
    let token: Option<String> = session.get(CSRF_KEY).await.map_err(internal)?;
    token
        .map(|csrf_token| Json(SessionInfo { csrf_token }))
        .ok_or_else(no_session)
}

/// `DELETE /v1/sessions/current`: deletes the session and clears the cookie.
async fn logout(session: Session) -> Result<StatusCode, ApiError> {
    session.flush().await.map_err(internal)?;
    tracing::info!("logout");
    Ok(StatusCode::NO_CONTENT)
}

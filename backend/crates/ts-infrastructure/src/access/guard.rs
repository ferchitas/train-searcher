//! Guards for protected routes (FR-024): an authenticated session and, for
//! every non-safe method, the session CSRF token in `X-CSRF-Token`.

use axum::extract::Request;
use axum::http::Method;
use axum::middleware::Next;
use axum::response::Response;
use tower_sessions::Session;
use ts_domain::shared::OwnerId;

use super::session::{CSRF_KEY, OWNER_KEY, internal, no_session};
use crate::shared::error_mapping::{ApiError, codes};

/// CSRF header name (contract `CsrfHeader`).
pub const CSRF_HEADER: &str = "x-csrf-token";

/// Rejects requests without an authenticated session (`401 IN_ACCESS_002`)
/// and exposes the [`OwnerId`] to handlers as a request extension.
///
/// # Errors
/// [`ApiError`] `401` without session, `500` if the store fails.
pub async fn require_session(
    session: Session,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let owner: Option<i64> = session.get(OWNER_KEY).await.map_err(internal)?;
    let owner = owner
        .and_then(|id| OwnerId::new(id).ok())
        .ok_or_else(no_session)?;
    request.extensions_mut().insert(owner);
    Ok(next.run(request).await)
}

/// Rejects non-safe requests whose `X-CSRF-Token` does not match the session
/// token (`403 IN_ACCESS_003`). `GET`, `HEAD` and `OPTIONS` pass through.
///
/// # Errors
/// [`ApiError`] `403` on a missing or wrong token, `500` if the store fails.
pub async fn require_csrf(
    session: Session,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if is_safe(request.method()) {
        return Ok(next.run(request).await);
    }
    let expected: Option<String> = session.get(CSRF_KEY).await.map_err(internal)?;
    let provided = request
        .headers()
        .get(CSRF_HEADER)
        .and_then(|value| value.to_str().ok());
    match (expected, provided) {
        (Some(expected), Some(provided)) if constant_time_eq(&expected, provided) => {
            Ok(next.run(request).await)
        }
        _ => {
            tracing::warn!(method = %request.method(), path = request.uri().path(), "csrf rejected");
            Err(ApiError::new(
                codes::IN_ACCESS_BAD_CSRF,
                "Token CSRF inválido. Recarga la página.",
            ))
        }
    }
}

/// Methods that must not change state.
fn is_safe(method: &Method) -> bool {
    matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
}

/// Compares two strings without short-circuiting on the first difference.
fn constant_time_eq(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0_u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_strings_match() {
        assert!(constant_time_eq("abc", "abc"));
    }

    #[test]
    fn different_strings_do_not_match() {
        assert!(!constant_time_eq("abc", "abd"));
        assert!(!constant_time_eq("abc", "ab"));
        assert!(!constant_time_eq("", "a"));
    }

    #[test]
    fn only_reads_are_safe() {
        for method in [Method::GET, Method::HEAD, Method::OPTIONS] {
            assert!(is_safe(&method), "{method}");
        }
        for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            assert!(!is_safe(&method), "{method}");
        }
    }
}

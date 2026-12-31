//! Single point that turns `DOM_`/`IN_`/`OUT_` errors into HTTP responses
//! with the contract body `{ "error": { "code": "...", "message": "..." } }`.

use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use ts_application::shared::ApplicationError;

/// Inbound (`IN_*`) and internal error codes owned by the HTTP layer.
pub mod codes {
    /// Malformed search parameter (date, trip type, unknown city).
    pub const IN_SEARCH_MALFORMED: &str = "IN_SEARCH_001";
    /// Invalid credentials.
    pub const IN_ACCESS_BAD_CREDENTIALS: &str = "IN_ACCESS_001";
    /// Missing or expired session.
    pub const IN_ACCESS_NO_SESSION: &str = "IN_ACCESS_002";
    /// Missing or invalid CSRF token.
    pub const IN_ACCESS_BAD_CSRF: &str = "IN_ACCESS_003";
    /// Rate limit exceeded.
    pub const IN_ACCESS_TOO_MANY: &str = "IN_ACCESS_004";
    /// Malformed login request body.
    pub const IN_ACCESS_MALFORMED: &str = "IN_ACCESS_005";
    /// Unexpected internal failure (wiring bug, panic guard).
    pub const OUT_INTERNAL: &str = "OUT_INTERNAL_001";
}

/// Message returned for every `5xx`; details go to the log only (FR-027).
pub const GENERIC_SERVER_MESSAGE: &str =
    "Se ha producido un error interno. Inténtalo de nuevo más tarde.";

/// An error ready to be sent to the client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
    retry_after_secs: Option<u64>,
}

impl ApiError {
    /// Builds an error for a stable code; the HTTP status derives from the code.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: status_for(code),
            code,
            message: message.into(),
            retry_after_secs: None,
        }
    }

    /// `429` with a `Retry-After` header.
    pub fn too_many_requests(retry_after_secs: u64) -> Self {
        Self {
            retry_after_secs: Some(retry_after_secs),
            ..Self::new(
                codes::IN_ACCESS_TOO_MANY,
                "Demasiados intentos. Espera e inténtalo de nuevo.",
            )
        }
    }

    /// HTTP status.
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// Stable error code.
    pub fn code(&self) -> &'static str {
        self.code
    }
}

/// Maps a stable code to its HTTP status (data-model.md "Mapa de errores").
fn status_for(code: &str) -> StatusCode {
    match code {
        codes::IN_ACCESS_BAD_CREDENTIALS | codes::IN_ACCESS_NO_SESSION => StatusCode::UNAUTHORIZED,
        codes::IN_ACCESS_BAD_CSRF => StatusCode::FORBIDDEN,
        codes::IN_ACCESS_TOO_MANY => StatusCode::TOO_MANY_REQUESTS,
        c if c.starts_with("DOM_") || c.starts_with("IN_") => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

impl From<ApplicationError> for ApiError {
    fn from(error: ApplicationError) -> Self {
        match error {
            ApplicationError::Domain(e) => Self::new(e.code(), e.message()),
            ApplicationError::Outbound { code, detail } => {
                tracing::error!(code, detail = %detail, "outbound failure");
                Self::new(code, GENERIC_SERVER_MESSAGE)
            }
            ApplicationError::HandlerNotRegistered(name) => {
                tracing::error!(handler = name, "no handler registered");
                Self::new(codes::OUT_INTERNAL, GENERIC_SERVER_MESSAGE)
            }
        }
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: ErrorDetail<'a>,
}

#[derive(Serialize)]
struct ErrorDetail<'a> {
    code: &'a str,
    message: &'a str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let message = if self.status.is_server_error() {
            GENERIC_SERVER_MESSAGE
        } else {
            &self.message
        };
        let body = ErrorBody {
            error: ErrorDetail {
                code: self.code,
                message,
            },
        };
        let mut response = (self.status, Json(body)).into_response();
        if let Some(secs) = self.retry_after_secs {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(secs));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::{Value, json};
    use ts_domain::shared::DomainError;

    use super::*;

    async fn send(error: ApiError) -> (StatusCode, Option<String>, Value) {
        let response = error.into_response();
        let status = response.status();
        let retry = response
            .headers()
            .get(header::RETRY_AFTER)
            .map(|v| v.to_str().unwrap().to_owned());
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, retry, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn domain_errors_are_bad_requests_with_their_message() {
        let error = ApplicationError::from(DomainError::new("DOM_SEARCH_001", "same city"));

        let (status, _, body) = send(error.into()).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body,
            json!({"error": {"code": "DOM_SEARCH_001", "message": "same city"}})
        );
    }

    #[tokio::test]
    async fn inbound_codes_map_to_their_status() {
        for (code, expected) in [
            (codes::IN_SEARCH_MALFORMED, StatusCode::BAD_REQUEST),
            (codes::IN_ACCESS_BAD_CREDENTIALS, StatusCode::UNAUTHORIZED),
            (codes::IN_ACCESS_NO_SESSION, StatusCode::UNAUTHORIZED),
            (codes::IN_ACCESS_BAD_CSRF, StatusCode::FORBIDDEN),
        ] {
            let error = ApiError::new(code, "msg");
            assert_eq!((error.status(), error.code()), (expected, code));
            let (status, retry, body) = send(error).await;
            assert_eq!(status, expected, "{code}");
            assert_eq!(retry, None);
            assert_eq!(body["error"]["message"], "msg");
        }
    }

    #[tokio::test]
    async fn too_many_requests_sets_retry_after() {
        let (status, retry, body) = send(ApiError::too_many_requests(900)).await;

        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(retry.as_deref(), Some("900"));
        assert_eq!(body["error"]["code"], "IN_ACCESS_004");
    }

    #[tokio::test]
    async fn outbound_errors_hide_their_detail() {
        let error = ApplicationError::Outbound {
            code: "OUT_PERSIST_001",
            detail: "database is locked at /secret/path".into(),
        };

        let (status, _, body) = send(error.into()).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "OUT_PERSIST_001");
        assert_eq!(body["error"]["message"], GENERIC_SERVER_MESSAGE);
    }

    #[tokio::test]
    async fn missing_handlers_are_generic_internal_errors() {
        let (status, _, body) = send(ApplicationError::HandlerNotRegistered("Q").into()).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            body,
            json!({"error": {"code": "OUT_INTERNAL_001", "message": GENERIC_SERVER_MESSAGE}})
        );
    }

    #[tokio::test]
    async fn server_errors_never_expose_custom_messages() {
        let (_, _, body) = send(ApiError::new("OUT_X_001", "stack trace")).await;

        assert_eq!(body["error"]["message"], GENERIC_SERVER_MESSAGE);
    }
}

//! Component test of owner access (FR-023, FR-024): login, session cookie,
//! CSRF and the guard on protected routes. Responses checked against the contract.

mod support;

use std::sync::{Arc, OnceLock};

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::response::Response;
use axum::routing::get;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use ts_infrastructure::access::password::hash_password;
use ts_infrastructure::access::rate_limit::{SEARCH_MAX, WindowLimiter, search_limit};
use ts_infrastructure::access::{AccessSettings, router};
use ts_infrastructure::shared::config::Secret;
use ts_infrastructure::shared::db;

use support::contract::assert_matches_schema;

const PASSWORD: &str = "correct horse battery";

fn password_hash() -> String {
    static HASH: OnceLock<String> = OnceLock::new();
    HASH.get_or_init(|| hash_password(PASSWORD).unwrap())
        .clone()
}

async fn app() -> Router {
    let pool = db::connect("sqlite::memory:").await.unwrap();
    let settings = AccessSettings::new(
        Secret::new(password_hash()),
        &Secret::new((0..64).collect()),
    )
    .unwrap();
    let limiter = Arc::new(WindowLimiter::searches());
    let protected = Router::new()
        .route(
            "/v1/ping",
            get(|| async { "pong" }).post(|| async { "posted" }),
        )
        .route(
            "/v1/limited",
            get(|| async { "ok" }).route_layer(from_fn_with_state(limiter, search_limit)),
        );
    router(settings, pool, protected)
}

fn request(
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    csrf: Option<&str>,
    body: Option<Value>,
) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    if let Some(csrf) = csrf {
        builder = builder.header("x-csrf-token", csrf);
    }
    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    }
}

async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone().oneshot(request).await.unwrap()
}

async fn json_body(response: Response) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

fn set_cookie(response: &Response) -> Option<String> {
    response
        .headers()
        .get(header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().to_owned())
}

/// `name=value` part of the `Set-Cookie` header.
fn cookie_pair(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap().to_owned()
}

async fn login(app: &Router, cookie: Option<&str>) -> String {
    let response = send(
        app,
        request(
            Method::POST,
            "/v1/sessions",
            cookie,
            None,
            Some(json!({"password": PASSWORD})),
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    cookie_pair(&set_cookie(&response).expect("session cookie"))
}

async fn csrf_token(app: &Router, cookie: &str) -> String {
    let response = send(
        app,
        request(
            Method::GET,
            "/v1/sessions/current",
            Some(cookie),
            None,
            None,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    json_body(response).await["csrfToken"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn assert_error(response: Response, status: StatusCode, code: &str) {
    assert_eq!(response.status(), status);
    let body = json_body(response).await;
    assert_matches_schema("ErrorResponse", &body);
    assert_eq!(body["error"]["code"], code);
}

#[tokio::test]
async fn login_sets_a_hardened_session_cookie() {
    let app = app().await;

    let response = send(
        &app,
        request(
            Method::POST,
            "/v1/sessions",
            None,
            None,
            Some(json!({"password": PASSWORD})),
        ),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let cookie = set_cookie(&response).expect("session cookie");
    assert!(cookie.starts_with("ts_session="), "{cookie}");
    for flag in ["HttpOnly", "Secure", "SameSite=Strict", "Path=/"] {
        assert!(cookie.contains(flag), "missing {flag} in {cookie}");
    }
}

#[tokio::test]
async fn wrong_password_is_a_generic_unauthorized_error() {
    let app = app().await;

    let response = send(
        &app,
        request(
            Method::POST,
            "/v1/sessions",
            None,
            None,
            Some(json!({"password": "nope"})),
        ),
    )
    .await;

    assert_eq!(set_cookie(&response), None);
    assert_error(response, StatusCode::UNAUTHORIZED, "IN_ACCESS_001").await;
}

#[tokio::test]
async fn malformed_login_bodies_are_bad_requests() {
    let app = app().await;

    for body in [
        json!({"password": PASSWORD, "extra": 1}),
        json!({}),
        json!({"password": ""}),
    ] {
        let response = send(
            &app,
            request(Method::POST, "/v1/sessions", None, None, Some(body.clone())),
        )
        .await;
        assert_error(response, StatusCode::BAD_REQUEST, "IN_ACCESS_005").await;
    }
}

#[tokio::test]
async fn current_session_returns_a_csrf_token() {
    let app = app().await;
    let cookie = login(&app, None).await;

    let response = send(
        &app,
        request(
            Method::GET,
            "/v1/sessions/current",
            Some(&cookie),
            None,
            None,
        ),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_matches_schema("SessionInfo", &body);
    assert!(body["csrfToken"].as_str().unwrap().len() >= 32);
}

#[tokio::test]
async fn current_session_without_cookie_is_unauthorized() {
    let app = app().await;

    let response = send(
        &app,
        request(Method::GET, "/v1/sessions/current", None, None, None),
    )
    .await;

    assert_error(response, StatusCode::UNAUTHORIZED, "IN_ACCESS_002").await;
}

#[tokio::test]
async fn forged_cookies_are_unauthorized() {
    let app = app().await;

    let response = send(
        &app,
        request(
            Method::GET,
            "/v1/sessions/current",
            Some("ts_session=forged"),
            None,
            None,
        ),
    )
    .await;

    assert_error(response, StatusCode::UNAUTHORIZED, "IN_ACCESS_002").await;
}

#[tokio::test]
async fn logout_without_csrf_is_forbidden() {
    let app = app().await;
    let cookie = login(&app, None).await;

    let response = send(
        &app,
        request(
            Method::DELETE,
            "/v1/sessions/current",
            Some(&cookie),
            None,
            None,
        ),
    )
    .await;

    assert_error(response, StatusCode::FORBIDDEN, "IN_ACCESS_003").await;
}

#[tokio::test]
async fn logout_with_a_wrong_csrf_is_forbidden() {
    let app = app().await;
    let cookie = login(&app, None).await;

    let response = send(
        &app,
        request(
            Method::DELETE,
            "/v1/sessions/current",
            Some(&cookie),
            Some("wrong"),
            None,
        ),
    )
    .await;

    assert_error(response, StatusCode::FORBIDDEN, "IN_ACCESS_003").await;
}

#[tokio::test]
async fn logout_closes_the_session() {
    let app = app().await;
    let cookie = login(&app, None).await;
    let csrf = csrf_token(&app, &cookie).await;

    let response = send(
        &app,
        request(
            Method::DELETE,
            "/v1/sessions/current",
            Some(&cookie),
            Some(&csrf),
            None,
        ),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let after = send(
        &app,
        request(
            Method::GET,
            "/v1/sessions/current",
            Some(&cookie),
            None,
            None,
        ),
    )
    .await;
    assert_error(after, StatusCode::UNAUTHORIZED, "IN_ACCESS_002").await;
}

#[tokio::test]
async fn login_rotates_the_session_id() {
    let app = app().await;
    let first = login(&app, None).await;

    let second = login(&app, Some(&first)).await;

    assert_ne!(first, second);
    let old = send(
        &app,
        request(
            Method::GET,
            "/v1/sessions/current",
            Some(&first),
            None,
            None,
        ),
    )
    .await;
    assert_error(old, StatusCode::UNAUTHORIZED, "IN_ACCESS_002").await;
    csrf_token(&app, &second).await;
}

#[tokio::test]
async fn protected_routes_require_a_session() {
    let app = app().await;

    let response = send(&app, request(Method::GET, "/v1/ping", None, None, None)).await;

    assert_error(response, StatusCode::UNAUTHORIZED, "IN_ACCESS_002").await;
}

#[tokio::test]
async fn protected_reads_pass_with_a_session() {
    let app = app().await;
    let cookie = login(&app, None).await;

    let response = send(
        &app,
        request(Method::GET, "/v1/ping", Some(&cookie), None, None),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn protected_writes_require_the_csrf_token() {
    let app = app().await;
    let cookie = login(&app, None).await;
    let csrf = csrf_token(&app, &cookie).await;

    let without = send(
        &app,
        request(Method::POST, "/v1/ping", Some(&cookie), None, None),
    )
    .await;
    let with = send(
        &app,
        request(Method::POST, "/v1/ping", Some(&cookie), Some(&csrf), None),
    )
    .await;

    assert_error(without, StatusCode::FORBIDDEN, "IN_ACCESS_003").await;
    assert_eq!(with.status(), StatusCode::OK);
}

#[tokio::test]
async fn repeated_failed_logins_block_the_client() {
    let app = app().await;
    let wrong = || {
        request(
            Method::POST,
            "/v1/sessions",
            None,
            None,
            Some(json!({"password": "nope"})),
        )
    };
    for _ in 0..5 {
        assert_eq!(send(&app, wrong()).await.status(), StatusCode::UNAUTHORIZED);
    }

    let response = send(
        &app,
        request(
            Method::POST,
            "/v1/sessions",
            None,
            None,
            Some(json!({"password": PASSWORD})),
        ),
    )
    .await;

    assert_eq!(response.headers()[header::RETRY_AFTER], "900");
    assert_eq!(set_cookie(&response), None);
    assert_error(response, StatusCode::TOO_MANY_REQUESTS, "IN_ACCESS_004").await;
}

#[tokio::test]
async fn searches_are_limited_per_session() {
    let app = app().await;
    let cookie = login(&app, None).await;
    let limited = || request(Method::GET, "/v1/limited", Some(&cookie), None, None);
    for _ in 0..SEARCH_MAX {
        assert_eq!(send(&app, limited()).await.status(), StatusCode::OK);
    }

    let response = send(&app, limited()).await;

    assert!(response.headers().contains_key(header::RETRY_AFTER));
    assert_error(response, StatusCode::TOO_MANY_REQUESTS, "IN_ACCESS_004").await;
    let other = login(&app, None).await;
    let fresh = send(
        &app,
        request(Method::GET, "/v1/limited", Some(&other), None, None),
    )
    .await;
    assert_eq!(fresh.status(), StatusCode::OK);
}

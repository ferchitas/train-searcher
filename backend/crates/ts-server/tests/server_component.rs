//! Component test of the composition root: web app fallback, `/v1` routing,
//! security headers and HTTPS startup/shutdown.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use axum_server::Handle;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use http_body_util::BodyExt;
use tower::ServiceExt;
use ts_application::shared::Dispatcher;
use ts_infrastructure::access::AccessSettings;
use ts_infrastructure::shared::config::{Config, Secret};
use ts_infrastructure::shared::db;
use ts_server::{ServeError, app, serve};

const INDEX: &str = "<!doctype html><title>train-searcher</title>";

fn web_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), INDEX).unwrap();
    std::fs::write(dir.path().join("main.js"), "console.log(1)").unwrap();
    dir
}

async fn test_app(static_dir: &Path) -> Router {
    let pool = db::connect("sqlite::memory:").await.unwrap();
    let access = AccessSettings::new(
        Secret::new("$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$aGFzaA".to_owned()),
        &Secret::new(vec![7; 64]),
    )
    .unwrap();
    app(access, pool, Arc::new(Dispatcher::new()), static_dir)
}

async fn get(app: &Router, uri: &str) -> Response {
    let request = Request::get(uri).body(Body::empty()).unwrap();
    app.clone().oneshot(request).await.unwrap()
}

async fn text(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn serves_the_web_app() {
    let dir = web_dir();
    let app = test_app(dir.path()).await;

    let index = get(&app, "/").await;
    let asset = get(&app, "/main.js").await;

    assert_eq!(index.status(), StatusCode::OK);
    assert_eq!(text(index).await, INDEX);
    assert_eq!(asset.status(), StatusCode::OK);
    assert_eq!(text(asset).await, "console.log(1)");
}

#[tokio::test]
async fn client_routes_fall_back_to_index() {
    let dir = web_dir();
    let app = test_app(dir.path()).await;

    let response = get(&app, "/login").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text(response).await, INDEX);
}

#[tokio::test]
async fn unknown_api_paths_are_not_found() {
    let dir = web_dir();
    let app = test_app(dir.path()).await;

    let response = get(&app, "/v1/nope").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(text(response).await.is_empty());
}

#[tokio::test]
async fn api_routes_are_protected() {
    let dir = web_dir();
    let app = test_app(dir.path()).await;

    let response = get(&app, "/v1/sessions/current").await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn every_response_has_security_headers() {
    let dir = web_dir();
    let app = test_app(dir.path()).await;

    for uri in ["/", "/login", "/v1/nope", "/v1/sessions/current"] {
        let response = get(&app, uri).await;
        let headers = response.headers();
        for name in [
            header::CONTENT_SECURITY_POLICY,
            header::STRICT_TRANSPORT_SECURITY,
            header::X_CONTENT_TYPE_OPTIONS,
            header::REFERRER_POLICY,
        ] {
            assert!(headers.contains_key(&name), "{uri} lacks {name}");
        }
    }
}

/// Configuration for a local server with a fresh self-signed certificate.
fn config(dir: &Path, database_url: &str) -> Config {
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    std::fs::write(dir.join("cert.pem"), cert.cert.pem()).unwrap();
    std::fs::write(dir.join("key.pem"), cert.signing_key.serialize_pem()).unwrap();
    let vars: HashMap<&str, String> = HashMap::from([
        (
            "TS_OWNER_PASSWORD_HASH",
            "$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA".to_owned(),
        ),
        ("TS_SESSION_SECRET", STANDARD.encode([1_u8; 64])),
        ("TS_BIND_ADDR", "127.0.0.1:0".to_owned()),
        ("TS_TLS_CERT", dir.join("cert.pem").display().to_string()),
        ("TS_TLS_KEY", dir.join("key.pem").display().to_string()),
        ("TS_DATABASE_URL", database_url.to_owned()),
        (
            "TS_STATIC_DIR",
            dir.join("missing-web").display().to_string(),
        ),
    ]);
    Config::from_lookup(|name| vars.get(name).cloned()).unwrap()
}

#[tokio::test]
async fn serves_https_until_shut_down() {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("sqlite://{}", dir.path().join("db/ts.db").display());
    let handle = Handle::new();
    let server = tokio::spawn(serve(config(dir.path(), &url), handle.clone()));

    let addr = tokio::time::timeout(Duration::from_secs(10), handle.listening())
        .await
        .unwrap()
        .expect("server listening");
    tokio::net::TcpStream::connect(addr).await.unwrap();
    handle.graceful_shutdown(Some(Duration::from_secs(1)));

    server.await.unwrap().unwrap();
    assert!(dir.path().join("db/ts.db").exists());
}

#[tokio::test]
async fn refuses_to_start_without_tls_material() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = config(dir.path(), "sqlite::memory:");
    config.tls_key = dir.path().join("absent.pem");

    let error = serve(config, Handle::new()).await.unwrap_err();

    assert!(matches!(error, ServeError::Tls(_)), "{error}");
}

#[tokio::test]
async fn refuses_to_start_without_database() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path(), "postgres://nope");

    let error = serve(config, Handle::new()).await.unwrap_err();

    assert!(matches!(error, ServeError::Db(_)), "{error}");
}

#[tokio::test]
async fn reports_listener_failures() {
    let dir = tempfile::tempdir().unwrap();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut config = config(dir.path(), "sqlite::memory:");
    config.bind_addr = taken.local_addr().unwrap();

    let error = serve(config, Handle::new()).await.unwrap_err();

    assert!(matches!(error, ServeError::Io(_)), "{error}");
}

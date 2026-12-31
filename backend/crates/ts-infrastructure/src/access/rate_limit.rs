//! Rate limits (R5, SC-006), in memory:
//! - login: 5 failed attempts per minute per IP block that IP for 15 minutes;
//! - searches: 10 per minute per session.
//!
//! `tower_governor` counts every request, not failures, so a small sliding
//! window limiter is used instead.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use tower_sessions::Session;

use super::session::no_session;
use crate::shared::error_mapping::ApiError;

/// Failed logins tolerated per IP inside [`LOGIN_WINDOW`].
pub const LOGIN_MAX_FAILURES: usize = 5;
/// Window used to count failed logins.
pub const LOGIN_WINDOW: Duration = Duration::from_secs(60);
/// Block applied once an IP reaches [`LOGIN_MAX_FAILURES`].
pub const LOGIN_BLOCK: Duration = Duration::from_secs(15 * 60);
/// Searches allowed per session inside [`SEARCH_WINDOW`].
pub const SEARCH_MAX: usize = 10;
/// Window used to count searches.
pub const SEARCH_WINDOW: Duration = Duration::from_secs(60);
/// Map size above which stale entries are swept.
const SWEEP_THRESHOLD: usize = 1024;

/// Locks `mutex`, recovering the data if a holder panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Whole seconds until `until`, rounded up and at least 1.
fn seconds_until(until: Instant, now: Instant) -> u64 {
    let remaining = until.saturating_duration_since(now);
    remaining
        .as_secs()
        .saturating_add(u64::from(remaining.subsec_nanos() > 0))
        .max(1)
}

/// Sliding window of event instants.
#[derive(Debug, Default)]
struct Window(VecDeque<Instant>);

impl Window {
    /// Drops events older than `window` before `now`.
    fn prune(&mut self, now: Instant, window: Duration) {
        while self
            .0
            .front()
            .is_some_and(|t| now.saturating_duration_since(*t) >= window)
        {
            self.0.pop_front();
        }
    }
}

/// Failed login state of one IP.
#[derive(Debug, Default)]
struct LoginEntry {
    failures: Window,
    blocked_until: Option<Instant>,
}

/// Counts failed logins per IP and blocks abusive IPs.
#[derive(Debug, Default)]
pub struct LoginThrottle {
    entries: Mutex<HashMap<IpAddr, LoginEntry>>,
}

impl LoginThrottle {
    /// `Err(seconds)` until the block of `ip` ends; `Ok` otherwise.
    ///
    /// # Errors
    /// Remaining block in seconds (for `Retry-After`).
    pub fn check(&self, ip: IpAddr, now: Instant) -> Result<(), u64> {
        match lock(&self.entries).get(&ip).and_then(|e| e.blocked_until) {
            Some(until) if until > now => Err(seconds_until(until, now)),
            _ => Ok(()),
        }
    }

    /// Records a failed login of `ip`; the [`LOGIN_MAX_FAILURES`]-th failure
    /// inside [`LOGIN_WINDOW`] blocks it for [`LOGIN_BLOCK`].
    pub fn record_failure(&self, ip: IpAddr, now: Instant) {
        let mut entries = lock(&self.entries);
        if entries.len() > SWEEP_THRESHOLD {
            entries.retain(|_, e| {
                e.failures.prune(now, LOGIN_WINDOW);
                !e.failures.0.is_empty() || e.blocked_until.is_some_and(|until| until > now)
            });
        }
        let entry = entries.entry(ip).or_default();
        entry.failures.prune(now, LOGIN_WINDOW);
        entry.failures.0.push_back(now);
        if entry.failures.0.len() >= LOGIN_MAX_FAILURES {
            entry.failures.0.clear();
            entry.blocked_until = Some(now + LOGIN_BLOCK);
            tracing::warn!(ip = %ip, "login blocked after repeated failures");
        }
    }

    /// Forgets the failures of `ip` after a successful login.
    pub fn record_success(&self, ip: IpAddr) {
        lock(&self.entries).remove(&ip);
    }
}

/// Allows `max` events per key inside `window`.
#[derive(Debug)]
pub struct WindowLimiter {
    max: usize,
    window: Duration,
    hits: Mutex<HashMap<String, Window>>,
}

impl WindowLimiter {
    /// Limiter of `max` events per `window`.
    #[must_use]
    pub fn new(max: usize, window: Duration) -> Self {
        Self {
            max,
            window,
            hits: Mutex::new(HashMap::new()),
        }
    }

    /// Limiter for searches: [`SEARCH_MAX`] per [`SEARCH_WINDOW`].
    #[must_use]
    pub fn searches() -> Self {
        Self::new(SEARCH_MAX, SEARCH_WINDOW)
    }

    /// Counts an event for `key`.
    ///
    /// # Errors
    /// Seconds until the next event is allowed, when the limit is reached.
    pub fn hit(&self, key: &str, now: Instant) -> Result<(), u64> {
        let mut hits = lock(&self.hits);
        if hits.len() > SWEEP_THRESHOLD {
            hits.retain(|_, w| {
                w.prune(now, self.window);
                !w.0.is_empty()
            });
        }
        let window = hits.entry(key.to_owned()).or_default();
        window.prune(now, self.window);
        if let Some(oldest) = window.0.front().filter(|_| window.0.len() >= self.max) {
            return Err(seconds_until(*oldest + self.window, now));
        }
        window.0.push_back(now);
        Ok(())
    }
}

/// Client IP from the connection; unspecified when unknown (tests).
fn client_ip(request: &Request) -> IpAddr {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED), |info| info.0.ip())
}

/// Middleware for `POST /v1/sessions`: answers `429` while the client IP is
/// blocked and records the outcome (`401` failure, `2xx` success).
pub async fn login_throttle(
    State(throttle): State<Arc<LoginThrottle>>,
    request: Request,
    next: Next,
) -> Response {
    let ip = client_ip(&request);
    if let Err(retry_after) = throttle.check(ip, Instant::now()) {
        return ApiError::too_many_requests(retry_after).into_response();
    }
    let response = next.run(request).await;
    match response.status() {
        StatusCode::UNAUTHORIZED => throttle.record_failure(ip, Instant::now()),
        status if status.is_success() => throttle.record_success(ip),
        _ => {}
    }
    response
}

/// Middleware for search routes: [`SEARCH_MAX`] requests per session and
/// minute, then `429` with `Retry-After`. Must run behind the session guard.
///
/// # Errors
/// [`ApiError`] `429` over the limit, `401` without a stored session.
pub async fn search_limit(
    State(limiter): State<Arc<WindowLimiter>>,
    session: Session,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let id = session.id().ok_or_else(no_session)?;
    limiter
        .hit(&id.to_string(), Instant::now())
        .map_err(ApiError::too_many_requests)?;
    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    const IP: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
    const OTHER_IP: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2));

    fn fail(throttle: &LoginThrottle, ip: IpAddr, now: Instant, times: usize) {
        for _ in 0..times {
            throttle.record_failure(ip, now);
        }
    }

    #[test]
    fn four_failures_do_not_block() {
        let throttle = LoginThrottle::default();
        let now = Instant::now();

        fail(&throttle, IP, now, LOGIN_MAX_FAILURES - 1);

        assert_eq!(throttle.check(IP, now), Ok(()));
    }

    #[test]
    fn five_failures_block_for_fifteen_minutes() {
        let throttle = LoginThrottle::default();
        let now = Instant::now();

        fail(&throttle, IP, now, LOGIN_MAX_FAILURES);

        assert_eq!(throttle.check(IP, now), Err(900));
        assert_eq!(
            throttle.check(IP, now + Duration::from_millis(899_500)),
            Err(1)
        );
        assert_eq!(throttle.check(IP, now + LOGIN_BLOCK), Ok(()));
    }

    #[test]
    fn failures_older_than_a_minute_are_forgotten() {
        let throttle = LoginThrottle::default();
        let now = Instant::now();

        fail(&throttle, IP, now, LOGIN_MAX_FAILURES - 1);
        throttle.record_failure(IP, now + LOGIN_WINDOW);

        assert_eq!(throttle.check(IP, now + LOGIN_WINDOW), Ok(()));
    }

    #[test]
    fn ips_are_independent() {
        let throttle = LoginThrottle::default();
        let now = Instant::now();

        fail(&throttle, IP, now, LOGIN_MAX_FAILURES);

        assert_eq!(throttle.check(OTHER_IP, now), Ok(()));
    }

    #[test]
    fn success_resets_failures() {
        let throttle = LoginThrottle::default();
        let now = Instant::now();

        fail(&throttle, IP, now, LOGIN_MAX_FAILURES - 1);
        throttle.record_success(IP);
        throttle.record_failure(IP, now);

        assert_eq!(throttle.check(IP, now), Ok(()));
    }

    #[test]
    fn stale_login_entries_are_swept() {
        let throttle = LoginThrottle::default();
        let now = Instant::now();
        for i in 0..=SWEEP_THRESHOLD {
            let ip = IpAddr::V6(std::net::Ipv6Addr::from(u128::try_from(i).unwrap()));
            throttle.record_failure(ip, now);
        }

        throttle.record_failure(IP, now + LOGIN_WINDOW);

        assert_eq!(lock(&throttle.entries).len(), 1);
    }

    #[test]
    fn window_allows_up_to_the_limit() {
        let limiter = WindowLimiter::searches();
        let now = Instant::now();

        for _ in 0..SEARCH_MAX {
            assert_eq!(limiter.hit("s", now), Ok(()));
        }

        assert_eq!(limiter.hit("s", now + Duration::from_secs(20)), Err(40));
        assert_eq!(limiter.hit("other", now), Ok(()));
        assert_eq!(limiter.hit("s", now + SEARCH_WINDOW), Ok(()));
    }

    #[test]
    fn stale_window_entries_are_swept() {
        let limiter = WindowLimiter::new(1, Duration::from_secs(1));
        let now = Instant::now();
        for i in 0..=SWEEP_THRESHOLD {
            limiter.hit(&i.to_string(), now).unwrap();
        }

        limiter.hit("fresh", now + Duration::from_secs(1)).unwrap();

        assert_eq!(lock(&limiter.hits).len(), 1);
    }

    #[test]
    fn client_ip_comes_from_connect_info() {
        let mut request = Request::new(axum::body::Body::empty());
        assert_eq!(client_ip(&request), IpAddr::V4(Ipv4Addr::UNSPECIFIED));

        request
            .extensions_mut()
            .insert(ConnectInfo(SocketAddr::new(IP, 443)));

        assert_eq!(client_ip(&request), IP);
    }
}

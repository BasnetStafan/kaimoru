//! In-memory rate limits for the `/api/v1` surface
//! (internal themes design record §4.5).
//!
//! The shape is the codebase's own — the MCP cart limiter
//! and the login throttle are both process-local fixed
//! windows, disposable by design: a restart resets the
//! allowances, and a multi-process deployment would need
//! the counters in the database, the same caveat those
//! limiters already carry. Three families:
//!
//! - reads: 600 / 60 s per IP across the catalog reads —
//!   a themed page legitimately makes several calls per
//!   view, so the ceiling is an abuse bound, not shaping.
//! - cart writes: 120 / 60 s per cart owner (the MCP
//!   per-principal number), keyed by session.
//! - beacon: 30 / 60 s per IP for theme error reports.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use tower_sessions::Session;

use super::api_error;

/// Read calls allowed per IP inside one window.
pub const READ_CALLS_PER_WINDOW: u32 = 600;
/// Cart writes allowed per session inside one window.
pub const CART_WRITE_CALLS_PER_WINDOW: u32 = 120;
/// Error-beacon reports allowed per IP inside one window.
pub const BEACON_CALLS_PER_WINDOW: u32 = 30;
/// The window every family shares.
pub const WINDOW: Duration = Duration::from_secs(60);

/// One family's counters: key → (window start, calls).
/// The lock is never held across an await; a poisoned
/// lock recovers its contents rather than panicking (the
/// counts are advisory state) — the MCP limiter's shape.
struct Family {
    limit: u32,
    windows: LazyLock<Mutex<HashMap<String, (Instant, u32)>>>,
}

impl Family {
    const fn new(limit: u32) -> Self {
        Self {
            limit,
            windows: LazyLock::new(|| Mutex::new(HashMap::new())),
        }
    }

    /// Whether one more call from `key` is allowed at
    /// `now`, recording it when it is.
    fn allow(&self, key: &str, now: Instant) -> bool {
        let mut windows = self
            .windows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let entry = windows.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= WINDOW {
            *entry = (now, 0);
        }
        entry.1 += 1;
        entry.1 <= self.limit
    }
}

static READS: Family = Family::new(READ_CALLS_PER_WINDOW);
static CART_WRITES: Family = Family::new(CART_WRITE_CALLS_PER_WINDOW);
static BEACON: Family = Family::new(BEACON_CALLS_PER_WINDOW);

/// Whether one more error-beacon report from `ip` is
/// allowed (the beacon handler checks its own family —
/// it is a POST on the read router, so the read window
/// alone would be too loose for untrusted telemetry).
pub fn beacon_allowed(ip: &str) -> bool {
    BEACON.allow(ip, Instant::now())
}

/// The client IP under the shared rule (proxy headers
/// honoured only when the deployment trusts them).
fn ip_of(req: &Request) -> String {
    match req.extensions().get::<ConnectInfo<SocketAddr>>() {
        Some(ConnectInfo(addr)) => crate::session::client_ip(addr, req.headers()),
        None => "unknown".to_string(),
    }
}

/// The 429 every family answers, in the API's error shape.
fn rate_limited() -> Response {
    api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited")
}

/// Middleware for the v1 read router: the per-IP read
/// ceiling of §4.5.
pub async fn limit_reads(req: Request, next: Next) -> Response {
    if READS.allow(&ip_of(&req), Instant::now()) {
        next.run(req).await
    } else {
        rate_limited()
    }
}

/// Middleware for the v1 session router: POSTs (cart and
/// wishlist writes) draw from the per-owner write budget,
/// keyed by the session id — the cart owner's stable
/// handle on this surface — with the IP as the fallback
/// for a session that has no id yet. Reads pass through:
/// the read ceiling lives on the read router, and the
/// session router's own GETs are the visitor's cart and
/// wishlist, bounded by the session itself.
pub async fn limit_session_writes(req: Request, next: Next) -> Response {
    if req.method() != axum::http::Method::POST {
        return next.run(req).await;
    }
    let key = match req.extensions().get::<Session>() {
        Some(session) => session
            .id()
            .map(|id| format!("session:{id}"))
            .unwrap_or_else(|| format!("ip:{}", ip_of(&req))),
        None => format!("ip:{}", ip_of(&req)),
    };
    if CART_WRITES.allow(&key, Instant::now()) {
        next.run(req).await
    } else {
        rate_limited()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_allows_up_to_the_limit_then_refuses() {
        let family = Family::new(3);
        let now = Instant::now();
        assert!(family.allow("k", now));
        assert!(family.allow("k", now));
        assert!(family.allow("k", now));
        assert!(!family.allow("k", now));
    }

    #[test]
    fn window_resets_after_the_span() {
        let family = Family::new(1);
        let now = Instant::now();
        assert!(family.allow("k", now));
        assert!(!family.allow("k", now));
        assert!(family.allow("k", now + WINDOW + Duration::from_secs(1)));
    }

    #[test]
    fn keys_have_independent_budgets() {
        let family = Family::new(1);
        let now = Instant::now();
        assert!(family.allow("a", now));
        assert!(family.allow("b", now));
        assert!(!family.allow("a", now));
    }
}

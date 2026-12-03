//! The theme error beacon (internal themes design record Addendum A
//! §A.6): theme JS errors, reported from visitors'
//! browsers to `POST /api/v1/theme-errors`.
//!
//! Unauthenticated (a guest's page must be able to
//! report), rate-limited, payload-capped, logged at warn
//! level and never stored (SDK-7). Arrivals are treated
//! as untrusted telemetry: the shape is validated whole
//! or the report is dropped whole, and the endpoint
//! answers 204 to everything inside the rate budget —
//! a distinguishable refusal would only teach a prober
//! the shape rules.

use std::net::SocketAddr;

use axum::body::Bytes;
use axum::extract::ConnectInfo;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::api::api_error;

/// The beacon's body cap, enforced before parsing.
pub const BEACON_BODY_CAP: usize = 4_096;
/// The beacon's message cap, in characters.
const BEACON_MESSAGE_CAP: usize = 500;
/// The beacon's stack cap, in characters.
const BEACON_STACK_CAP: usize = 2_000;
/// The beacon's route-path cap, in characters.
const BEACON_PATH_CAP: usize = 200;

/// A validated beacon report, ready to log. Validation
/// is total: any shape failure drops the whole report.
pub struct BeaconReport {
    /// Theme id the report names (may be absent).
    pub theme_id: Option<i64>,
    /// Route slot the error happened on.
    pub slot: String,
    /// Route path (query string already stripped by the SDK).
    pub path: String,
    /// Error message, truncated to the cap.
    pub message: String,
    /// Truncated stack, when the report carries one.
    pub stack: Option<String>,
}

/// Validates one beacon payload. Pure, so the shape
/// rules are unit-testable without a request.
pub fn validate_beacon(value: &serde_json::Value) -> Option<BeaconReport> {
    let object = value.as_object()?;
    let message = object.get("message")?.as_str()?;
    if message.is_empty() || message.chars().count() > BEACON_MESSAGE_CAP {
        return None;
    }
    let theme_id = match object.get("theme_id") {
        None | Some(serde_json::Value::Null) => None,
        Some(v) => Some(v.as_i64()?),
    };
    let slot = object
        .get("slot")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if slot.chars().count() > 20 {
        return None;
    }
    let path = object
        .get("path")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if path.chars().count() > BEACON_PATH_CAP || (!path.is_empty() && !path.starts_with('/')) {
        return None;
    }
    let stack = match object.get("stack") {
        None | Some(serde_json::Value::Null) => None,
        Some(v) => {
            let stack = v.as_str()?;
            if stack.chars().count() > BEACON_STACK_CAP {
                return None;
            }
            Some(stack.to_string())
        }
    };
    Some(BeaconReport {
        theme_id,
        slot,
        path,
        message: message.to_string(),
        stack,
    })
}

/// `POST /api/v1/theme-errors` — the theme JS error
/// beacon. Answers 204 to every arrival inside the rate
/// budget, valid or not: telemetry is fire-and-forget.
pub async fn theme_errors(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    let ip = crate::session::client_ip(&addr, &headers);
    if !crate::api::rate_limit::beacon_allowed(&ip) {
        return api_error(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }
    if body.len() <= BEACON_BODY_CAP
        && let Ok(value) = serde_json::from_slice::<serde_json::Value>(&body)
        && let Some(report) = validate_beacon(&value)
    {
        tracing::warn!(
            theme_id = report.theme_id,
            slot = report.slot.as_str(),
            path = report.path.as_str(),
            message = report.message.as_str(),
            stack = report.stack.as_deref().unwrap_or(""),
            "theme js error (beacon)"
        );
    }
    StatusCode::NO_CONTENT.into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(json: &str) -> Option<BeaconReport> {
        validate_beacon(&serde_json::from_str(json).expect("fixture parses"))
    }

    #[test]
    fn beacon_accepts_a_minimal_report() {
        let r = report(r#"{"message":"boom"}"#).expect("valid");
        assert_eq!(r.message, "boom");
        assert_eq!(r.theme_id, None);
    }

    #[test]
    fn beacon_accepts_a_full_report() {
        let r = report(
            r#"{"message":"x is not a function","theme_id":3,"slot":"product","path":"/products/9","stack":"at f (theme.js:1)"}"#,
        )
        .expect("valid");
        assert_eq!(r.theme_id, Some(3));
        assert_eq!(r.slot, "product");
        assert_eq!(r.path, "/products/9");
    }

    #[test]
    fn beacon_drops_a_report_without_a_message() {
        assert!(report(r#"{"slot":"home"}"#).is_none());
        assert!(report(r#"{"message":""}"#).is_none());
        assert!(report(r#"{"message":42}"#).is_none());
    }

    #[test]
    fn beacon_drops_oversized_or_misshapen_fields() {
        let long = "x".repeat(BEACON_MESSAGE_CAP + 1);
        assert!(report(&format!(r#"{{"message":"{long}"}}"#)).is_none());
        assert!(report(r#"{"message":"m","path":"https://evil.example/x"}"#).is_none());
        assert!(report(r#"{"message":"m","theme_id":"3"}"#).is_none());
    }
}

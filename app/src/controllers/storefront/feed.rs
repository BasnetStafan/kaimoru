//! Google product feed controller (MERCHANT_FEATURES_SPEC
//! section 6). Serves the Merchant Center feed document.
//! It mounts with the crawler documents (see routes.rs):
//! a feed fetch carries no session and must not create
//! one.

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use sqlx::PgPool;

use crate::services::feed_service;

/// The feed changes only when the catalog does, so an
/// hour of shared caching matches the sitemap's terms.
const FEED_CACHE: &str = "public, max-age=3600";

/// Routes owned by the feed controller.
pub fn router() -> Router<PgPool> {
    Router::new().route("/feed/google.xml", get(google_feed))
}

/// Handles GET /feed/google.xml with the feed for the
/// store's public base URL.
async fn google_feed(State(pool): State<PgPool>, headers: HeaderMap) -> Response {
    let base = super::sitemap::base_url(&headers);
    match feed_service::google_feed_xml(&pool, &base).await {
        Ok(xml) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/xml; charset=utf-8"),
                (header::CACHE_CONTROL, FEED_CACHE),
            ],
            xml,
        )
            .into_response(),
        Err(e) => {
            tracing::error!("google feed generation failed: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

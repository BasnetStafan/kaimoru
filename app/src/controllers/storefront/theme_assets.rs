//! Theme asset serving (internal themes design record §5.1/§5.2/§5.4):
//! a theme's CSS/JS files, served as if they were files
//! so the storefront CSP never changes (D6). Only the
//! *active* theme's files are public — any other theme
//! id is a 404, so drafts cannot be enumerated — plus
//! the one synthetic file, `settings.js`, generated on
//! read from the published settings.

use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Router, routing::get};
use serde::Deserialize;
use sqlx::PgPool;

use crate::services::theme_service;

/// Routes owned by the theme asset controller.
pub fn router() -> Router<PgPool> {
    Router::new().route("/theme-assets/{theme_id}/{*path}", get(asset))
}

/// The asset query: `v` carries the file's content-hash
/// prefix (§5.4); its presence selects the immutable
/// caching contract.
#[derive(Deserialize)]
pub struct AssetQuery {
    /// Content-hash version marker.
    v: Option<String>,
}

/// `GET /theme-assets/{theme_id}/{path}` — one asset of
/// the active theme, or the generated settings script.
async fn asset(
    State(pool): State<PgPool>,
    Path((theme_id, path)): Path<(i64, String)>,
    Query(query): Query<AssetQuery>,
) -> Response {
    if path == "settings.js" {
        return match theme_service::active_settings_js(&pool, theme_id).await {
            Some(body) => (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "text/javascript"),
                    (header::CACHE_CONTROL, "public, max-age=60"),
                ],
                body,
            )
                .into_response(),
            None => not_found(),
        };
    }
    match theme_service::active_asset(&pool, theme_id, &path).await {
        Some(asset) => {
            let cache = if query.v.is_some() {
                "public, max-age=31536000, immutable"
            } else {
                "public, max-age=60"
            };
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, asset.content_type),
                    (header::CACHE_CONTROL, cache),
                ],
                asset.body,
            )
                .into_response()
        }
        None => not_found(),
    }
}

/// The asset route's plain 404: unknown theme, unknown
/// path and non-asset kinds all answer identically.
fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "Not Found").into_response()
}

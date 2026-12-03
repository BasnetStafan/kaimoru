//! The visitor's own wishlist (internal themes design record Addendum
//! A, SDK-9): the member's favourited product ids and
//! the toggle, in the session cart's trust class — the
//! visitor's own data, no PII (§7.2's exclusion stands:
//! no name, email, address, order or points data rides
//! this surface). Guests answer 401 `login_required`:
//! the wishlist is member-only, and the code names the
//! remedy.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tower_sessions::Session;

use crate::api::{api_error, internal_error};
use crate::error::AppError;
use crate::services::favorite_service;

use super::{no_store, not_found};

/// The `GET /api/v1/wishlist` response: the member's own
/// favourited product ids, newest mark first.
#[derive(Serialize)]
pub struct WishlistResponse {
    /// Favourited product ids.
    pub product_ids: Vec<i64>,
}

/// The toggle request body.
#[derive(Deserialize)]
pub struct ToggleRequest {
    /// Product to flip the member's mark on.
    pub product_id: i64,
}

/// The toggle response: the state after the flip.
#[derive(Serialize)]
pub struct ToggleResponse {
    /// Whether the product is now in the wishlist.
    pub in_wishlist: bool,
}

/// The 401 a guest's wishlist call answers: the wishlist
/// is member-only, and the code names the remedy.
fn login_required() -> Response {
    api_error(StatusCode::UNAUTHORIZED, "login_required")
}

/// `GET /api/v1/wishlist` — the member's own wishlist
/// product ids. Guests answer 401 `login_required`.
pub async fn get_wishlist(State(pool): State<PgPool>, session: Session) -> Response {
    let Some(user) = crate::session::current_user(&pool, &session).await else {
        return login_required();
    };
    match favorite_service::favorite_ids(&pool, user.id).await {
        Ok(product_ids) => no_store(Json(WishlistResponse { product_ids }).into_response()),
        Err(e) => {
            tracing::error!("v1 wishlist read failed: {e}");
            internal_error()
        }
    }
}

/// `POST /api/v1/wishlist/toggle` — flip the member's
/// mark on one product. Only a product the storefront
/// shows can be marked (the favourite service re-checks);
/// anything else is the shared no-oracle 404.
pub async fn toggle_wishlist(
    State(pool): State<PgPool>,
    session: Session,
    Json(request): Json<ToggleRequest>,
) -> Response {
    let Some(user) = crate::session::current_user(&pool, &session).await else {
        return login_required();
    };
    match favorite_service::toggle(&pool, user.id, request.product_id).await {
        Ok(in_wishlist) => no_store(Json(ToggleResponse { in_wishlist }).into_response()),
        Err(AppError::NotFound) => not_found(),
        Err(e) => {
            tracing::error!("v1 wishlist toggle failed: {e}");
            internal_error()
        }
    }
}

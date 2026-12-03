//! The agent API's cart endpoints: ensure the caller's cart,
//! read it, and add items to it. The handlers sit on the
//! member session (see [`crate::routes`]) — the cart belongs
//! to whoever's session calls, member or guest — and answer
//! JSON only.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::PgPool;
use tower_sessions::Session;

use crate::services::api_cart_service::{self, AddError};

use super::{api_error, internal_error};

/// The body of an add-item request.
#[derive(Deserialize)]
pub struct AddItemRequest {
    /// Product to add; must be in the public catalog.
    pub product_id: i64,
    /// Combination to add. Required when the product has
    /// several; omit for a plain product.
    pub variant_id: Option<i64>,
    /// Units to add, 1..=999,999.
    pub quantity: i32,
}

/// The body of an update-item request: the line is
/// addressed by its variant id (the cart's line identity).
#[derive(Deserialize)]
pub struct UpdateItemRequest {
    /// Variant id of the line to set.
    pub variant_id: i64,
    /// New quantity; 0 removes the line.
    pub quantity: i32,
}

/// The body of a remove-item request.
#[derive(Deserialize)]
pub struct RemoveItemRequest {
    /// Variant id of the line to remove.
    pub variant_id: i64,
}

/// Maps a cart write refusal to its status and stable
/// code — one mapping for the agent family here and the
/// theme API (`/api/v1/cart…`), so the two surfaces can
/// never disagree about what a refusal means.
pub(crate) fn write_error_response(err: AddError) -> Response {
    match err {
        AddError::ProductNotFound => api_error(StatusCode::NOT_FOUND, "product_not_found"),
        AddError::VariantNotFound => api_error(StatusCode::NOT_FOUND, "variant_not_found"),
        AddError::VariantRequired => api_error(StatusCode::BAD_REQUEST, "variant_required"),
        AddError::InvalidQuantity => api_error(StatusCode::BAD_REQUEST, "invalid_quantity"),
        AddError::SoldOut => api_error(StatusCode::CONFLICT, "sold_out"),
        AddError::Internal(e) => {
            tracing::error!("api cart write failed: {e}");
            internal_error()
        }
    }
}

/// `POST /api/carts` — ensures the caller's cart exists and
/// returns it. Idempotent: calling it again returns the same
/// cart.
pub async fn ensure_cart(State(pool): State<PgPool>, session: Session) -> Response {
    match api_cart_service::ensure_cart(&pool, &session).await {
        Ok(cart) => Json(cart).into_response(),
        Err(e) => {
            tracing::error!("api cart ensure failed: {e}");
            internal_error()
        }
    }
}

/// `GET /api/carts/current` — the caller's cart, read back.
/// Creates nothing: a caller who never added reads an empty
/// cart.
pub async fn get_current(State(pool): State<PgPool>, session: Session) -> Response {
    match api_cart_service::read_cart(&pool, &session).await {
        Ok(cart) => Json(cart).into_response(),
        Err(e) => {
            tracing::error!("api cart read failed: {e}");
            internal_error()
        }
    }
}

/// `POST /api/carts/current/items` — adds units of a product
/// (and combination) to the caller's cart and returns the
/// cart read back, so a capped add shows what actually
/// landed.
pub async fn add_item(
    State(pool): State<PgPool>,
    session: Session,
    Json(request): Json<AddItemRequest>,
) -> Response {
    match api_cart_service::add_item(
        &pool,
        &session,
        request.product_id,
        request.variant_id,
        request.quantity,
    )
    .await
    {
        Ok(cart) => Json(cart).into_response(),
        Err(err) => write_error_response(err),
    }
}

/// `POST /api/carts/current/items/update` — sets one
/// line's quantity by variant id and returns the cart
/// read back. Shares its service operation with the
/// theme API's update (internal themes design record §4.2: implemented
/// once, mounted on both families).
pub async fn update_item(
    State(pool): State<PgPool>,
    session: Session,
    Json(request): Json<UpdateItemRequest>,
) -> Response {
    match api_cart_service::update_item(&pool, &session, request.variant_id, request.quantity).await
    {
        Ok(cart) => Json(cart).into_response(),
        Err(err) => write_error_response(err),
    }
}

/// `POST /api/carts/current/items/remove` — removes one
/// line by variant id and returns the cart read back.
/// Idempotent, like the compiled cart's remove.
pub async fn remove_item(
    State(pool): State<PgPool>,
    session: Session,
    Json(request): Json<RemoveItemRequest>,
) -> Response {
    match api_cart_service::remove_item(&pool, &session, request.variant_id).await {
        Ok(cart) => Json(cart).into_response(),
        Err(err) => write_error_response(err),
    }
}

/// Routes for the cart endpoints.
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/api/carts", post(ensure_cart))
        .route("/api/carts/current", get(get_current))
        .route("/api/carts/current/items", post(add_item))
        .route("/api/carts/current/items/update", post(update_item))
        .route("/api/carts/current/items/remove", post(remove_item))
}

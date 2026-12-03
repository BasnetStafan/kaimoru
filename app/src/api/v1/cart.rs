//! The theme API's session cart (internal themes design record §4.2):
//! read, ensure, add, update and remove against the
//! visitor's own cart, through the same service
//! operations the agent cart API mounts — the two
//! families share the implementation, so they can never
//! diverge in stock rules, caps or error codes.

use axum::Json;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use sqlx::PgPool;
use tower_sessions::Session;

use crate::api::cart::{
    AddItemRequest, RemoveItemRequest, UpdateItemRequest, write_error_response,
};
use crate::api::internal_error;
use crate::services::api_cart_service;

use super::no_store;

/// `GET /api/v1/cart` — the visitor's cart, read-only.
pub async fn get_cart(State(pool): State<PgPool>, session: Session) -> Response {
    match api_cart_service::read_cart(&pool, &session).await {
        Ok(cart) => no_store(Json(cart).into_response()),
        Err(e) => {
            tracing::error!("v1 cart read failed: {e}");
            internal_error()
        }
    }
}

/// `POST /api/v1/cart` — ensure the visitor's cart exists.
pub async fn ensure_cart(State(pool): State<PgPool>, session: Session) -> Response {
    match api_cart_service::ensure_cart(&pool, &session).await {
        Ok(cart) => no_store(Json(cart).into_response()),
        Err(e) => {
            tracing::error!("v1 cart ensure failed: {e}");
            internal_error()
        }
    }
}

/// `POST /api/v1/cart/items` — add units to the cart.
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
        Ok(cart) => no_store(Json(cart).into_response()),
        Err(e) => write_error_response(e),
    }
}

/// `POST /api/v1/cart/items/update` — set a line's
/// quantity by variant id (0 removes the line).
pub async fn update_item(
    State(pool): State<PgPool>,
    session: Session,
    Json(request): Json<UpdateItemRequest>,
) -> Response {
    match api_cart_service::update_item(&pool, &session, request.variant_id, request.quantity).await
    {
        Ok(cart) => no_store(Json(cart).into_response()),
        Err(e) => write_error_response(e),
    }
}

/// `POST /api/v1/cart/items/remove` — remove a line by
/// variant id. Idempotent.
pub async fn remove_item(
    State(pool): State<PgPool>,
    session: Session,
    Json(request): Json<RemoveItemRequest>,
) -> Response {
    match api_cart_service::remove_item(&pool, &session, request.variant_id).await {
        Ok(cart) => no_store(Json(cart).into_response()),
        Err(e) => write_error_response(e),
    }
}

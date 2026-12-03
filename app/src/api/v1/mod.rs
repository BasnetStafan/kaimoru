//! The theme API: `/api/v1/*` (internal themes design record §4).
//!
//! A versioned superset of the agent API, built for the
//! DB-stored storefront themes: the same services and DTOs
//! as `/api/*` (which stays untouched), plus the surfaces
//! only themes need — catalog search and ranking over
//! HTTP, the session cart's update/remove operations,
//! the visitor's own wishlist (Addendum A, SDK-9), the
//! active-theme descriptor, and the theme error beacon
//! (§A.6). The contract rules are §4.3's: the shared
//! `{error: code}` shape, no oracle on non-public
//! products, additive-only changes inside v1.
//!
//! One file per resource, like the rest of `api/`:
//! `catalog` (reads), `cart` (the session cart), `theme`
//! (the descriptor), `wishlist` (the visitor's own list)
//! and `beacon` (theme error reports). Two routers,
//! matching the two postures of §4: reads are public and
//! stateless; cart and wishlist calls carry the member
//! session and no CSRF layer (the §7.5 argument: JSON
//! bodies only, SameSite=Lax cookie, no CORS headers).

pub mod beacon;
pub mod cart;
pub mod catalog;
pub mod theme;
pub mod wishlist;

use axum::Router;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::{get, post};
use sqlx::PgPool;

use super::api_error;

/// The response cache rule for catalog reads (§4.5):
/// aligned with the settings cache's 60-second horizon.
pub(super) fn cached(mut response: Response) -> Response {
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=60"),
    );
    response
}

/// The response cache rule for per-visitor state (§4.5):
/// the cart and the wishlist are never stored.
pub(super) fn no_store(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// The 404 every unknown or non-public product id
/// answers, shared by the read endpoints.
pub(super) fn not_found() -> Response {
    api_error(StatusCode::NOT_FOUND, "product_not_found")
}

/// The v1 read router: public, stateless, rate-limited
/// per IP by the layer [`crate::routes`] adds.
pub fn reads_router() -> Router<PgPool> {
    Router::new()
        .route("/api/v1/products", get(catalog::list_products))
        .route("/api/v1/products/search", get(catalog::search_products))
        .route("/api/v1/products/ranking", get(catalog::ranking_products))
        .route("/api/v1/products/{id}", get(catalog::get_product))
        .route("/api/v1/categories", get(catalog::list_categories))
        .route("/api/v1/store", get(catalog::store_info))
        .route("/api/v1/theme", get(theme::theme))
        .route("/api/v1/theme-errors", post(beacon::theme_errors))
}

/// The v1 session router: the visitor's cart and
/// wishlist, mounted with the member session layer and
/// no CSRF layer, exactly as the agent cart API (§7.5).
pub fn session_router() -> Router<PgPool> {
    Router::new()
        .route("/api/v1/cart", get(cart::get_cart).post(cart::ensure_cart))
        .route("/api/v1/cart/items", post(cart::add_item))
        .route("/api/v1/cart/items/update", post(cart::update_item))
        .route("/api/v1/cart/items/remove", post(cart::remove_item))
        .route("/api/v1/wishlist", get(wishlist::get_wishlist))
        .route("/api/v1/wishlist/toggle", post(wishlist::toggle_wishlist))
}

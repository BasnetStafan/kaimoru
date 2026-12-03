//! The theme API's catalog reads: the public product
//! list, detail, search and ranking, the categories and
//! the store info — the existing catalog service's reads,
//! exposed under `/api/v1` (internal themes design record §4.1).

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::services::api_catalog_service::{self, CatalogSearch};

use super::{cached, not_found};
use crate::api::internal_error;

/// Query parameters for the catalog list.
#[derive(Deserialize)]
pub struct ListParams {
    /// 1-based page number; absent means page 1.
    pub page: Option<i64>,
}

/// `GET /api/v1/products` — one page of the public catalog.
pub async fn list_products(
    State(pool): State<PgPool>,
    Query(params): Query<ListParams>,
) -> Response {
    match api_catalog_service::list_products(&pool, params.page.unwrap_or(1)).await {
        Ok(page) => cached(Json(page).into_response()),
        Err(e) => {
            tracing::error!("v1 catalog list failed: {e}");
            internal_error()
        }
    }
}

/// Query parameters for the catalog search. Every value
/// arrives as text and is validated the storefront's way:
/// the sort passes the shared allowlist, an unparseable
/// price bound is dropped rather than reinterpreted, the
/// page clamps to 1 — a theme's query string can be
/// hand-written, so the endpoint is as forgiving as the
/// search page it mirrors.
#[derive(Deserialize)]
pub struct SearchParams {
    /// Keyword text; absent browses the whole catalog.
    pub q: Option<String>,
    /// Category name filter.
    pub category: Option<String>,
    /// Lowest effective price to keep, in yen.
    pub min_price_yen: Option<String>,
    /// Highest effective price to keep, in yen.
    pub max_price_yen: Option<String>,
    /// Sort key from the storefront allowlist.
    pub sort: Option<String>,
    /// `1`/`true` keeps only products with stock.
    pub in_stock: Option<String>,
    /// 1-based page number.
    pub page: Option<String>,
}

/// `GET /api/v1/products/search` — the storefront search
/// over HTTP (until now reachable only through MCP).
pub async fn search_products(
    State(pool): State<PgPool>,
    Query(params): Query<SearchParams>,
) -> Response {
    let parse_i64 =
        |raw: &Option<String>| raw.as_deref().and_then(|v| v.trim().parse::<i64>().ok());
    let search = CatalogSearch {
        query: params.q.as_deref().unwrap_or(""),
        category: params
            .category
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty()),
        min_price_yen: parse_i64(&params.min_price_yen),
        max_price_yen: parse_i64(&params.max_price_yen),
        sort: params.sort.as_deref().unwrap_or(""),
        in_stock_only: matches!(params.in_stock.as_deref(), Some("1") | Some("true")),
        page: parse_i64(&params.page).unwrap_or(1),
    };
    match api_catalog_service::search_products(&pool, search).await {
        Ok(page) => cached(Json(page).into_response()),
        Err(e) => {
            tracing::error!("v1 catalog search failed: {e}");
            internal_error()
        }
    }
}

/// The ranking response: the products only — a rail has
/// no pagination to describe.
#[derive(Serialize)]
pub struct RankingResponse {
    /// Best sellers first, the compiled ranking's order.
    pub products: Vec<api_catalog_service::ApiProduct>,
}

/// Query parameters for the ranking.
#[derive(Deserialize)]
pub struct RankingParams {
    /// How many products to return (clamped to the API
    /// page size); absent means 8.
    pub count: Option<i64>,
}

/// `GET /api/v1/products/ranking` — the sales ranking
/// behind the theme grid's `ranking` source. An additive
/// exposure of the existing ranking read; §4.1's table
/// predates the component catalogue that consumes it.
pub async fn ranking_products(
    State(pool): State<PgPool>,
    Query(params): Query<RankingParams>,
) -> Response {
    match api_catalog_service::ranking_products(&pool, params.count.unwrap_or(8)).await {
        Ok(products) => cached(Json(RankingResponse { products }).into_response()),
        Err(e) => {
            tracing::error!("v1 ranking failed: {e}");
            internal_error()
        }
    }
}

/// `GET /api/v1/products/{id}` — one public product.
pub async fn get_product(State(pool): State<PgPool>, Path(raw_id): Path<String>) -> Response {
    // Parsed by hand (the app-wide convention) so a
    // malformed id answers the API's JSON 404.
    let Ok(id) = raw_id.parse::<i64>() else {
        return not_found();
    };
    match api_catalog_service::get_product(&pool, id).await {
        Ok(Some(product)) => cached(Json(product).into_response()),
        Ok(None) => not_found(),
        Err(e) => {
            tracing::error!("v1 catalog product {id} failed: {e}");
            internal_error()
        }
    }
}

/// `GET /api/v1/categories` — every category, display order.
pub async fn list_categories(State(pool): State<PgPool>) -> Response {
    match api_catalog_service::list_categories(&pool).await {
        Ok(list) => cached(Json(list).into_response()),
        Err(e) => {
            tracing::error!("v1 categories failed: {e}");
            internal_error()
        }
    }
}

/// `GET /api/v1/store` — the store info.
pub async fn store_info(State(pool): State<PgPool>) -> Response {
    match api_catalog_service::store_info(&pool).await {
        Ok(info) => cached(Json(info).into_response()),
        Err(e) => {
            tracing::error!("v1 store info failed: {e}");
            internal_error()
        }
    }
}

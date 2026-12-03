//! The active-theme descriptor (internal themes design record §4.4):
//! which theme is live and its published customizer
//! settings, for theme JS that prefers fetching and for
//! debugging. The primary settings path is the generated
//! `settings.js` asset (§5.2); the resolution lives in
//! the theme service, so this endpoint and the asset can
//! never disagree.

use axum::Json;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use sqlx::PgPool;

use crate::api::internal_error;

use super::cached;

/// The active theme as the descriptor names it.
#[derive(Serialize)]
pub struct ThemeDescriptor {
    /// Theme id.
    pub id: i64,
    /// Theme name.
    pub name: String,
}

/// The `GET /api/v1/theme` response: the active theme
/// (null under the compiled default) and its published
/// customizer settings, defaults already merged.
#[derive(Serialize)]
pub struct ThemeResponse {
    /// The active theme, or null.
    pub theme: Option<ThemeDescriptor>,
    /// Published settings values, keyed by setting id.
    pub settings: serde_json::Value,
}

/// `GET /api/v1/theme` — the active theme descriptor +
/// published settings.
pub async fn theme(State(pool): State<PgPool>) -> Response {
    match crate::services::theme_service::active_theme_descriptor(&pool).await {
        Ok((theme, settings)) => cached(
            Json(ThemeResponse {
                theme: theme.map(|(id, name)| ThemeDescriptor { id, name }),
                settings,
            })
            .into_response(),
        ),
        Err(e) => {
            tracing::error!("v1 theme descriptor failed: {e}");
            internal_error()
        }
    }
}

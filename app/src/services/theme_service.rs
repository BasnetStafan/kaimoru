//! DB-stored storefront themes (internal themes design record): the
//! service layer every theme surface reads through —
//! the active-theme resolution the API descriptor, the
//! generated settings asset and the page serving all
//! share, so the three can never disagree about which
//! theme is live or what its settings are.

use sqlx::PgPool;

use crate::error::AppError;

/// The active theme's descriptor facts: `(id, name)` of
/// the theme `shop_settings.active_theme_id` points at,
/// and its published customizer settings with the
/// schema defaults already merged. `None` theme under
/// the compiled default (D2/D3), with empty settings.
///
/// Phase 1 of the programme lands this read ahead of
/// the theme tables: until the storage phase wires the
/// pointer, the answer is the compiled default.
pub async fn active_theme_descriptor(
    _pool: &PgPool,
) -> Result<(Option<(i64, String)>, serde_json::Value), AppError> {
    Ok((None, serde_json::json!({})))
}

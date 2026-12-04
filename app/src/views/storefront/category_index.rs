//! Category index view.
//! Renders the full category list the top page nav's
//! see-more link leads to.

use askama::Template;

use super::header::Header;
use crate::repositories::category_repository::CategoryTile;

/// Renders categories.html: every navigation category as
/// an image tile linking to its product list.
#[derive(Template)]
#[template(path = "storefront/pages/categories.html")]
pub struct CategoryIndexView {
    /// Shared header state.
    pub header: Header,
    /// Every navigation category as a tile, in nav order.
    pub categories: Vec<CategoryTile>,
}

//! Page template model (CMS_SPEC §10).
//!
//! A reusable block list that any number of content
//! pages can render through: the assignment on the page
//! is a LIVE reference (Shopify's template semantics) —
//! the storefront renders the template's blocks for an
//! assigned page, so editing the template changes every
//! assigned page at once, and the page's own blocks stay
//! stored, unused, until the assignment is removed.
//! Templates have no draft state and no public surface
//! of their own: an assigned page's own publication
//! rules decide whether anything renders at all.

use chrono::{DateTime, Utc};

/// One row of `page_templates`.
#[derive(Clone, sqlx::FromRow)]
pub struct PageTemplate {
    /// Surrogate ID.
    pub id: i64,
    /// The operator-facing name, shown in the pages'
    /// template select and the templates list.
    pub name: String,
    /// The template's blocks as stored: a JSON array in
    /// [`crate::models::page_block`]'s canonical form.
    pub blocks: String,
    /// The admin who created the template.
    pub created_by: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last save instant.
    pub updated_at: DateTime<Utc>,
}

impl PageTemplate {
    /// Whether the template carries builder blocks.
    pub fn has_blocks(&self) -> bool {
        super::page_block::has_blocks(&self.blocks)
    }

    /// The last-update date for the admin list
    /// (`YYYY/MM/DD`).
    pub fn updated_date_label(&self) -> String {
        super::jst::jst_date_label(self.updated_at)
    }
}

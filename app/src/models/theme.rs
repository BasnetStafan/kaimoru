//! DB theme models (internal themes design record §6): a theme is a set
//! of files stored as TEXT rows, with whole-theme
//! revision snapshots. JSON payloads (the settings
//! schema, the customizer values, a revision's snapshot)
//! ride TEXT columns as canonical re-serialised JSON —
//! the codebase's established practice, since sqlx runs
//! without the `json` feature.

use chrono::{DateTime, Utc};

/// One theme in the library. A theme is a draft unless
/// `shop_settings.active_theme_id` points at it — there
/// is deliberately no status column (§6.1).
#[derive(Clone, sqlx::FromRow)]
pub struct Theme {
    /// Identity primary key.
    pub id: i64,
    /// Admin-facing name.
    pub name: String,
    /// The §9 settings schema as JSON text; `'null'` when
    /// the theme declares nothing to customize.
    pub settings_schema: String,
    /// The draft customizer values as JSON text.
    pub settings_values: String,
    /// The published customizer values as JSON text: what
    /// the live storefront runs (§9.4).
    pub published_settings_values: String,
    /// The admin who created the theme.
    pub created_by: i64,
    /// The admin who last changed the theme.
    pub updated_by: i64,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
    /// Last-change timestamp.
    pub updated_at: DateTime<Utc>,
}

/// One file of a theme: a page document, a stylesheet, a
/// script, or the settings schema (§6.2).
#[derive(Clone, sqlx::FromRow)]
pub struct ThemeFile {
    /// Identity primary key.
    pub id: i64,
    /// The owning theme.
    pub theme_id: i64,
    /// The virtual path: `pages/home.html`,
    /// `assets/theme.css`, `settings_schema.json`, …
    pub path: String,
    /// The file kind derived from the path's extension:
    /// `page`, `css`, `js` or `json`.
    pub kind: String,
    /// The file body, served as-is.
    pub body: String,
    /// SHA-256 hex of the body, computed on save; asset
    /// URLs carry its first 8 characters (§5.4).
    pub content_hash: String,
    /// The admin who last saved the file.
    pub updated_by: i64,
    /// Last-save timestamp.
    pub updated_at: DateTime<Utc>,
}

impl ThemeFile {
    /// The 8-character cache-busting version of the
    /// content hash that asset URLs carry (§5.4).
    pub fn hash8(&self) -> &str {
        &self.content_hash[..8.min(self.content_hash.len())]
    }
}

/// One whole-theme revision snapshot (§6.3): the theme's
/// entire file set + schema + draft settings, taken
/// before every save so any save can be undone.
#[derive(Clone, sqlx::FromRow)]
pub struct ThemeRevision {
    /// Identity primary key.
    pub id: i64,
    /// The snapshotted theme.
    pub theme_id: i64,
    /// The snapshot JSON text:
    /// `{ files: [{path, body}…], settings_schema, settings_values }`.
    pub snapshot: String,
    /// What changed (`file: pages/home.html`, `settings`,
    /// `schema`, `restore`).
    pub note: String,
    /// The admin whose save created the snapshot.
    pub edited_by: i64,
    /// Snapshot timestamp.
    pub created_at: DateTime<Utc>,
}

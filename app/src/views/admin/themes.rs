//! Admin theme views (internal themes design record Phase 3): the
//! library list, the file editor and the revision
//! history of the DB themes. Every value renders
//! escaped — a theme's file body inside the editor
//! textarea included (Askama escapes it; the code is
//! data here, never markup).

use askama::Template;

use crate::controllers::admin::AdminLayout;

/// One row of the theme library list.
pub struct ThemeRow {
    /// Theme id.
    pub id: i64,
    /// Theme name.
    pub name: String,
    /// Whether this theme is the live one.
    pub is_active: bool,
    /// How many files the theme holds.
    pub file_count: usize,
    /// Last-edit stamp, JST label.
    pub updated_label: String,
}

/// The theme library page: every theme, the create
/// form, and each theme's management actions.
#[derive(Template)]
#[template(path = "admin/pages/themes/list.html")]
pub struct ThemeListView {
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key.
    pub nav: &'static str,
    /// The library rows.
    pub themes: Vec<ThemeRow>,
    /// Create-form error, when the last create failed.
    pub create_error: Option<String>,
    /// Rename-form error, when the last rename failed.
    pub rename_error: Option<String>,
}

/// One file row in the editor's file list.
pub struct ThemeFileRow {
    /// The virtual path.
    pub path: String,
    /// Japanese kind label （ページ/CSS/JavaScript/設定スキーマ）.
    pub kind_label: &'static str,
    /// Body length in characters.
    pub chars: usize,
    /// Last-save stamp, JST label.
    pub updated_label: String,
    /// Whether this file is the one open in the editor.
    pub is_open: bool,
}

/// The theme editor page: the file list, one file open
/// in the code editor, the new-file form, and the
/// preview frame for page files.
#[derive(Template)]
#[template(path = "admin/pages/themes/editor.html")]
pub struct ThemeEditorView {
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key.
    pub nav: &'static str,
    /// The theme being edited.
    pub theme_id: i64,
    /// The theme's name.
    pub theme_name: String,
    /// Whether this theme is the live one.
    pub is_active: bool,
    /// The theme's files, path order.
    pub files: Vec<ThemeFileRow>,
    /// The open file's path, when one is open.
    pub open_path: Option<String>,
    /// The open file's body (the submitted body when a
    /// save failed validation).
    pub open_body: String,
    /// The open file's kind (`page`/`css`/`js`/`json`).
    pub open_kind: String,
    /// The open page file's preview slot key, when the
    /// open file is a page.
    pub preview_slot: Option<String>,
    /// Path field error.
    pub path_error: Option<String>,
    /// Body field error.
    pub body_error: Option<String>,
    /// New-file path error.
    pub new_path_error: Option<String>,
}

/// One revision row in the history list.
pub struct ThemeRevisionRow {
    /// Revision id.
    pub id: i64,
    /// What changed (`file: …`, `settings`, `schema`, `restore`, …).
    pub note: String,
    /// How many files the snapshot holds.
    pub file_count: usize,
    /// Creation stamp, JST label.
    pub created_label: String,
}

/// The revision history page: whole-theme snapshots,
/// newest first, each restorable.
#[derive(Template)]
#[template(path = "admin/pages/themes/revisions.html")]
pub struct ThemeRevisionsView {
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key.
    pub nav: &'static str,
    /// The theme whose history this is.
    pub theme_id: i64,
    /// The theme's name.
    pub theme_name: String,
    /// The revision rows.
    pub revisions: Vec<ThemeRevisionRow>,
}

/// The Japanese label for a file kind.
pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "page" => "ページ",
        "css" => "CSS",
        "js" => "JavaScript",
        "json" => "設定スキーマ",
        _ => "ファイル",
    }
}

/// The preview slot key for a page path, or `None` for
/// non-page files: `pages/product.html` → `product`.
pub fn slot_of_page(path: &str) -> Option<&'static str> {
    match path {
        "pages/home.html" => Some("home"),
        "pages/search.html" => Some("search"),
        "pages/product.html" => Some("product"),
        "pages/cart.html" => Some("cart"),
        _ => None,
    }
}

/// One customizer field, rendered from the schema
/// (§9.2): the control follows the type, the value is
/// the draft (defaults merged), and an error from the
/// last save renders beneath it.
pub struct CustomizeField {
    /// Setting id (the form field name).
    pub id: String,
    /// Field type (one of §9.1's seven).
    pub kind: String,
    /// Operator-facing label.
    pub label: String,
    /// String value (text/textarea/color/select/image/range).
    pub value: String,
    /// Checkbox state.
    pub checked: bool,
    /// Select options.
    pub options: Vec<String>,
    /// Upload choices for an image field (full paths).
    pub uploads: Vec<String>,
    /// Range lower bound.
    pub min: i64,
    /// Range upper bound.
    pub max: i64,
    /// Range step.
    pub step: i64,
    /// This field's error from the last save, if any.
    pub error: Option<String>,
}

/// One schema group as a customizer section.
pub struct CustomizeGroup {
    /// Group name (the section title).
    pub name: String,
    /// The group's fields.
    pub fields: Vec<CustomizeField>,
}

/// The customizer page (テーマをカスタマイズ): the
/// schema-driven form on the editor shell, with the
/// live preview beside it.
#[derive(Template)]
#[template(path = "admin/pages/themes/customize.html")]
pub struct ThemeCustomizeView {
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key.
    pub nav: &'static str,
    /// The theme being customized.
    pub theme_id: i64,
    /// The theme's name.
    pub theme_name: String,
    /// Whether this theme is the live one.
    pub is_active: bool,
    /// Whether the theme declares a schema at all.
    pub has_schema: bool,
    /// The form's groups.
    pub groups: Vec<CustomizeGroup>,
    /// Whether draft and published values differ
    /// (未公開の変更があります).
    pub unpublished: bool,
}

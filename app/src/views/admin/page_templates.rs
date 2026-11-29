//! Page template views (CMS_SPEC §10).
//!
//! The list and the editor for reusable page templates.
//! The editor reuses the shared block-editor component
//! exactly as the page and post forms do — same rail,
//! same preview, same undo — over the template's blocks.

use askama::Template;

use crate::controllers::admin::AdminLayout;

/// One row of the templates list.
pub struct PageTemplateRow {
    /// Editor URL.
    pub edit_url: String,
    /// Template name.
    pub name: String,
    /// Pages currently rendering through the template.
    pub usage_count: i64,
    /// Last-update date (`YYYY/MM/DD`).
    pub updated_label: String,
}

/// The templates list.
#[derive(Template)]
#[template(path = "admin/pages/content/templates.html")]
pub struct PageTemplateListView {
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key.
    pub nav: &'static str,
    /// The templates, in creation order.
    pub rows: Vec<PageTemplateRow>,
}

/// The values the shared block-editor partial reads from
/// the including view: it prints `values.title` as the
/// editor header's item name. For a template that is the
/// template's name (the form field itself is `name`).
pub struct TemplateFormValues {
    /// The template's name.
    pub title: String,
}

/// The template editor, for both creation and editing.
#[derive(Template)]
#[template(path = "admin/pages/content/template_form.html")]
pub struct PageTemplateFormView {
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key.
    pub nav: &'static str,
    /// Page heading （テンプレートの登録 / テンプレートの編集）.
    pub heading: String,
    /// Where the form posts.
    pub action: String,
    /// The form values (the partial's `values.title`).
    pub values: TemplateFormValues,
    /// Delete form URL: existing templates only (the
    /// service refuses while pages use the template).
    pub delete_url: Option<String>,
    /// The shared block editor's data (CMS_SPEC §10).
    pub block_editor: crate::views::admin::block_editor::BlockEditorData,
    /// Blocks field error.
    pub blocks_error: Option<String>,
    /// Name field error.
    pub name_error: Option<String>,
    /// The one-time form ticket minted for this render of
    /// the edit form; empty on the create form.
    pub form_ticket: String,
}

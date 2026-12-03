//! Page templates (CMS_SPEC §10).
//!
//! The operator's editor for reusable block templates:
//! list, create, edit, preview and delete under the
//! pages hub. The rules live in
//! `crate::services::admin::page_template_service` —
//! validation, the audited writes, the in-use delete
//! guard. Handlers here own HTTP concerns only.
//!
//! The template form carries THE SAME shared
//! block-editor workspace as the page and post forms;
//! its preview renders the template's blocks in the
//! standard page chrome with the template's name as the
//! sample title, through the same preview resolver, and
//! answers `no-store` like every admin preview.

use axum::{
    Form, Router,
    extract::{Path, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde::Deserialize;
use sqlx::PgPool;
use tower_sessions::Session;

use super::{db_error, layout_for, record_not_found, render, set_flash};
use crate::error::AppError;
use crate::services::admin::page_template_service::{self, TemplateInput};
use crate::session::CurrentAdmin;
use crate::validation::field_error;
use crate::views::admin::page_templates::{
    PageTemplateFormView, PageTemplateListView, PageTemplateRow, TemplateFormValues,
};
use crate::views::storefront::content_page::ContentView;

/// Routes for the page templates surface.
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/admin/content/templates", get(list).post(create))
        .route("/admin/content/templates/new", get(new_template))
        .route("/admin/content/templates/preview", post(preview))
        .route("/admin/content/templates/{id}", get(edit).post(update))
        .route("/admin/content/templates/{id}/delete", post(delete))
}

/// The template form body: the name and the editor's
/// blocks JSON, exactly as typed — trimming and
/// validation live in the service.
#[derive(Deserialize)]
pub struct TemplateForm {
    /// Template name.
    #[serde(default)]
    name: String,
    /// Builder blocks JSON from the editor's hidden field.
    #[serde(default)]
    blocks: String,
    /// The one-time form ticket minted when this form was
    /// rendered; the create submit ignores it.
    #[serde(default)]
    form_ticket: String,
}

impl From<TemplateForm> for TemplateInput {
    /// Carries the submitted form into the service's input shape.
    fn from(form: TemplateForm) -> Self {
        Self {
            name: form.name,
            blocks: form.blocks,
        }
    }
}

/// The preview form body: the editor's unsaved state. The
/// editor script posts the item title under `title` —
/// for a template that is its name (the sample title the
/// preview renders).
#[derive(Deserialize)]
pub struct TemplatePreviewForm {
    /// Unsaved template name (the preview's sample title).
    #[serde(default)]
    title: String,
    /// Builder blocks JSON from the editor's hidden field.
    #[serde(default)]
    blocks: String,
}

/// The form-ticket scope of one template.
fn template_scope(id: i64) -> String {
    format!("page_template:{id}")
}

/// GET /admin/content/templates: every template with its
/// usage count.
pub async fn list(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
) -> Response {
    match page_template_service::list_templates(&pool).await {
        Ok(summaries) => {
            let rows = summaries
                .iter()
                .map(|s| PageTemplateRow {
                    edit_url: format!("/admin/content/templates/{}", s.template.id),
                    name: s.template.name.clone(),
                    usage_count: s.usage_count,
                    updated_label: s.template.updated_date_label(),
                })
                .collect();
            render(PageTemplateListView {
                layout: content_layout(&pool, &admin, &session).await,
                nav: "pages",
                rows,
            })
        }
        Err(e) => db_error("page templates", e),
    }
}

/// GET /admin/content/templates/new: the blank editor.
pub async fn new_template(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
) -> Response {
    let mut view = PageTemplateFormView {
        layout: content_layout(&pool, &admin, &session).await,
        nav: "pages",
        heading: "テンプレートの登録".to_string(),
        action: "/admin/content/templates".to_string(),
        values: TemplateFormValues {
            title: String::new(),
        },
        delete_url: None,
        block_editor: crate::views::admin::block_editor::BlockEditorData::empty(),
        blocks_error: None,
        name_error: None,
        form_ticket: String::new(),
    };
    view.block_editor = block_editor_data(&pool, "").await;
    render(view)
}

/// POST /admin/content/templates: create a template.
pub async fn create(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(form): Form<TemplateForm>,
) -> Response {
    let input: TemplateInput = form.into();
    let template = match page_template_service::validate_template(&input) {
        Ok(template) => template,
        Err(errors) => {
            return form_with_errors(&pool, &admin, &session, input, None, &errors).await;
        }
    };
    match page_template_service::create_template(&pool, admin.id, &template).await {
        Ok(id) => {
            set_flash(&session, "テンプレートを登録しました").await;
            Redirect::to(&format!("/admin/content/templates/{id}")).into_response()
        }
        Err(e) => db_error("page template create", e),
    }
}

/// GET /admin/content/templates/{id}: the editor for one
/// template.
pub async fn edit(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(raw_id): Path<String>,
) -> Response {
    let Ok(id) = raw_id.parse::<i64>() else {
        return record_not_found(&pool, &admin, &session).await;
    };
    match page_template_service::get_template(&pool, id).await {
        Ok(template) => {
            let view = form_view_for(&pool, &admin, &session, &template, None).await;
            render(view)
        }
        Err(AppError::NotFound) => record_not_found(&pool, &admin, &session).await,
        Err(e) => db_error("page template", e),
    }
}

/// POST /admin/content/templates/{id}: save one template.
/// The change lands on every assigned page at its next
/// render — the live reference working as meant.
pub async fn update(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(raw_id): Path<String>,
    Form(form): Form<TemplateForm>,
) -> Response {
    let Ok(id) = raw_id.parse::<i64>() else {
        return record_not_found(&pool, &admin, &session).await;
    };
    let Some(expected) = crate::services::form_ticket_service::consume(
        &session,
        &template_scope(id),
        &form.form_ticket,
    )
    .await
    else {
        set_flash(&session, crate::messages::STALE_FORM_MESSAGE).await;
        return Redirect::to(&format!("/admin/content/templates/{id}")).into_response();
    };
    let input: TemplateInput = form.into();
    let template = match page_template_service::validate_template(&input) {
        Ok(template) => template,
        Err(errors) => {
            return form_with_errors(&pool, &admin, &session, input, Some(id), &errors).await;
        }
    };
    match page_template_service::update_template(&pool, admin.id, id, &template, expected).await {
        Ok(()) => {
            set_flash(&session, "テンプレートを保存しました").await;
            Redirect::to(&format!("/admin/content/templates/{id}")).into_response()
        }
        Err(AppError::Conflict(message)) => {
            set_flash(&session, &message).await;
            Redirect::to(&format!("/admin/content/templates/{id}")).into_response()
        }
        Err(AppError::NotFound) => record_not_found(&pool, &admin, &session).await,
        Err(e) => db_error("page template update", e),
    }
}

/// POST /admin/content/templates/{id}/delete: remove an
/// unused template. The service refuses while pages use
/// it, naming the count; the refusal comes back as a
/// flash on the list.
pub async fn delete(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(raw_id): Path<String>,
) -> Response {
    let Ok(id) = raw_id.parse::<i64>() else {
        return record_not_found(&pool, &admin, &session).await;
    };
    match page_template_service::delete_template(&pool, admin.id, id).await {
        Ok(()) => {
            set_flash(&session, "テンプレートを削除しました").await;
            Redirect::to("/admin/content/templates").into_response()
        }
        Err(AppError::NotFound) => record_not_found(&pool, &admin, &session).await,
        Err(AppError::Conflict(message)) => {
            set_flash(&session, &message).await;
            Redirect::to("/admin/content/templates").into_response()
        }
        Err(e) => db_error("page template delete", e),
    }
}

/// POST /admin/content/templates/preview: render the
/// unsaved template blocks in the standard page chrome,
/// the template's name as the sample title. Admin
/// session only, `no-store`, like every preview.
pub async fn preview(
    State(pool): State<PgPool>,
    CurrentAdmin(_admin): CurrentAdmin,
    session: Session,
    Form(form): Form<TemplatePreviewForm>,
) -> Response {
    let header = crate::controllers::storefront::header_for(&pool, &session, false).await;
    let title = if form.title.trim().is_empty() {
        "テンプレート".to_string()
    } else {
        form.title.clone()
    };
    // An empty block list previews as an empty body; a
    // valid list through the preview render; an invalid
    // payload answers the error note, never a failure.
    let (body_html, renders_blocks) =
        match crate::services::page_block_service::preview_body(&pool, &form.blocks).await {
            Some(preview) => (preview.html, preview.renders_blocks),
            None => (String::new(), false),
        };
    let mut response = crate::controllers::storefront::render(ContentView {
        header,
        title,
        body_html,
        blocks_css: renders_blocks,
        custom_css: String::new(),
        updated_label: None,
    });
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Builds the editor view for a stored template,
/// optionally carrying a refused save's submitted values.
async fn form_view_for(
    pool: &PgPool,
    admin: &crate::models::AdminIdentity,
    session: &Session,
    template: &crate::models::PageTemplate,
    values: Option<TemplateInput>,
) -> PageTemplateFormView {
    let values = values.unwrap_or_else(|| TemplateInput::from(template));
    let mut view = PageTemplateFormView {
        layout: content_layout(pool, admin, session).await,
        nav: "pages",
        heading: "テンプレートの編集".to_string(),
        action: format!("/admin/content/templates/{}", template.id),
        values: TemplateFormValues {
            title: values.name.clone(),
        },
        delete_url: Some(format!("/admin/content/templates/{}/delete", template.id)),
        block_editor: crate::views::admin::block_editor::BlockEditorData::empty(),
        blocks_error: None,
        name_error: None,
        form_ticket: String::new(),
    };
    view.form_ticket = crate::services::form_ticket_service::issue(
        session,
        &template_scope(template.id),
        template.updated_at.timestamp_micros(),
    )
    .await;
    view.block_editor = block_editor_data(pool, &values.blocks).await;
    view
}

/// Loads the shared block editor's data for one form
/// (the content pages' helper, same discipline).
async fn block_editor_data(
    pool: &PgPool,
    blocks_json: &str,
) -> crate::views::admin::block_editor::BlockEditorData {
    let products = crate::repositories::home_content_repository::list_product_options(pool)
        .await
        .unwrap_or_default();
    let categories = crate::repositories::category_repository::list_all(pool)
        .await
        .unwrap_or_default();
    crate::views::admin::block_editor::build(blocks_json, &products, &categories)
}

/// Renders the editor again with per-field errors.
async fn form_with_errors(
    pool: &PgPool,
    admin: &crate::models::AdminIdentity,
    session: &Session,
    input: TemplateInput,
    id: Option<i64>,
    errors: &[crate::validation::FieldError],
) -> Response {
    let mut view = match id {
        Some(id) => match page_template_service::get_template(pool, id).await {
            Ok(template) => form_view_for(pool, admin, session, &template, Some(input)).await,
            Err(_) => return record_not_found(pool, admin, session).await,
        },
        None => {
            let mut view = PageTemplateFormView {
                layout: content_layout(pool, admin, session).await,
                nav: "pages",
                heading: "テンプレートの登録".to_string(),
                action: "/admin/content/templates".to_string(),
                values: TemplateFormValues {
                    title: input.name.clone(),
                },
                delete_url: None,
                block_editor: crate::views::admin::block_editor::BlockEditorData::empty(),
                blocks_error: None,
                name_error: None,
                form_ticket: String::new(),
            };
            view.block_editor = block_editor_data(pool, &input.blocks).await;
            view
        }
    };
    view.blocks_error = field_error(errors, "blocks");
    view.name_error = field_error(errors, "name");
    render(view)
}

/// The layout with the content admin script enabled:
/// this surface is the one place `admin_content.js` loads.
async fn content_layout(
    pool: &PgPool,
    admin: &crate::models::AdminIdentity,
    session: &Session,
) -> crate::controllers::admin::AdminLayout {
    let mut layout = layout_for(pool, admin, session).await;
    layout.content_js = true;
    layout
}

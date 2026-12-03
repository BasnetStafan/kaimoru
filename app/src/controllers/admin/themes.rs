//! Admin theme authoring (internal themes design record Phase 3): the
//! library, the file editor, revisions, activation and
//! the preview mounts.
//!
//! Owners only, twice over: the permission guard maps
//! `/admin/themes` to Gate::OwnerOnly, and every handler
//! repeats the owner check (the /admin/admins
//! precedent), so the surface stays owner-only even if
//! one of the two is ever changed by mistake. Theme
//! authorship is the one surface that can put arbitrary
//! JavaScript in front of every storefront visitor —
//! that is exactly why it sits behind the strictest
//! gate the admin has (D7).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Form, Router, routing::get, routing::post};
use serde::Deserialize;
use sqlx::PgPool;
use tower_sessions::Session;

use super::{db_error, layout_for, render, set_flash};
use crate::error::AppError;
use crate::models::AdminIdentity;
use crate::repositories::theme_repository;
use crate::services::theme_service::{self, SchemaField, SearchEmbedParams, Slot};
use crate::session::CurrentAdmin;
use crate::validation::field_error;
use crate::views::admin::notfound::bare_403_html;
use crate::views::admin::themes::{
    CustomizeField, CustomizeGroup, ThemeCustomizeView, ThemeEditorView, ThemeFileRow,
    ThemeListView, ThemeRevisionRow, ThemeRevisionsView, ThemeRow, kind_label, slot_of_page,
};

/// Routes for the theme authoring surface.
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/admin/themes", get(list).post(create))
        .route("/admin/themes/duplicate", post(duplicate))
        .route("/admin/themes/rename", post(rename))
        .route("/admin/themes/{id}", get(editor))
        .route("/admin/themes/{id}/files", post(save_file))
        .route("/admin/themes/{id}/files/delete", post(delete_file))
        .route("/admin/themes/{id}/revisions", get(revisions))
        .route("/admin/themes/{id}/revisions/{rev}/restore", post(restore))
        .route("/admin/themes/{id}/activate", post(activate))
        .route("/admin/themes/{id}/deactivate", post(deactivate))
        .route("/admin/themes/{id}/delete", post(delete_theme))
        .route(
            "/admin/themes/{id}/customize",
            get(customize).post(customize_save),
        )
        .route(
            "/admin/themes/{id}/customize/publish",
            post(customize_publish),
        )
        .route(
            "/admin/themes/{id}/preview-settings",
            post(preview_settings),
        )
        .route("/admin/themes/{id}/preview/{slot}", get(preview))
        .route(
            "/admin/themes/{id}/preview-assets/{*path}",
            get(preview_asset),
        )
}

/// The styled 403 for a non-owner who somehow reaches a
/// handler: the same page the permission guard serves.
fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Html(bare_403_html())).into_response()
}

/// The layout with the theme admin script enabled: this
/// surface is the one place `theme_admin.js` loads.
async fn theme_layout(
    pool: &PgPool,
    admin: &AdminIdentity,
    session: &Session,
) -> crate::controllers::admin::AdminLayout {
    let mut layout = layout_for(pool, admin, session).await;
    layout.theme_admin_js = true;
    layout
}

/// Loads a theme or answers the library redirect with a
/// flash: a stale id (deleted in another tab) is an
/// operator state, not a server error.
async fn require_theme_or_redirect(
    pool: &PgPool,
    session: &Session,
    theme_id: i64,
) -> Result<crate::models::theme::Theme, Box<Response>> {
    match theme_repository::find_theme(pool, theme_id).await {
        Ok(Some(theme)) => Ok(theme),
        Ok(None) => {
            set_flash(session, "テーマが見つかりませんでした").await;
            Err(Box::new(Redirect::to("/admin/themes").into_response()))
        }
        Err(e) => Err(Box::new(db_error("themes", e))),
    }
}

/// The active theme id, for the list/editor badges.
async fn active_id(pool: &PgPool) -> Option<i64> {
    crate::services::shop_settings_service::load(pool)
        .await
        .active_theme_id
}

/// Builds the library rows.
async fn theme_rows(pool: &PgPool) -> Result<Vec<ThemeRow>, AppError> {
    let active = active_id(pool).await;
    let themes = theme_repository::list_themes(pool).await?;
    let mut rows = Vec::new();
    for theme in themes {
        let files = theme_repository::list_files(pool, theme.id).await?;
        rows.push(ThemeRow {
            id: theme.id,
            name: theme.name,
            is_active: active == Some(theme.id),
            file_count: files.len(),
            updated_label: crate::models::jst::jst_datetime_label(theme.updated_at),
        });
    }
    Ok(rows)
}

/// The theme library.
async fn list(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_rows(&pool).await {
        Ok(themes) => render(ThemeListView {
            layout: theme_layout(&pool, &admin, &session).await,
            nav: "theme_settings",
            themes,
            create_error: None,
            rename_error: None,
        }),
        Err(e) => db_error("themes", e),
    }
}

/// The create form body.
#[derive(Deserialize)]
pub struct CreateForm {
    /// The new theme's name.
    name: String,
}

/// Creates an empty theme and opens its editor.
async fn create(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(form): Form<CreateForm>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::create_theme(&pool, &form.name, admin.id).await {
        Ok(id) => {
            set_flash(&session, "テーマを作成しました").await;
            Redirect::to(&format!("/admin/themes/{id}")).into_response()
        }
        Err(AppError::Validation(errors)) => match theme_rows(&pool).await {
            Ok(themes) => render(ThemeListView {
                layout: theme_layout(&pool, &admin, &session).await,
                nav: "theme_settings",
                themes,
                create_error: field_error(&errors, "name"),
                rename_error: None,
            }),
            Err(e) => db_error("themes", e),
        },
        Err(e) => db_error("themes", e),
    }
}

/// The duplicate form body.
#[derive(Deserialize)]
pub struct DuplicateForm {
    /// The theme to copy.
    source_id: i64,
    /// The copy's name.
    name: String,
}

/// Duplicates a theme and opens the copy's editor.
async fn duplicate(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(form): Form<DuplicateForm>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::duplicate_theme(&pool, form.source_id, &form.name, admin.id).await {
        Ok(id) => {
            set_flash(&session, "テーマを複製しました").await;
            Redirect::to(&format!("/admin/themes/{id}")).into_response()
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "複製元のテーマが見つかりませんでした").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(AppError::Validation(errors)) => match theme_rows(&pool).await {
            Ok(themes) => render(ThemeListView {
                layout: theme_layout(&pool, &admin, &session).await,
                nav: "theme_settings",
                themes,
                create_error: field_error(&errors, "name"),
                rename_error: None,
            }),
            Err(e) => db_error("themes", e),
        },
        Err(e) => db_error("themes", e),
    }
}

/// The rename form body.
#[derive(Deserialize)]
pub struct RenameForm {
    /// The theme to rename.
    theme_id: i64,
    /// The new name.
    name: String,
}

/// Renames a theme.
async fn rename(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(form): Form<RenameForm>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::rename_theme(&pool, form.theme_id, &form.name, admin.id).await {
        Ok(()) => {
            set_flash(&session, "テーマ名を変更しました").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "テーマが見つかりませんでした").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(AppError::Validation(errors)) => match theme_rows(&pool).await {
            Ok(themes) => render(ThemeListView {
                layout: theme_layout(&pool, &admin, &session).await,
                nav: "theme_settings",
                themes,
                create_error: None,
                rename_error: field_error(&errors, "name"),
            }),
            Err(e) => db_error("themes", e),
        },
        Err(e) => db_error("themes", e),
    }
}

/// The editor's query: which file is open.
#[derive(Deserialize)]
pub struct EditorQuery {
    /// The open file's path; absent opens the first file.
    path: Option<String>,
}

/// Builds the editor view around one theme.
#[allow(clippy::too_many_arguments)]
async fn editor_view(
    pool: &PgPool,
    admin: &AdminIdentity,
    session: &Session,
    theme_id: i64,
    open_path: Option<String>,
    open_body: Option<String>,
    path_error: Option<String>,
    body_error: Option<String>,
    new_path_error: Option<String>,
) -> Result<ThemeEditorView, Box<Response>> {
    let theme = require_theme_or_redirect(pool, session, theme_id).await?;
    let files = match theme_repository::list_files(pool, theme_id).await {
        Ok(files) => files,
        Err(e) => return Err(Box::new(db_error("themes", e))),
    };
    let open_path = open_path.or_else(|| files.first().map(|f| f.path.clone()));
    let open_file = open_path
        .as_ref()
        .and_then(|path| files.iter().find(|f| &f.path == path));
    let (body, kind) = match (open_body, open_file) {
        (Some(body), _) => (
            body,
            open_path
                .as_deref()
                .and_then(|p| theme_service::classify_path(p).ok())
                .unwrap_or("")
                .to_string(),
        ),
        (None, Some(file)) => (file.body.clone(), file.kind.clone()),
        (None, None) => (String::new(), String::new()),
    };
    let preview_slot = open_path
        .as_deref()
        .and_then(slot_of_page)
        .map(str::to_string);
    Ok(ThemeEditorView {
        layout: theme_layout(pool, admin, session).await,
        nav: "theme_settings",
        theme_id,
        theme_name: theme.name,
        is_active: active_id(pool).await == Some(theme_id),
        files: files
            .iter()
            .map(|f| ThemeFileRow {
                path: f.path.clone(),
                kind_label: kind_label(&f.kind),
                chars: f.body.chars().count(),
                updated_label: crate::models::jst::jst_datetime_label(f.updated_at),
                is_open: open_path.as_deref() == Some(f.path.as_str()),
            })
            .collect(),
        open_path,
        open_body: body,
        open_kind: kind,
        preview_slot,
        path_error,
        body_error,
        new_path_error,
    })
}

/// The theme editor.
async fn editor(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
    Query(query): Query<EditorQuery>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match editor_view(
        &pool, &admin, &session, theme_id, query.path, None, None, None, None,
    )
    .await
    {
        Ok(view) => render(view),
        Err(response) => *response,
    }
}

/// The file save form body: a path and the whole body —
/// the editor always submits complete files.
#[derive(Deserialize)]
pub struct FileForm {
    /// The file's virtual path.
    path: String,
    /// The file's new body.
    body: String,
}

/// Saves one file (create or replace) and returns to
/// the editor with the file open.
async fn save_file(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
    Form(form): Form<FileForm>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    let existed = theme_repository::find_file(&pool, theme_id, &form.path)
        .await
        .map(|f| f.is_some())
        .unwrap_or(false);
    match theme_service::save_file(&pool, theme_id, &form.path, &form.body, admin.id).await {
        Ok(()) => {
            set_flash(&session, "ファイルを保存しました").await;
            Redirect::to(&format!("/admin/themes/{theme_id}?path={}", form.path)).into_response()
        }
        Err(AppError::Validation(errors)) => {
            let view = editor_view(
                &pool,
                &admin,
                &session,
                theme_id,
                Some(form.path.clone()),
                Some(form.body.clone()),
                if existed {
                    field_error(&errors, "path")
                } else {
                    None
                },
                field_error(&errors, "body"),
                if existed {
                    None
                } else {
                    field_error(&errors, "path")
                },
            )
            .await;
            match view {
                Ok(view) => render(view),
                Err(response) => *response,
            }
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "テーマが見つかりませんでした").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// The file delete form body.
#[derive(Deserialize)]
pub struct DeleteFileForm {
    /// The file to delete.
    path: String,
}

/// Deletes one file and returns to the editor.
async fn delete_file(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
    Form(form): Form<DeleteFileForm>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::delete_file(&pool, theme_id, &form.path, admin.id).await {
        Ok(()) => {
            set_flash(&session, "ファイルを削除しました").await;
            Redirect::to(&format!("/admin/themes/{theme_id}")).into_response()
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "ファイルが見つかりませんでした").await;
            Redirect::to(&format!("/admin/themes/{theme_id}")).into_response()
        }
        Err(AppError::Validation(errors)) => {
            set_flash(
                &session,
                &errors
                    .first()
                    .map(|e| e.message.clone())
                    .unwrap_or_default(),
            )
            .await;
            Redirect::to(&format!("/admin/themes/{theme_id}")).into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// The revision history.
async fn revisions(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    let theme = match require_theme_or_redirect(&pool, &session, theme_id).await {
        Ok(theme) => theme,
        Err(response) => return *response,
    };
    match theme_repository::list_revisions(&pool, theme_id).await {
        Ok(list) => render(ThemeRevisionsView {
            layout: theme_layout(&pool, &admin, &session).await,
            nav: "theme_settings",
            theme_id,
            theme_name: theme.name,
            revisions: list
                .iter()
                .map(|r| ThemeRevisionRow {
                    id: r.id,
                    note: r.note.clone(),
                    file_count: serde_json::from_str::<serde_json::Value>(&r.snapshot)
                        .ok()
                        .and_then(|v| v.get("files").and_then(|f| f.as_array()).map(|a| a.len()))
                        .unwrap_or(0),
                    created_label: crate::models::jst::jst_datetime_label(r.created_at),
                })
                .collect(),
        }),
        Err(e) => db_error("themes", e),
    }
}

/// Restores one revision (itself snapshot-guarded, so
/// the restore is undoable) and returns to the history.
async fn restore(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path((theme_id, revision_id)): Path<(i64, i64)>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::restore_revision(&pool, theme_id, revision_id, admin.id).await {
        Ok(()) => {
            set_flash(&session, "テーマを復元しました").await;
            Redirect::to(&format!("/admin/themes/{theme_id}/revisions")).into_response()
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "履歴が見つかりませんでした").await;
            Redirect::to(&format!("/admin/themes/{theme_id}/revisions")).into_response()
        }
        Err(AppError::Validation(errors)) => {
            set_flash(
                &session,
                &errors
                    .first()
                    .map(|e| e.message.clone())
                    .unwrap_or_default(),
            )
            .await;
            Redirect::to(&format!("/admin/themes/{theme_id}/revisions")).into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// Publishes a theme: the storefront switches to it on
/// the next request (activation invalidates the
/// settings cache), audit-logged by the service.
async fn activate(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::set_active_theme(&pool, Some(theme_id), admin.id).await {
        Ok(()) => {
            set_flash(&session, "テーマを公開しました").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "テーマが見つかりませんでした").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// Unpublishes the live theme: the storefront returns
/// to the compiled default.
async fn deactivate(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    if active_id(&pool).await != Some(theme_id) {
        set_flash(&session, "このテーマは公開中ではありません").await;
        return Redirect::to("/admin/themes").into_response();
    }
    match theme_service::set_active_theme(&pool, None, admin.id).await {
        Ok(()) => {
            set_flash(&session, "テーマの公開を解除しました").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// Deletes a theme (the service refuses the active
/// one: deactivate first, §6.5).
async fn delete_theme(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::delete_theme(&pool, theme_id).await {
        Ok(()) => {
            set_flash(&session, "テーマを削除しました").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "テーマが見つかりませんでした").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(AppError::Validation(errors)) => {
            set_flash(
                &session,
                &errors
                    .first()
                    .map(|e| e.message.clone())
                    .unwrap_or_default(),
            )
            .await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// The preview's query: the product picker id and the
/// search parameters, all optional.
#[derive(Deserialize)]
pub struct PreviewQuery {
    /// Product id for the product slot.
    id: Option<String>,
    /// Search keyword for the search slot.
    q: Option<String>,
    /// Search category.
    category: Option<String>,
    /// Search lowest price.
    min_price: Option<String>,
    /// Search highest price.
    max_price: Option<String>,
    /// Search sort.
    sort: Option<String>,
    /// Search in-stock flag.
    in_stock: Option<String>,
}

/// `GET /admin/themes/{id}/preview/{slot}` — a draft
/// theme's page with real data (§5.5). The scoped
/// header exception (frame-ancestors 'self', no
/// X-Frame-Options) is applied by the routes.rs
/// middleware for exactly these mounts.
async fn preview(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path((theme_id, slot)): Path<(i64, String)>,
    Query(query): Query<PreviewQuery>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    let slot = match slot.as_str() {
        "home" => Slot::Home,
        "search" => Slot::Search,
        "product" => Slot::Product,
        "cart" => Slot::Cart,
        _ => return (StatusCode::NOT_FOUND, "Not Found").into_response(),
    };
    let search = SearchEmbedParams {
        q: query.q.clone(),
        category: query.category.clone(),
        min_price_yen: query.min_price.clone(),
        max_price_yen: query.max_price.clone(),
        sort: query.sort.clone(),
        in_stock: query.in_stock.as_deref() == Some("1"),
        page: 1,
    };
    match theme_service::preview_page(
        &pool,
        &session,
        theme_id,
        slot,
        Some(&search),
        query.id.as_deref(),
    )
    .await
    {
        Some(response) => response,
        None => (
            StatusCode::NOT_FOUND,
            Html("このテーマには、このページのファイルがありません。".to_string()),
        )
            .into_response(),
    }
}

/// `GET /admin/themes/{id}/preview-assets/{path}` — a
/// draft theme's CSS/JS, plus its generated settings.js
/// from the *draft* values (§5.5/§9.4). Preview
/// responses are never cached: a draft changes under
/// the author's hands.
async fn preview_asset(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path((theme_id, path)): Path<(i64, String)>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    if path == "settings.js" {
        // The customizer's session-held preview values
        // win over the draft (§9.2): the frame shows the
        // operator's unsaved edits, nobody else's.
        let preview_values = session
            .get::<String>(&preview_settings_key(theme_id))
            .await
            .ok()
            .flatten();
        return match theme_repository::find_theme(&pool, theme_id).await {
            Ok(Some(theme)) => (
                StatusCode::OK,
                [
                    (axum::http::header::CONTENT_TYPE, "text/javascript"),
                    (axum::http::header::CACHE_CONTROL, "no-store"),
                ],
                match &preview_values {
                    Some(values) => theme_service::settings_js_with(&theme, values),
                    None => theme_service::settings_js(&theme, true),
                },
            )
                .into_response(),
            _ => (StatusCode::NOT_FOUND, "Not Found").into_response(),
        };
    }
    match theme_service::theme_asset(&pool, theme_id, &path).await {
        Some(asset) => (
            StatusCode::OK,
            [
                (axum::http::header::CONTENT_TYPE, asset.content_type),
                (axum::http::header::CACHE_CONTROL, "no-store"),
            ],
            asset.body,
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "Not Found").into_response(),
    }
}

// ---------------------------------------------------------------------------
// The customizer (§9.2): schema-driven form, draft /
// published values, session-held preview values.
// ---------------------------------------------------------------------------

/// The session key holding one theme's preview values:
/// the customizer's unsaved edits, reflected in the
/// preview frame only (the page builder's
/// `pb_preview_settings:{id}` pattern, §9.2).
fn preview_settings_key(theme_id: i64) -> String {
    format!("theme_preview_settings:{theme_id}")
}

/// Parses the customizer's form into settings values
/// against the schema: every field is read by its kind
/// (an absent checkbox is `false`; a range must parse
/// as an integer), then validated by §9.1's value
/// rules. Returns the values and per-field errors.
fn settings_from_form(
    fields: &[SchemaField],
    form: &std::collections::HashMap<String, String>,
) -> (serde_json::Value, std::collections::HashMap<String, String>) {
    let mut values = serde_json::Map::new();
    let mut errors = std::collections::HashMap::new();
    for field in fields {
        let value = match field.kind.as_str() {
            "checkbox" => serde_json::json!(form.contains_key(&field.id)),
            "range" => match form
                .get(&field.id)
                .and_then(|v| v.trim().parse::<i64>().ok())
            {
                Some(n) => serde_json::json!(n),
                None => {
                    errors.insert(field.id.clone(), "整数で入力してください".to_string());
                    continue;
                }
            },
            _ => serde_json::json!(form.get(&field.id).cloned().unwrap_or_default()),
        };
        if let Err(message) = theme_service::validate_setting_value(field, &value) {
            errors.insert(field.id.clone(), message);
        }
        values.insert(field.id.clone(), value);
    }
    (serde_json::Value::Object(values), errors)
}

/// Builds the customizer view for one theme around a
/// set of values (the draft by default; the submitted
/// values when a save failed, so nothing typed is
/// lost).
async fn customize_view(
    pool: &PgPool,
    admin: &AdminIdentity,
    session: &Session,
    theme_id: i64,
    values: &serde_json::Value,
    errors: &std::collections::HashMap<String, String>,
) -> Result<ThemeCustomizeView, Box<Response>> {
    let theme = require_theme_or_redirect(pool, session, theme_id).await?;
    let schema = theme_service::parse_json(&theme.settings_schema);
    let fields = theme_service::parse_schema(&schema).unwrap_or_default();
    let uploads = theme_service::upload_image_paths();
    let mut groups: Vec<CustomizeGroup> = Vec::new();
    for field in &fields {
        let value = values
            .get(&field.id)
            .cloned()
            .unwrap_or(field.default.clone());
        let rendered = CustomizeField {
            id: field.id.clone(),
            kind: field.kind.clone(),
            label: field.label.clone(),
            value: match &value {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Number(n) => n.to_string(),
                serde_json::Value::Bool(b) => b.to_string(),
                _ => String::new(),
            },
            checked: value.as_bool().unwrap_or(false),
            options: field.options.clone(),
            uploads: uploads.clone(),
            min: field.min,
            max: field.max,
            step: field.step,
            error: errors.get(&field.id).cloned(),
        };
        match groups.iter_mut().find(|g| g.name == field.group) {
            Some(group) => group.fields.push(rendered),
            None => groups.push(CustomizeGroup {
                name: field.group.clone(),
                fields: vec![rendered],
            }),
        }
    }
    Ok(ThemeCustomizeView {
        layout: theme_layout(pool, admin, session).await,
        nav: "theme_settings",
        theme_id,
        theme_name: theme.name.clone(),
        is_active: active_id(pool).await == Some(theme_id),
        has_schema: !fields.is_empty(),
        groups,
        unpublished: theme.settings_values != theme.published_settings_values,
    })
}

/// The customizer page.
async fn customize(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    let theme = match require_theme_or_redirect(&pool, &session, theme_id).await {
        Ok(theme) => theme,
        Err(response) => return *response,
    };
    let values = theme_service::merged_settings(&theme.settings_schema, &theme.settings_values);
    match customize_view(
        &pool,
        &admin,
        &session,
        theme_id,
        &values,
        &std::collections::HashMap::new(),
    )
    .await
    {
        Ok(view) => render(view),
        Err(response) => *response,
    }
}

/// Saves the draft values (validated whole against the
/// schema; a failure re-renders with the typed values
/// and their errors, and writes nothing).
async fn customize_save(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
    Form(form): Form<std::collections::HashMap<String, String>>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    let theme = match require_theme_or_redirect(&pool, &session, theme_id).await {
        Ok(theme) => theme,
        Err(response) => return *response,
    };
    let schema = theme_service::parse_json(&theme.settings_schema);
    let fields = match theme_service::parse_schema(&schema) {
        Ok(fields) => fields,
        Err(message) => {
            set_flash(&session, &message).await;
            return Redirect::to(&format!("/admin/themes/{theme_id}/customize")).into_response();
        }
    };
    let (values, errors) = settings_from_form(&fields, &form);
    if !errors.is_empty() {
        return match customize_view(&pool, &admin, &session, theme_id, &values, &errors).await {
            Ok(view) => render(view),
            Err(response) => *response,
        };
    }
    match theme_service::save_settings_values(&pool, theme_id, &values, admin.id).await {
        Ok(()) => {
            set_flash(&session, "カスタマイズの下書きを保存しました").await;
            Redirect::to(&format!("/admin/themes/{theme_id}/customize")).into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// Publishes the draft values (audit-logged by the
/// service, §9.4).
async fn customize_publish(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    match theme_service::publish_settings(&pool, theme_id, admin.id).await {
        Ok(()) => {
            set_flash(&session, "テーマ設定を公開しました").await;
            Redirect::to(&format!("/admin/themes/{theme_id}/customize")).into_response()
        }
        Err(AppError::NotFound) => {
            set_flash(&session, "テーマが見つかりませんでした").await;
            Redirect::to("/admin/themes").into_response()
        }
        Err(e) => db_error("themes", e),
    }
}

/// The preview-values endpoint (§9.2): the customizer's
/// debounced autosave. The values are validated whole,
/// then held in the admin's session — the preview
/// routes read them from there, so an unsaved edit
/// shows in the frame and nowhere else (never the
/// storefront, never another admin's preview).
async fn preview_settings(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Path(theme_id): Path<i64>,
    Form(form): Form<std::collections::HashMap<String, String>>,
) -> Response {
    if !admin.is_owner() {
        return forbidden();
    }
    let theme = match theme_repository::find_theme(&pool, theme_id).await {
        Ok(Some(theme)) => theme,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                axum::Json(serde_json::json!({ "ok": false })),
            )
                .into_response();
        }
        Err(e) => return db_error("themes", e),
    };
    let schema = theme_service::parse_json(&theme.settings_schema);
    let fields = theme_service::parse_schema(&schema).unwrap_or_default();
    let (values, errors) = settings_from_form(&fields, &form);
    if !errors.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            axum::Json(serde_json::json!({ "ok": false })),
        )
            .into_response();
    }
    let _ = session
        .insert(&preview_settings_key(theme_id), values.to_string())
        .await;
    axum::Json(serde_json::json!({ "ok": true })).into_response()
}

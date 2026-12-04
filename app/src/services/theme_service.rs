//! DB-stored storefront themes (internal themes design record): the
//! service layer every theme surface reads and writes
//! through — validation and snapshot-disciplined saves,
//! the active-theme resolution the API descriptor, the
//! generated settings asset and the page serving all
//! share, so they can never disagree about which theme
//! is live or what its settings are.
//!
//! The security posture lives here as much as in the
//! routes: authorship is owner-only at the route layer
//! (D7), every save snapshots the whole theme first
//! (D8), serving falls back to the compiled page on any
//! failure (D2), and nothing in this module ever lets a
//! theme touch a price, a total or an order — themes
//! only ever *display* API data.

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tower_sessions::Session;

use crate::error::AppError;
use crate::models::theme::{Theme, ThemeFile};
use crate::repositories::{category_repository, shop_settings_repository, theme_repository};
use crate::services::{api_catalog_service, favorite_service, product_service, review_service};
use crate::validation::FieldError;

/// One authored file's character cap (§6.4): 10× the
/// HTML block's cap — a full page document is
/// legitimately larger.
pub const MAX_FILE_CHARS: usize = 200_000;
/// The settings schema's own character cap (§6.4).
pub const MAX_SCHEMA_CHARS: usize = 50_000;
/// How many files one theme may hold (§6.4).
pub const MAX_FILES: usize = 40;
/// A theme's total character budget (§6.4).
pub const MAX_TOTAL_CHARS: usize = 2_000_000;
/// The embedded page-data block's byte cap (§A.5):
/// above it the server embeds nothing and the SDK
/// fetches — a pathological catalogue can never bloat
/// every page.
pub const PAGE_DATA_CAP_BYTES: usize = 65_536;
/// The virtual path of the settings schema file: data
/// the admin UI consumes, never served as an asset.
pub const SCHEMA_PATH: &str = "settings_schema.json";
/// The SDK's versioned stable URL (SDK-1/SDK-2).
pub const SDK_URL: &str = "/static/sdk/kaimoru-theme-1.js";

// ---------------------------------------------------------------------------
// Validation (§6.4, fail-closed)
// ---------------------------------------------------------------------------

/// Classifies a virtual path into its file kind, or
/// refuses it: the grammar is the whole allowlist —
/// the four page slots, `assets/<name>.css|js`, and the
/// schema file. `<name>` is `[a-z0-9][a-z0-9-_]*`, so no
/// path can escape the virtual tree or claim a
/// surprising content type.
pub fn classify_path(path: &str) -> Result<&'static str, String> {
    if path == SCHEMA_PATH {
        return Ok("json");
    }
    if let Some(name) = path
        .strip_prefix("pages/")
        .and_then(|p| p.strip_suffix(".html"))
    {
        return match name {
            "home" | "search" | "product" | "cart" => Ok("page"),
            _ => Err(format!(
                "ページのパスは pages/(home|search|product|cart).html のいずれかです: {path}"
            )),
        };
    }
    if let Some(rest) = path.strip_prefix("assets/") {
        let (name, kind) = if let Some(n) = rest.strip_suffix(".css") {
            (n, "css")
        } else if let Some(n) = rest.strip_suffix(".js") {
            (n, "js")
        } else {
            return Err(format!("アセットは .css か .js のファイルだけです: {path}"));
        };
        if valid_asset_name(name) {
            return Ok(kind);
        }
        return Err(format!(
            "アセット名は英小文字・数字・ハイフン・アンダースコアだけです: {path}"
        ));
    }
    Err(format!(
        "パスは pages/…、assets/…、settings_schema.json のいずれかです: {path}"
    ))
}

/// Whether an asset's base name matches `[a-z0-9][a-z0-9-_]*`.
fn valid_asset_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Validates one file's body for its kind: the caps,
/// and for pages the §5.3 injection points — a page
/// without `<head`/`</head>`/`</body>` could never be
/// served, so it is refused at save time, naming the
/// missing piece.
pub fn validate_body(kind: &str, body: &str) -> Result<(), String> {
    let cap = if kind == "json" {
        MAX_SCHEMA_CHARS
    } else {
        MAX_FILE_CHARS
    };
    if body.chars().count() > cap {
        return Err(format!(
            "ファイルは {cap} 文字までです（現在 {} 文字）",
            body.chars().count()
        ));
    }
    if kind == "json" && serde_json::from_str::<Value>(body).is_err() {
        return Err("settings_schema.json は正しい JSON ではありません".to_string());
    }
    if kind == "page" {
        for needle in ["<head", "</head>", "</body>"] {
            if !body.contains(needle) {
                return Err(format!(
                    "ページファイルには {needle} が必要です（サーバーがタグを差し込む位置です）"
                ));
            }
        }
    }
    Ok(())
}

/// The SHA-256 hex of a file body, computed on save
/// (§5.4): asset URLs carry its first 8 characters.
pub fn content_hash(body: &str) -> String {
    format!("{:x}", Sha256::digest(body.as_bytes()))
}

/// One validation failure as the admin forms render it.
fn invalid(field: &'static str, message: String) -> AppError {
    AppError::Validation(vec![FieldError::new(field, &message)])
}

// ---------------------------------------------------------------------------
// Snapshots (§6.3)
// ---------------------------------------------------------------------------

/// The whole-theme snapshot JSON: every file's path and
/// body, the schema, and the draft settings — a theme
/// is only coherent as a set, so revisions snapshot the
/// set, never a single file.
fn snapshot_json(theme: &Theme, files: &[ThemeFile]) -> String {
    let file_list: Vec<Value> = files
        .iter()
        .map(|f| json!({ "path": f.path, "body": f.body }))
        .collect();
    json!({
        "files": file_list,
        "settings_schema": parse_json(&theme.settings_schema),
        "settings_values": parse_json(&theme.settings_values),
    })
    .to_string()
}

/// Parses a stored JSON text column; a corrupt stored
/// value degrades to `null` rather than failing the
/// read (the write path validates, so this is a
/// belt-and-braces fallback, never the expected path).
pub fn parse_json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

/// Snapshots the theme's pre-save state inside `tx`,
/// then prunes: every write path opens with this, so
/// the snapshot always holds the state the save is
/// about to replace (D8). The caller reads the theme
/// and its files first (the content-pages shape: read,
/// then transact), so the snapshot and the write are
/// one atomic unit.
async fn snapshot_now(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme: &Theme,
    files: &[ThemeFile],
    note: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    let snapshot = snapshot_json(theme, files);
    theme_repository::insert_revision(tx, theme.id, &snapshot, note, admin_id).await?;
    theme_repository::prune_revisions(tx, theme.id).await
}

// ---------------------------------------------------------------------------
// Write paths (owner-only at the route layer, D7)
// ---------------------------------------------------------------------------

/// Loads a theme or answers the shared not-found.
async fn require_theme(pool: &PgPool, theme_id: i64) -> Result<Theme, AppError> {
    theme_repository::find_theme(pool, theme_id)
        .await?
        .ok_or(AppError::NotFound)
}

/// Creates an empty theme (no files, no schema) and
/// returns its id. The name is the only validated
/// input: non-empty, bounded.
pub async fn create_theme(pool: &PgPool, name: &str, admin_id: i64) -> Result<i64, AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(invalid(
            "name",
            "テーマ名は1〜100文字で入力してください".to_string(),
        ));
    }
    theme_repository::insert_theme(pool, name, admin_id).await
}

/// Duplicates a theme wholesale — files, schema and
/// both settings columns — under a new name, as a draft
/// (a copy is never the active theme). The copy starts
/// with an empty revision history: the copy *is* its
/// initial state.
pub async fn duplicate_theme(
    pool: &PgPool,
    theme_id: i64,
    new_name: &str,
    admin_id: i64,
) -> Result<i64, AppError> {
    let source = require_theme(pool, theme_id).await?;
    let files = theme_repository::list_files(pool, theme_id).await?;
    let new_id = create_theme(pool, new_name, admin_id).await?;
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    for file in &files {
        theme_repository::upsert_file(
            &mut tx,
            new_id,
            &file.path,
            &file.kind,
            &file.body,
            &file.content_hash,
            admin_id,
        )
        .await?;
    }
    theme_repository::update_schema(&mut tx, new_id, &source.settings_schema, admin_id).await?;
    theme_repository::update_settings_values(&mut tx, new_id, &source.settings_values, admin_id)
        .await?;
    sqlx::query("UPDATE themes SET published_settings_values = $2 WHERE id = $1")
        .bind(new_id)
        .bind(&source.published_settings_values)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::db("copy published settings", e))?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    Ok(new_id)
}

/// Renames a theme (a metadata save: it snapshots like
/// every other save, D8, so the rename is undoable in
/// the same history as the file edits it sits between).
pub async fn rename_theme(
    pool: &PgPool,
    theme_id: i64,
    name: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(invalid(
            "name",
            "テーマ名は1〜100文字で入力してください".to_string(),
        ));
    }
    let theme = require_theme(pool, theme_id).await?;
    let files = theme_repository::list_files(pool, theme_id).await?;
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    snapshot_now(&mut tx, &theme, &files, "rename", admin_id).await?;
    theme_repository::rename_theme(&mut tx, theme_id, name, admin_id).await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    Ok(())
}

/// Saves one file — the editor's write path. Validates
/// the whole payload first (§6.4 fail-closed), then
/// snapshots and writes in one transaction. Saving
/// `settings_schema.json` also mirrors the schema into
/// the theme's column (the read copy the customizer
/// and the descriptor consume), re-serialised to its
/// canonical form.
pub async fn save_file(
    pool: &PgPool,
    theme_id: i64,
    path: &str,
    body: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    let kind = classify_path(path).map_err(|m| invalid("path", m))?;
    validate_body(kind, body).map_err(|m| invalid("body", m))?;
    if path == SCHEMA_PATH {
        let schema = parse_json(body);
        parse_schema(&schema).map_err(|m| invalid("body", m))?;
    }
    let theme = require_theme(pool, theme_id).await?;
    let files = theme_repository::list_files(pool, theme_id).await?;
    let replacing = files.iter().any(|f| f.path == path);
    if !replacing && files.len() >= MAX_FILES {
        return Err(invalid(
            "path",
            format!("ファイルは1テーマ {MAX_FILES} 件までです"),
        ));
    }
    let total: usize = files
        .iter()
        .filter(|f| f.path != path)
        .map(|f| f.body.chars().count())
        .sum::<usize>()
        + body.chars().count();
    if total > MAX_TOTAL_CHARS {
        return Err(invalid(
            "body",
            format!("テーマ全体で {MAX_TOTAL_CHARS} 文字までです"),
        ));
    }
    let stored_body = if kind == "json" {
        parse_json(body).to_string()
    } else {
        body.to_string()
    };
    let hash = content_hash(&stored_body);
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    snapshot_now(&mut tx, &theme, &files, &format!("file: {path}"), admin_id).await?;
    theme_repository::upsert_file(&mut tx, theme_id, path, kind, &stored_body, &hash, admin_id)
        .await?;
    if path == SCHEMA_PATH {
        theme_repository::update_schema(&mut tx, theme_id, &stored_body, admin_id).await?;
        crate::services::admin::audit_service::record(
            &mut tx,
            admin_id,
            "theme.schema_update",
            "theme",
            Some(theme_id),
        )
        .await?;
    }
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    Ok(())
}

/// Deletes one file (snapshotting first). Deleting the
/// schema file resets the schema column to `null` —
/// the file and its mirror never disagree.
pub async fn delete_file(
    pool: &PgPool,
    theme_id: i64,
    path: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    classify_path(path).map_err(|m| invalid("path", m))?;
    let theme = require_theme(pool, theme_id).await?;
    let files = theme_repository::list_files(pool, theme_id).await?;
    if !files.iter().any(|f| f.path == path) {
        return Err(AppError::NotFound);
    }
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    snapshot_now(
        &mut tx,
        &theme,
        &files,
        &format!("delete: {path}"),
        admin_id,
    )
    .await?;
    theme_repository::delete_file(&mut tx, theme_id, path, admin_id).await?;
    if path == SCHEMA_PATH {
        theme_repository::update_schema(&mut tx, theme_id, "null", admin_id).await?;
    }
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    Ok(())
}

/// Saves the draft customizer values (Phase 5's write
/// path; the schema validation of §9.1 sits in the
/// customizer service — this is the storage move, with
/// the snapshot discipline every save shares).
pub async fn save_settings_values(
    pool: &PgPool,
    theme_id: i64,
    values: &Value,
    admin_id: i64,
) -> Result<(), AppError> {
    if !values.is_object() {
        return Err(invalid(
            "settings",
            "設定値はオブジェクトでなければなりません".to_string(),
        ));
    }
    let theme = require_theme(pool, theme_id).await?;
    let files = theme_repository::list_files(pool, theme_id).await?;
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    snapshot_now(&mut tx, &theme, &files, "settings", admin_id).await?;
    theme_repository::update_settings_values(&mut tx, theme_id, &values.to_string(), admin_id)
        .await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    Ok(())
}

/// Publishes a theme's draft customizer values
/// (§9.4): the published column takes the draft, the
/// audit row commits in the same transaction, and the
/// storefront's settings.js changes on the next read —
/// no activation involved (the deliberate C4
/// asymmetry: files ship by activation, settings by
/// publishing).
pub async fn publish_settings(pool: &PgPool, theme_id: i64, admin_id: i64) -> Result<(), AppError> {
    require_theme(pool, theme_id).await?;
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    theme_repository::publish_settings(&mut tx, theme_id, admin_id).await?;
    crate::services::admin::audit_service::record(
        &mut tx,
        admin_id,
        "theme.settings_publish",
        "theme",
        Some(theme_id),
    )
    .await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    Ok(())
}

/// Restores a revision: the snapshot is written back
/// as a normal save — which itself snapshots the
/// pre-restore state first, so a restore is undoable
/// (the content-pages behaviour, §6.3). The restored
/// set is validated whole before anything is written.
pub async fn restore_revision(
    pool: &PgPool,
    theme_id: i64,
    revision_id: i64,
    admin_id: i64,
) -> Result<(), AppError> {
    let theme = require_theme(pool, theme_id).await?;
    let revision = theme_repository::find_revision(pool, theme_id, revision_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let snapshot: Value = parse_json(&revision.snapshot);
    let snap_files = snapshot
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("snapshot", "リビジョンの形式が正しくありません".to_string()))?;
    if snap_files.len() > MAX_FILES {
        return Err(invalid(
            "snapshot",
            format!("ファイルは1テーマ {MAX_FILES} 件までです"),
        ));
    }
    let mut restored: Vec<(String, &'static str, String)> = Vec::new();
    let mut total = 0usize;
    for entry in snap_files {
        let (Some(path), Some(body)) = (
            entry.get("path").and_then(Value::as_str),
            entry.get("body").and_then(Value::as_str),
        ) else {
            return Err(invalid(
                "snapshot",
                "リビジョンの形式が正しくありません".to_string(),
            ));
        };
        let kind = classify_path(path).map_err(|m| invalid("path", m))?;
        validate_body(kind, body).map_err(|m| invalid("body", m))?;
        total += body.chars().count();
        restored.push((path.to_string(), kind, body.to_string()));
    }
    if total > MAX_TOTAL_CHARS {
        return Err(invalid(
            "snapshot",
            format!("テーマ全体で {MAX_TOTAL_CHARS} 文字までです"),
        ));
    }
    let schema = snapshot
        .get("settings_schema")
        .cloned()
        .unwrap_or(Value::Null)
        .to_string();
    let values = snapshot
        .get("settings_values")
        .cloned()
        .unwrap_or_else(|| json!({}))
        .to_string();
    let current_files = theme_repository::list_files(pool, theme_id).await?;
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    snapshot_now(&mut tx, &theme, &current_files, "restore", admin_id).await?;
    for file in &current_files {
        theme_repository::delete_file(&mut tx, theme_id, &file.path, admin_id).await?;
    }
    for (path, kind, body) in &restored {
        let hash = content_hash(body);
        theme_repository::upsert_file(&mut tx, theme_id, path, kind, body, &hash, admin_id).await?;
    }
    theme_repository::update_schema(&mut tx, theme_id, &schema, admin_id).await?;
    theme_repository::update_settings_values(&mut tx, theme_id, &values, admin_id).await?;
    crate::services::admin::audit_service::record(
        &mut tx,
        admin_id,
        "theme.restore",
        "theme",
        Some(theme_id),
    )
    .await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    Ok(())
}

/// Deletes a theme. The active theme is refused here
/// (deactivate first — §6.5); the FK's ON DELETE SET
/// NULL is a backstop, never the mechanism.
pub async fn delete_theme(pool: &PgPool, theme_id: i64) -> Result<(), AppError> {
    require_theme(pool, theme_id).await?;
    let settings = crate::services::shop_settings_service::load(pool).await;
    if settings.active_theme_id == Some(theme_id) {
        return Err(invalid(
            "theme",
            "公開中のテーマは削除できません。先に公開を解除してください".to_string(),
        ));
    }
    theme_repository::delete_theme(pool, theme_id).await
}

/// Points the storefront at a theme (or back to the
/// compiled default with `None`): the pointer write and
/// its audit row commit together (§7.6), then the
/// settings cache is invalidated, so activation takes
/// effect on the next request, not a TTL later
/// (§5.3 step 1).
pub async fn set_active_theme(
    pool: &PgPool,
    theme_id: Option<i64>,
    admin_id: i64,
) -> Result<(), AppError> {
    if let Some(id) = theme_id {
        require_theme(pool, id).await?;
    }
    let action = if theme_id.is_some() {
        "theme.activate"
    } else {
        "theme.deactivate"
    };
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    if let Some(id) = theme_id {
        // Activation also publishes the draft settings
        // (§9.4): a theme goes live whole — its files
        // and the values its author last saved — never
        // with a stale published column from an earlier
        // life.
        theme_repository::publish_settings(&mut tx, id, admin_id).await?;
    }
    shop_settings_repository::set_active_theme_id_tx(&mut tx, theme_id).await?;
    crate::services::admin::audit_service::record(&mut tx, admin_id, action, "theme", theme_id)
        .await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    crate::services::shop_settings_service::invalidate_cache();
    Ok(())
}

// ---------------------------------------------------------------------------
// The active theme: descriptor, assets, settings.js
// ---------------------------------------------------------------------------

/// The active theme's descriptor facts: `(id, name)` of
/// the theme `shop_settings.active_theme_id` points at,
/// and its published customizer settings. `None` theme
/// under the compiled default (D2/D3), with empty
/// settings.
pub async fn active_theme_descriptor(
    pool: &PgPool,
) -> Result<(Option<(i64, String)>, Value), AppError> {
    let settings = crate::services::shop_settings_service::load(pool).await;
    let Some(theme_id) = settings.active_theme_id else {
        return Ok((None, json!({})));
    };
    match theme_repository::find_theme(pool, theme_id).await? {
        Some(theme) => {
            let values = merged_settings(&theme.settings_schema, &theme.published_settings_values);
            Ok((Some((theme.id, theme.name.clone())), values))
        }
        None => Ok((None, json!({}))),
    }
}

/// The generated settings asset's body (§5.2): the
/// theme's settings as JSON inside the fixed assignment
/// wrapper the SDK reads. Generated on read, never
/// stored, never editable. `draft` selects the draft
/// values (preview) over the published ones (live).
pub fn settings_js(theme: &Theme, draft: bool) -> String {
    settings_js_with(
        theme,
        if draft {
            &theme.settings_values
        } else {
            &theme.published_settings_values
        },
    )
}

/// The settings script for explicit values (already
/// the caller's chosen column): merged over the schema
/// defaults, like every settings read (§9.1).
pub fn settings_js_with(theme: &Theme, values_json: &str) -> String {
    let values = merged_settings(&theme.settings_schema, values_json);
    format!(
        "window.KAIMORU_THEME_SETTINGS = {};",
        escape_json(&values.to_string())
    )
}

/// Escapes a JSON text for safe embedding in script
/// contexts: `<`, `>` and `&` become their unicode
/// escape forms, so no payload value can ever close a script
/// block or comment it out. The escapes are valid JSON
/// and valid JS string escapes, so the data round-trips
/// byte-identically through `JSON.parse`.
fn escape_json(serialized: &str) -> String {
    serialized
        .replace('&', "\\u0026")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
}

/// One servable asset of a theme: its content type and
/// body and content hash. Only `.css`/`.js` files are
/// ever assets (§5.1) — an HTML path requested as an
/// asset is a 404, enforced here by the classification.
pub struct ThemeAsset {
    /// The response content type.
    pub content_type: &'static str,
    /// The file body.
    pub body: String,
    /// The file's full content hash.
    pub content_hash: String,
}

/// Returns one asset of the *active* theme (§5.1: the
/// public route serves only the active theme's files —
/// any other theme id is a 404, so drafts can never be
/// enumerated through it).
pub async fn active_asset(pool: &PgPool, theme_id: i64, path: &str) -> Option<ThemeAsset> {
    let settings = crate::services::shop_settings_service::load(pool).await;
    if settings.active_theme_id != Some(theme_id) {
        return None;
    }
    theme_asset(pool, theme_id, path).await
}

/// Returns one asset of any theme: the preview route's
/// read, behind the admin gate (D7) — never mounted on
/// a public surface.
pub async fn theme_asset(pool: &PgPool, theme_id: i64, path: &str) -> Option<ThemeAsset> {
    let kind = classify_path(path).ok()?;
    let content_type = match kind {
        "css" => "text/css",
        "js" => "text/javascript",
        _ => return None,
    };
    match theme_repository::find_file(pool, theme_id, path).await {
        Ok(Some(file)) => Some(ThemeAsset {
            content_type,
            body: file.body,
            content_hash: file.content_hash,
        }),
        Ok(None) => None,
        Err(e) => {
            tracing::error!("theme asset read failed: {e}");
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Page serving (§5.3 + §A.5)
// ---------------------------------------------------------------------------

/// A storefront route slot a theme can override (§2.2).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// `GET /` — `pages/home.html`.
    Home,
    /// `GET /search`, `GET /categories` — `pages/search.html`.
    Search,
    /// `GET /products/{id}` — `pages/product.html`.
    Product,
    /// `GET /cart` — `pages/cart.html`.
    Cart,
}

impl Slot {
    /// The slot's page file path inside a theme.
    pub fn page_path(self) -> &'static str {
        match self {
            Slot::Home => "pages/home.html",
            Slot::Search => "pages/search.html",
            Slot::Product => "pages/product.html",
            Slot::Cart => "pages/cart.html",
        }
    }

    /// The slot's key in the embedded data envelope.
    pub fn key(self) -> &'static str {
        match self {
            Slot::Home => "home",
            Slot::Search => "search",
            Slot::Product => "product",
            Slot::Cart => "cart",
        }
    }
}

/// The search request's raw parameters, carried into
/// the embedded data builder so the block answers the
/// same search the page's JS would run (§A.5) — the
/// `/api/v1/products/search` mapping, verbatim.
pub struct SearchEmbedParams {
    /// Keyword text.
    pub q: Option<String>,
    /// Category filter.
    pub category: Option<String>,
    /// Lowest price bound, raw.
    pub min_price_yen: Option<String>,
    /// Highest price bound, raw.
    pub max_price_yen: Option<String>,
    /// Sort key from the storefront allowlist.
    pub sort: Option<String>,
    /// Whether to keep only products with stock.
    pub in_stock: bool,
    /// 1-based page number.
    pub page: i64,
}

/// Resolves the active theme and its files, or `None`
/// (the compiled default, or any read failure — logged
/// at error level, per §5.3's silent-to-the-visitor
/// fallback).
async fn active_theme_and_files(pool: &PgPool) -> Option<(Theme, Vec<ThemeFile>)> {
    let settings = crate::services::shop_settings_service::load(pool).await;
    let theme_id = settings.active_theme_id?;
    let theme = match theme_repository::find_theme(pool, theme_id).await {
        Ok(Some(theme)) => theme,
        Ok(None) => return None,
        Err(e) => {
            tracing::error!("active theme read failed, serving compiled: {e}");
            return None;
        }
    };
    match theme_repository::list_files(pool, theme_id).await {
        Ok(files) => Some((theme, files)),
        Err(e) => {
            tracing::error!("active theme files read failed, serving compiled: {e}");
            None
        }
    }
}

/// Renders one themed page: the author's document plus
/// the §5.3 injections — CSS links and the settings
/// script before `</head>`; the §A.5 data block, the
/// SDK and the theme's scripts before `</body>`, in
/// that order. `asset_base` is the URL prefix the
/// page's assets resolve under (`/theme-assets/{id}`
/// live, the preview prefix in the admin). Returns
/// `None` when the theme has no file for the slot or
/// the document lacks an injection point — the caller
/// then serves the compiled page (D2).
pub fn render_page(
    theme: &Theme,
    files: &[ThemeFile],
    slot: Slot,
    data: Option<Value>,
    asset_base: &str,
) -> Option<String> {
    let page = files.iter().find(|f| f.path == slot.page_path())?;
    let mut head_tags = String::new();
    for file in files.iter().filter(|f| f.kind == "css") {
        head_tags.push_str(&format!(
            "<link rel=\"stylesheet\" href=\"{asset_base}/{}?v={}\">",
            file.path,
            file.hash8()
        ));
    }
    head_tags.push_str(&format!(
        "<script src=\"{asset_base}/settings.js\"></script>"
    ));
    let mut body_tags = String::new();
    if let Some(block) = page_data_block(theme, slot, data) {
        body_tags.push_str(&block);
    }
    body_tags.push_str(&format!("<script src=\"{SDK_URL}\"></script>"));
    for file in files.iter().filter(|f| f.kind == "js") {
        body_tags.push_str(&format!(
            "<script src=\"{asset_base}/{}?v={}\"></script>",
            file.path,
            file.hash8()
        ));
    }
    let head_at = page.body.find("</head>")?;
    let mut out = String::with_capacity(page.body.len() + head_tags.len() + body_tags.len());
    out.push_str(&page.body[..head_at]);
    out.push_str(&head_tags);
    out.push_str(&page.body[head_at..]);
    let body_at = out.rfind("</body>")?;
    out.insert_str(body_at, &body_tags);
    Some(out)
}

/// The §A.5 embedded page-data block: one JSON script
/// block carrying the slot's primary data in API
/// shapes. Escaped so no catalogue string can break
/// out of the block, and dropped whole above the size
/// cap — a missing block is a normal state (the SDK
/// fetches), never a serving failure.
fn page_data_block(theme: &Theme, slot: Slot, data: Option<Value>) -> Option<String> {
    let data = data?;
    let envelope = json!({
        "slot": slot.key(),
        "theme_id": theme.id,
        "data": data,
    });
    let serialized = escape_json(&envelope.to_string());
    if serialized.len() > PAGE_DATA_CAP_BYTES {
        tracing::warn!(
            theme_id = theme.id,
            slot = slot.key(),
            bytes = serialized.len(),
            "page data block over the cap; embedding nothing"
        );
        return None;
    }
    Some(format!(
        "<script type=\"application/json\" data-kaimoru-page-data>{serialized}</script>"
    ))
}

/// Wraps a rendered themed page as the route's
/// response: HTML, `no-cache` (§5.4 — the page carries
/// the versioned asset references, so it must never be
/// served stale).
fn html_response(body: String) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}

/// Serves the themed home page, or `None` for the
/// compiled home.
pub async fn serve_home(pool: &PgPool) -> Option<Response> {
    let (theme, files) = active_theme_and_files(pool).await?;
    if !files.iter().any(|f| f.path == Slot::Home.page_path()) {
        return None;
    }
    let data = home_data(pool).await;
    render_page(&theme, &files, Slot::Home, data, &asset_base(&theme)).map(html_response)
}

/// Serves the themed search page for the request's
/// actual parameters, or `None` for the compiled page.
pub async fn serve_search(pool: &PgPool, params: &SearchEmbedParams) -> Option<Response> {
    let (theme, files) = active_theme_and_files(pool).await?;
    if !files.iter().any(|f| f.path == Slot::Search.page_path()) {
        return None;
    }
    let data = search_data(pool, params).await;
    render_page(&theme, &files, Slot::Search, data, &asset_base(&theme)).map(html_response)
}

/// Serves the themed product page for a path segment
/// (numeric id or slug), or `None` — including for a
/// product that does not resolve publicly, whose
/// compiled 404 must stand (§A.5).
pub async fn serve_product(pool: &PgPool, session: &Session, raw_id: &str) -> Option<Response> {
    let (theme, files) = active_theme_and_files(pool).await?;
    if !files.iter().any(|f| f.path == Slot::Product.page_path()) {
        return None;
    }
    let product = resolve_public_product(pool, raw_id).await?;
    let data = product_data(pool, session, &product).await;
    render_page(&theme, &files, Slot::Product, data, &asset_base(&theme)).map(html_response)
}

/// Serves the themed cart page, or `None` for the
/// compiled cart. Cart contents are never embedded
/// (§A.5) — the block carries the store info and the
/// recently-viewed rail only.
pub async fn serve_cart(pool: &PgPool, session: &Session) -> Option<Response> {
    let (theme, files) = active_theme_and_files(pool).await?;
    if !files.iter().any(|f| f.path == Slot::Cart.page_path()) {
        return None;
    }
    let data = cart_data(pool, session).await;
    render_page(&theme, &files, Slot::Cart, data, &asset_base(&theme)).map(html_response)
}

/// The live asset URL prefix for a theme.
fn asset_base(theme: &Theme) -> String {
    format!("/theme-assets/{}", theme.id)
}

/// Resolves a product path segment (id or slug) to its
/// public API detail, or `None` when it does not
/// resolve — the exact public surface of
/// `GET /api/v1/products/{id}`, plus the slug the
/// compiled route also accepts.
async fn resolve_public_product(
    pool: &PgPool,
    raw_id: &str,
) -> Option<api_catalog_service::ApiProduct> {
    let id = match raw_id.parse::<i64>() {
        Ok(id) => id,
        Err(_) => match product_service::detail_by_slug(pool, raw_id).await {
            Ok(Some(product)) => product.id,
            Ok(None) => return None,
            Err(e) => {
                tracing::error!("theme product slug lookup failed: {e}");
                return None;
            }
        },
    };
    match api_catalog_service::get_product(pool, id).await {
        Ok(product) => product,
        Err(e) => {
            tracing::error!("theme product lookup failed: {e}");
            None
        }
    }
}

/// The recently-viewed rail as API products (§A.5),
/// resolved from the visitor's session; empty on any
/// failure — a rail must never break a page.
async fn recently_viewed_data(
    pool: &PgPool,
    session: &Session,
    exclude: Option<i64>,
) -> Vec<Value> {
    let products =
        crate::services::recently_viewed_service::rail_products(pool, session, exclude).await;
    match api_catalog_service::assemble_products(pool, &products).await {
        Ok(items) => items
            .iter()
            .map(|p| serde_json::to_value(p).unwrap_or(Value::Null))
            .collect(),
        Err(e) => {
            tracing::error!("recently-viewed assembly failed: {e}");
            Vec::new()
        }
    }
}

/// Home block (§A.5): the store info + the first page
/// of newest products — the grid's default fetch,
/// pre-answered.
async fn home_data(pool: &PgPool) -> Option<Value> {
    let store = api_catalog_service::store_info(pool).await.ok()?;
    let page = api_catalog_service::list_products(pool, 1).await.ok()?;
    Some(json!({
        "store": serde_json::to_value(store).unwrap_or(Value::Null),
        "products": serde_json::to_value(page.products).unwrap_or(Value::Null),
    }))
}

/// Search block (§A.5): the first results page for the
/// request's actual parameters + the categories.
async fn search_data(pool: &PgPool, params: &SearchEmbedParams) -> Option<Value> {
    let parse_i64 =
        |raw: &Option<String>| raw.as_deref().and_then(|v| v.trim().parse::<i64>().ok());
    let search = api_catalog_service::CatalogSearch {
        query: params.q.as_deref().unwrap_or(""),
        category: params
            .category
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty()),
        min_price_yen: parse_i64(&params.min_price_yen),
        max_price_yen: parse_i64(&params.max_price_yen),
        sort: params.sort.as_deref().unwrap_or(""),
        in_stock_only: params.in_stock,
        page: params.page,
    };
    let page = api_catalog_service::search_products(pool, search)
        .await
        .ok()?;
    let categories = api_catalog_service::list_categories(pool).await.ok()?;
    let mut categories = serde_json::to_value(categories)
        .ok()?
        .get("categories")
        .cloned()
        .unwrap_or(Value::Null);
    // Enrich each entry with its tile data (public product
    // count + representative image) for the theme's chips
    // and tiles. Embed-only: the API category list itself
    // keeps its name-only shape.
    if let Ok(tiles) = category_repository::nav_category_tiles(pool).await
        && let Some(entries) = categories.as_array_mut()
    {
        for entry in entries.iter_mut() {
            if let Some(tile) = entry
                .get("name")
                .and_then(|n| n.as_str())
                .and_then(|name| tiles.iter().find(|t| t.name == name))
            {
                entry["product_count"] = json!(tile.product_count);
                entry["image_path"] = json!(tile.image_path);
            }
        }
    }
    Some(json!({
        "products": serde_json::to_value(page.products).unwrap_or(Value::Null),
        "total": page.total,
        "categories": categories,
    }))
}

/// Product block (§A.5): the detail DTO + the resolved
/// recently-viewed list + the member's wishlist state
/// for this product (guests: no wishlist key at all).
async fn product_data(
    pool: &PgPool,
    session: &Session,
    product: &api_catalog_service::ApiProduct,
) -> Option<Value> {
    let mut data = json!({
        "product": serde_json::to_value(product).unwrap_or(Value::Null),
        "recently_viewed": recently_viewed_data(pool, session, Some(product.id)).await,
    });
    // The rating summary's distribution (the aggregate itself
    // already rides the product DTO): the same ten rows the
    // compiled page renders above its review list, so a theme
    // can show the identical summary on its product page.
    if let Ok(page) =
        review_service::review_page(pool, product.id, review_service::Sort::Newest, 1).await
    {
        data["rating_distribution"] = json!(
            page.distribution
                .iter()
                .map(
                    |row| json!({ "label": row.label, "count": row.count, "percent": row.percent })
                )
                .collect::<Vec<_>>()
        );
    }
    if let Some(user) = crate::session::current_user(pool, session).await {
        match favorite_service::favorite_ids(pool, user.id).await {
            Ok(ids) => {
                data["in_wishlist"] = json!(ids.contains(&product.id));
            }
            Err(e) => {
                tracing::error!("theme wishlist state read failed: {e}");
            }
        }
    }
    Some(data)
}

/// Cart block (§A.5): the store info + the
/// recently-viewed list. Never the cart itself.
async fn cart_data(pool: &PgPool, session: &Session) -> Option<Value> {
    let store = api_catalog_service::store_info(pool).await.ok()?;
    // The empty cart's cross-sell (the compiled page's
    // staff-picks rail): embedded here so a theme can show
    // the same おすすめ商品 row; a failed read just omits it.
    let recommended = match product_service::staff_picks(pool).await {
        Ok(products) => {
            let products: Vec<_> = products.into_iter().take(4).collect();
            match api_catalog_service::assemble_products(pool, &products).await {
                Ok(items) => json!(
                    items
                        .iter()
                        .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                        .collect::<Vec<_>>()
                ),
                Err(e) => {
                    tracing::error!("cart staff pick assembly failed: {e}");
                    json!([])
                }
            }
        }
        Err(e) => {
            tracing::error!("cart staff picks failed: {e}");
            json!([])
        }
    };
    Some(json!({
        "store": serde_json::to_value(store).unwrap_or(Value::Null),
        "recently_viewed": recently_viewed_data(pool, session, None).await,
        "recommended": recommended,
    }))
}

/// The active theme's generated settings script, or
/// `None` when the named theme is not the active one
/// (§5.2: the synthetic file exists only for the live
/// theme, under the same no-enumeration rule as every
/// other asset).
pub async fn active_settings_js(pool: &PgPool, theme_id: i64) -> Option<String> {
    let settings = crate::services::shop_settings_service::load(pool).await;
    if settings.active_theme_id != Some(theme_id) {
        return None;
    }
    match theme_repository::find_theme(pool, theme_id).await {
        Ok(Some(theme)) => Some(settings_js(&theme, false)),
        Ok(None) => None,
        Err(e) => {
            tracing::error!("settings.js read failed: {e}");
            None
        }
    }
}

/// Serves one preview page (§5.5): a named theme's slot
/// page — active or draft — with asset URLs under the
/// preview prefix and the theme's *draft* settings.
/// The caller is the admin-gated preview route; this
/// function performs no permission check of its own.
/// Data building mirrors the live slots, with one
/// deliberate difference: an unresolvable product
/// serves the page *without* its data block (the
/// author still sees the layout), where the live route
/// falls back to the compiled 404 instead.
pub async fn preview_page(
    pool: &PgPool,
    session: &Session,
    theme_id: i64,
    slot: Slot,
    search: Option<&SearchEmbedParams>,
    product_raw: Option<&str>,
) -> Option<Response> {
    let theme = match theme_repository::find_theme(pool, theme_id).await {
        Ok(Some(theme)) => theme,
        Ok(None) => return None,
        Err(e) => {
            tracing::error!("preview theme read failed: {e}");
            return None;
        }
    };
    let files = match theme_repository::list_files(pool, theme_id).await {
        Ok(files) => files,
        Err(e) => {
            tracing::error!("preview theme files read failed: {e}");
            return None;
        }
    };
    if !files.iter().any(|f| f.path == slot.page_path()) {
        return None;
    }
    let data = match slot {
        Slot::Home => home_data(pool).await,
        Slot::Search => match search {
            Some(params) => search_data(pool, params).await,
            None => None,
        },
        Slot::Product => match product_raw {
            Some(raw) => match resolve_public_product(pool, raw).await {
                Some(product) => product_data(pool, session, &product).await,
                None => None,
            },
            None => None,
        },
        Slot::Cart => cart_data(pool, session).await,
    };
    let base = format!("/admin/themes/{theme_id}/preview-assets");
    render_page(&theme, &files, slot, data, &base).map(html_response)
}

// ---------------------------------------------------------------------------
// Settings schema (§9.1): parsing, validation, merging
// ---------------------------------------------------------------------------

/// One field of a theme's settings schema, flattened
/// out of its presentation group.
pub struct SchemaField {
    /// The setting id (`[a-z][a-z0-9_]*`).
    pub id: String,
    /// The field type: one of the seven in §9.1.
    pub kind: String,
    /// The operator-facing label.
    pub label: String,
    /// The declared default value.
    pub default: Value,
    /// Select options (select fields only).
    pub options: Vec<String>,
    /// Range bounds (range fields only).
    pub min: i64,
    /// Range upper bound.
    pub max: i64,
    /// Range step.
    pub step: i64,
    /// The group the field was declared in.
    pub group: String,
}

/// Parses and validates a settings schema (§9.1,
/// fail-closed): the groups array, the seven types,
/// id grammar and uniqueness, labels, and a default
/// that matches its type — a colour is `#RRGGBB`, a
/// select default is one of its options, a range
/// default is in bounds and on-step, an image default
/// is empty or an existing uploads path. Any failure
/// is one message naming the setting.
pub fn parse_schema(schema: &Value) -> Result<Vec<SchemaField>, String> {
    if schema.is_null() {
        return Ok(Vec::new());
    }
    let groups = schema
        .as_array()
        .ok_or_else(|| "スキーマはグループの配列でなければなりません".to_string())?;
    let mut fields: Vec<SchemaField> = Vec::new();
    for group in groups {
        let group_name = group
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "スキーマのグループには名前が必要です".to_string())?;
        let settings = group
            .get("settings")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("グループ「{group_name}」には settings 配列が必要です"))?;
        for setting in settings {
            fields.push(parse_schema_field(setting, group_name, &fields)?);
        }
    }
    Ok(fields)
}

/// Parses one schema field against §9.1's rules.
fn parse_schema_field(
    setting: &Value,
    group_name: &str,
    existing: &[SchemaField],
) -> Result<SchemaField, String> {
    let kind = setting
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| "設定には type が必要です".to_string())?;
    if !matches!(
        kind,
        "color" | "text" | "textarea" | "image" | "select" | "checkbox" | "range"
    ) {
        return Err(format!("未対応の設定タイプです: {kind}"));
    }
    let id = setting
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "設定には id が必要です".to_string())?;
    if !valid_setting_id(id) {
        return Err(format!(
            "設定 id は [a-z][a-z0-9_]* でなければなりません: {id}"
        ));
    }
    if existing.iter().any(|f| f.id == id) {
        return Err(format!("設定 id が重複しています: {id}"));
    }
    let label = setting
        .get("label")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("設定「{id}」にはラベルが必要です"))?;
    let default = setting.get("default").cloned().unwrap_or(Value::Null);
    let mut field = SchemaField {
        id: id.to_string(),
        kind: kind.to_string(),
        label: label.to_string(),
        default: default.clone(),
        options: Vec::new(),
        min: 0,
        max: 0,
        step: 1,
        group: group_name.to_string(),
    };
    match kind {
        "color" => {
            let v = default.as_str().unwrap_or("");
            if !is_hex_color(v) {
                return Err(format!(
                    "設定「{id}」の初期値は #RRGGBB でなければなりません"
                ));
            }
        }
        "text" => {
            let v = default
                .as_str()
                .ok_or_else(|| format!("設定「{id}」の初期値は文字列でなければなりません"))?;
            if v.chars().count() > 200 {
                return Err(format!("設定「{id}」の初期値は200文字までです"));
            }
        }
        "textarea" => {
            let v = default
                .as_str()
                .ok_or_else(|| format!("設定「{id}」の初期値は文字列でなければなりません"))?;
            if v.chars().count() > 2_000 {
                return Err(format!("設定「{id}」の初期値は2000文字までです"));
            }
        }
        "image" => {
            let v = default
                .as_str()
                .ok_or_else(|| format!("設定「{id}」の初期値は文字列でなければなりません"))?;
            if !v.is_empty() && !upload_exists(v) {
                return Err(format!(
                    "設定「{id}」の初期値は、既存のアップロード画像のパスでなければなりません"
                ));
            }
        }
        "select" => {
            let options: Vec<String> = setting
                .get("options")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|o| o.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            if options.is_empty() {
                return Err(format!("設定「{id}」には options が必要です"));
            }
            if let Some(d) = default.as_str()
                && !options.iter().any(|o| o == d)
            {
                return Err(format!(
                    "設定「{id}」の初期値は options のいずれかでなければなりません"
                ));
            }
            field.options = options;
        }
        "checkbox" => {
            if !default.is_boolean() {
                return Err(format!("設定「{id}」の初期値は真偽値でなければなりません"));
            }
        }
        "range" => {
            let min = setting.get("min").and_then(Value::as_i64);
            let max = setting.get("max").and_then(Value::as_i64);
            let step = setting.get("step").and_then(Value::as_i64).unwrap_or(1);
            let (Some(min), Some(max)) = (min, max) else {
                return Err(format!("設定「{id}」には min と max が必要です"));
            };
            if min >= max || step < 1 {
                return Err(format!("設定「{id}」の min/max/step が正しくありません"));
            }
            let d = default
                .as_i64()
                .ok_or_else(|| format!("設定「{id}」の初期値は整数でなければなりません"))?;
            if d < min || d > max || (d - min) % step != 0 {
                return Err(format!(
                    "設定「{id}」の初期値は範囲内かつ step 刻みでなければなりません"
                ));
            }
            field.min = min;
            field.max = max;
            field.step = step;
        }
        _ => unreachable!("kind was allowlisted above"),
    }
    Ok(field)
}

/// Whether a setting id matches `[a-z][a-z0-9_]*`.
fn valid_setting_id(id: &str) -> bool {
    let mut chars = id.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Whether a string is a `#RRGGBB` colour.
pub fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Whether an image setting value names an existing
/// uploads file: the uploads prefix, a flat filename,
/// and the file present under the static dir. Empty
/// (unset) is the caller's concern, not this check's.
fn upload_exists(path: &str) -> bool {
    let Some(name) = path.strip_prefix(crate::util::image_paths::UPLOADS_PREFIX) else {
        return false;
    };
    if name.is_empty() || name.contains('/') || name.contains("..") {
        return false;
    }
    crate::routes::static_dir()
        .join("images/uploads")
        .join(name)
        .is_file()
}

/// The uploaded image paths an image setting can pick
/// (§9.1's picker over existing uploads): the uploads
/// directory's image files as public paths, newest first,
/// capped — the picker never invents a path. Newest first
/// matters: a name-sorted cap silently drops the files an
/// operator just uploaded (their names sort late) once the
/// directory outgrows the cap, which is exactly when the
/// picker is used.
pub fn upload_image_paths() -> Vec<String> {
    let dir = crate::routes::static_dir().join("images/uploads");
    let mut files: Vec<(String, std::time::SystemTime)> = std::fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let name = e.file_name().into_string().ok()?;
                    let lower = name.to_lowercase();
                    let image = [".jpg", ".jpeg", ".png", ".gif", ".webp", ".svg"]
                        .iter()
                        .any(|ext| lower.ends_with(ext))
                        && !lower.contains("_thumb.")
                        && !lower.contains("_medium.");
                    if !image {
                        return None;
                    }
                    let modified = e
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::UNIX_EPOCH);
                    Some((name, modified))
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    files.truncate(200);
    files
        .iter()
        .map(|(name, _)| format!("{}{name}", crate::util::image_paths::UPLOADS_PREFIX))
        .collect()
}

/// Validates one stored value against its field
/// (§9.1's value shapes): the customizer's saves and
/// the settings merge both gate on this, so a value
/// the schema would refuse can never reach a visitor.
pub fn validate_setting_value(field: &SchemaField, value: &Value) -> Result<(), String> {
    match field.kind.as_str() {
        "color" => {
            if value.as_str().is_some_and(is_hex_color) {
                Ok(())
            } else {
                Err(format!("「{}」は #RRGGBB で入力してください", field.label))
            }
        }
        "text" => match value.as_str() {
            Some(v) if v.chars().count() <= 200 => Ok(()),
            _ => Err(format!("「{}」は200文字までの文字列です", field.label)),
        },
        "textarea" => match value.as_str() {
            Some(v) if v.chars().count() <= 2_000 => Ok(()),
            _ => Err(format!("「{}」は2000文字までの文字列です", field.label)),
        },
        "image" => match value.as_str() {
            Some(v) if v.is_empty() || upload_exists(v) => Ok(()),
            _ => Err(format!(
                "「{}」は既存のアップロード画像を選んでください",
                field.label
            )),
        },
        "select" => match value.as_str() {
            Some(v) if field.options.iter().any(|o| o == v) => Ok(()),
            _ => Err(format!("「{}」の選択肢が正しくありません", field.label)),
        },
        "checkbox" => {
            if value.is_boolean() {
                Ok(())
            } else {
                Err(format!("「{}」は真偽値です", field.label))
            }
        }
        "range" => match value.as_i64() {
            Some(v) if v >= field.min && v <= field.max && (v - field.min) % field.step == 0 => {
                Ok(())
            }
            _ => Err(format!(
                "「{}」は {} から {} の範囲で入力してください",
                field.label, field.min, field.max
            )),
        },
        _ => Err(format!("未対応の設定タイプです: {}", field.kind)),
    }
}

/// Merges stored settings over the schema defaults
/// (§9.1 consumption): the browser always sees a
/// complete value set — every schema id present, its
/// default underneath, and a stored value only when it
/// validates against its field (a stale or hostile
/// stored value degrades to the default, never to the
/// page). Stored keys the schema no longer declares
/// are dropped.
pub fn merged_settings(schema_json: &str, stored_json: &str) -> Value {
    let schema_value = parse_json(schema_json);
    let fields = parse_schema(&schema_value).unwrap_or_default();
    let stored = parse_json(stored_json);
    let mut out = serde_json::Map::new();
    for field in &fields {
        let mut value = field.default.clone();
        if value.is_null() {
            value = match field.kind.as_str() {
                "checkbox" => json!(false),
                "range" => json!(field.min),
                "select" => json!(field.options.first().cloned().unwrap_or_default()),
                _ => json!(""),
            };
        }
        if let Some(candidate) = stored.get(&field.id)
            && validate_setting_value(field, candidate).is_ok()
        {
            value = candidate.clone();
        }
        out.insert(field.id.clone(), value);
    }
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_classify_by_the_grammar() {
        assert_eq!(classify_path("pages/home.html"), Ok("page"));
        assert_eq!(classify_path("pages/cart.html"), Ok("page"));
        assert_eq!(classify_path("assets/theme.css"), Ok("css"));
        assert_eq!(classify_path("assets/theme-2_main.js"), Ok("js"));
        assert_eq!(classify_path("settings_schema.json"), Ok("json"));
    }

    #[test]
    fn paths_outside_the_grammar_are_refused() {
        for path in [
            "pages/checkout.html",
            "pages/home.htm",
            "../secret.css",
            "/assets/theme.css",
            "assets/Theme.css",
            "assets/theme.png",
            "assets/.css",
            "assets/-theme.js",
            "snippets/header.html",
            "settings.json",
        ] {
            assert!(classify_path(path).is_err(), "{path} must be refused");
        }
    }

    #[test]
    fn page_bodies_need_the_injection_points() {
        let good = "<html><head></head><body></body></html>";
        assert!(validate_body("page", good).is_ok());
        let no_head_close = "<html><head><body></body></html>";
        assert!(validate_body("page", no_head_close).is_err());
        let no_body_close = "<html><head></head><body></html>";
        assert!(validate_body("page", no_body_close).is_err());
    }

    #[test]
    fn bodies_respect_the_caps() {
        let big = "x".repeat(MAX_FILE_CHARS + 1);
        assert!(validate_body("css", &big).is_err());
        let big_schema = "x".repeat(MAX_SCHEMA_CHARS + 1);
        assert!(validate_body("json", &big_schema).is_err());
    }

    #[test]
    fn schema_bodies_must_be_json() {
        assert!(validate_body("json", "{\"fields\":[]}").is_ok());
        assert!(validate_body("json", "not json").is_err());
    }

    #[test]
    fn escaping_neutralises_script_breakout() {
        let escaped = escape_json("{\"</script><script>alert(1)</script>\":\"a&b\"}");
        assert!(!escaped.contains("</script>"));
        assert!(escaped.contains("\\u003c/script\\u003e"));
        assert!(escaped.contains("a\\u0026b"));
        // The escaped form still parses back to the same value.
        let parsed: Value = serde_json::from_str(&escaped).expect("escaped JSON parses");
        assert_eq!(parsed["</script><script>alert(1)</script>"], json!("a&b"));
    }

    #[test]
    fn render_injects_in_the_specified_order() {
        let theme = Theme {
            id: 7,
            name: "T".to_string(),
            settings_schema: "null".to_string(),
            settings_values: "{}".to_string(),
            published_settings_values: "{}".to_string(),
            created_by: 1,
            updated_by: 1,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        let file = |path: &str, kind: &str, body: &str| ThemeFile {
            id: 1,
            theme_id: 7,
            path: path.to_string(),
            kind: kind.to_string(),
            body: body.to_string(),
            content_hash: content_hash(body),
            updated_by: 1,
            updated_at: chrono::Utc::now(),
        };
        let files = vec![
            file("assets/a.css", "css", "x"),
            file("assets/b.js", "js", "y"),
            file(
                "pages/home.html",
                "page",
                "<html><head></head><body>hi</body></html>",
            ),
        ];
        let out = render_page(
            &theme,
            &files,
            Slot::Home,
            Some(json!({ "products": [] })),
            "/theme-assets/7",
        )
        .expect("renders");
        let css_at = out.find("/theme-assets/7/assets/a.css?v=").unwrap();
        let settings_at = out.find("/theme-assets/7/settings.js").unwrap();
        let head_close = out.find("</head>").unwrap();
        assert!(css_at < head_close && settings_at < head_close);
        let data_at = out.find("data-kaimoru-page-data").unwrap();
        let sdk_at = out.find(SDK_URL).unwrap();
        let js_at = out.find("/theme-assets/7/assets/b.js?v=").unwrap();
        let body_close = out.rfind("</body>").unwrap();
        assert!(data_at < sdk_at && sdk_at < js_at && js_at < body_close);
    }

    #[test]
    fn schema_validation_refuses_bad_defaults() {
        let bad_color = json!([{ "name": "g", "settings": [
            { "type": "color", "id": "accent", "label": "色", "default": "red" }
        ] }]);
        assert!(parse_schema(&bad_color).is_err());
        let bad_select = json!([{ "name": "g", "settings": [
            { "type": "select", "id": "layout", "label": "配置", "options": ["a"], "default": "b" }
        ] }]);
        assert!(parse_schema(&bad_select).is_err());
        let off_step = json!([{ "name": "g", "settings": [
            { "type": "range", "id": "n", "label": "数", "min": 0, "max": 10, "step": 2, "default": 3 }
        ] }]);
        assert!(parse_schema(&off_step).is_err());
        let unknown = json!([{ "name": "g", "settings": [
            { "type": "number", "id": "n", "label": "数", "default": 3 }
        ] }]);
        assert!(parse_schema(&unknown).is_err());
        let dup = json!([{ "name": "g", "settings": [
            { "type": "text", "id": "x", "label": "a", "default": "" },
            { "type": "text", "id": "x", "label": "b", "default": "" }
        ] }]);
        assert!(parse_schema(&dup).is_err());
    }

    #[test]
    fn merged_settings_fill_defaults_and_drop_unknowns() {
        let schema = r##"[{ "name": "g", "settings": [
            { "type": "color", "id": "accent", "label": "色", "default": "#112233" },
            { "type": "checkbox", "id": "show", "label": "表示", "default": true }
        ] }]"##;
        let merged = merged_settings(schema, r##"{"accent": "#445566", "gone": 1}"##);
        assert_eq!(merged["accent"], json!("#445566"));
        assert_eq!(merged["show"], json!(true));
        assert!(merged.get("gone").is_none());
        // A stored value that fails its field degrades to the default.
        let merged = merged_settings(schema, r##"{"accent": "not-a-color"}"##);
        assert_eq!(merged["accent"], json!("#112233"));
    }

    #[test]
    fn render_without_the_page_file_is_none() {
        let theme = Theme {
            id: 7,
            name: "T".to_string(),
            settings_schema: "null".to_string(),
            settings_values: "{}".to_string(),
            published_settings_values: "{}".to_string(),
            created_by: 1,
            updated_by: 1,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        assert!(render_page(&theme, &[], Slot::Cart, None, "/theme-assets/7").is_none());
    }
}

//! Theme repository (internal themes design record §6): the themes,
//! theme_files and theme_revisions tables. Reads are
//! plain queries; every write runs inside the caller's
//! transaction, because a theme save is snapshot + write
//! + prune as one atomic unit (the content-pages shape).

use sqlx::PgPool;

use crate::error::AppError;
use crate::models::theme::{Theme, ThemeFile, ThemeRevision};

/// How many whole-theme revisions are kept per theme
/// (the content-pages `REVISION_CAP` precedent, §6.3).
pub const REVISION_CAP: i64 = 50;

/// The theme column set, bound once so reads and the
/// model can never disagree about the shape.
const THEME_COLUMNS: &str = "id, name, settings_schema, settings_values, \
    published_settings_values, created_by, updated_by, created_at, updated_at";

/// The file column set.
const FILE_COLUMNS: &str = "id, theme_id, path, kind, body, content_hash, updated_by, updated_at";

/// Returns one theme by id.
pub async fn find_theme(pool: &PgPool, theme_id: i64) -> Result<Option<Theme>, AppError> {
    sqlx::query_as::<_, Theme>(&format!("SELECT {THEME_COLUMNS} FROM themes WHERE id = $1"))
        .bind(theme_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::db("find theme", e))
}

/// Returns every theme, newest first: the library list.
pub async fn list_themes(pool: &PgPool) -> Result<Vec<Theme>, AppError> {
    sqlx::query_as::<_, Theme>(&format!(
        "SELECT {THEME_COLUMNS} FROM themes ORDER BY id DESC"
    ))
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("list themes", e))
}

/// Inserts a theme with an empty file set and returns its
/// id. The caller validates the name first.
pub async fn insert_theme(pool: &PgPool, name: &str, admin_id: i64) -> Result<i64, AppError> {
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO themes (name, created_by, updated_by) VALUES ($1, $2, $2) RETURNING id",
    )
    .bind(name)
    .bind(admin_id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::db("insert theme", e))
}

/// Deletes a theme; its files and revisions cascade, and
/// a live pointer at it clears itself (ON DELETE SET
/// NULL). The service refuses the active theme before
/// this is ever called — the FK is a backstop (§6.5).
pub async fn delete_theme(pool: &PgPool, theme_id: i64) -> Result<(), AppError> {
    sqlx::query("DELETE FROM themes WHERE id = $1")
        .bind(theme_id)
        .execute(pool)
        .await
        .map_err(|e| AppError::db("delete theme", e))?;
    Ok(())
}

/// Returns a theme's files in path order: the order the
/// serving injection and the editor both present them.
pub async fn list_files(pool: &PgPool, theme_id: i64) -> Result<Vec<ThemeFile>, AppError> {
    sqlx::query_as::<_, ThemeFile>(&format!(
        "SELECT {FILE_COLUMNS} FROM theme_files WHERE theme_id = $1 ORDER BY path"
    ))
    .bind(theme_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("list theme files", e))
}

/// Returns one file of a theme by its virtual path.
pub async fn find_file(
    pool: &PgPool,
    theme_id: i64,
    path: &str,
) -> Result<Option<ThemeFile>, AppError> {
    sqlx::query_as::<_, ThemeFile>(&format!(
        "SELECT {FILE_COLUMNS} FROM theme_files WHERE theme_id = $1 AND path = $2"
    ))
    .bind(theme_id)
    .bind(path)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::db("find theme file", e))
}

/// Inserts one whole-theme revision snapshot inside the
/// caller's transaction (§6.3): taken *before* the save
/// it guards, so the snapshot always holds the state the
/// save replaces.
pub async fn insert_revision(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    snapshot: &str,
    note: &str,
    edited_by: i64,
) -> Result<i64, AppError> {
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO theme_revisions (theme_id, snapshot, note, edited_by) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(theme_id)
    .bind(snapshot)
    .bind(note)
    .bind(edited_by)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| AppError::db("insert theme revision", e))
}

/// Prunes a theme's revisions to the newest
/// [`REVISION_CAP`] inside the caller's transaction.
pub async fn prune_revisions(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
) -> Result<(), AppError> {
    sqlx::query(
        "DELETE FROM theme_revisions \
         WHERE theme_id = $1 AND id NOT IN \
               (SELECT id FROM theme_revisions WHERE theme_id = $1 ORDER BY id DESC LIMIT $2)",
    )
    .bind(theme_id)
    .bind(REVISION_CAP)
    .execute(&mut **tx)
    .await
    .map_err(|e| AppError::db("prune theme revisions", e))?;
    Ok(())
}

/// Returns a theme's revisions, newest first.
pub async fn list_revisions(pool: &PgPool, theme_id: i64) -> Result<Vec<ThemeRevision>, AppError> {
    sqlx::query_as::<_, ThemeRevision>(
        "SELECT id, theme_id, snapshot, note, edited_by, created_at \
         FROM theme_revisions WHERE theme_id = $1 ORDER BY id DESC",
    )
    .bind(theme_id)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("list theme revisions", e))
}

/// Returns one revision of a theme by id.
pub async fn find_revision(
    pool: &PgPool,
    theme_id: i64,
    revision_id: i64,
) -> Result<Option<ThemeRevision>, AppError> {
    sqlx::query_as::<_, ThemeRevision>(
        "SELECT id, theme_id, snapshot, note, edited_by, created_at \
         FROM theme_revisions WHERE theme_id = $1 AND id = $2",
    )
    .bind(theme_id)
    .bind(revision_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::db("find theme revision", e))
}

/// Upserts one file inside the caller's transaction and
/// stamps the theme's `updated_by`/`updated_at`.
pub async fn upsert_file(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    path: &str,
    kind: &str,
    body: &str,
    content_hash: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO theme_files (theme_id, path, kind, body, content_hash, updated_by) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (theme_id, path) DO UPDATE SET \
           kind = EXCLUDED.kind, body = EXCLUDED.body, \
           content_hash = EXCLUDED.content_hash, updated_by = EXCLUDED.updated_by, \
           updated_at = now()",
    )
    .bind(theme_id)
    .bind(path)
    .bind(kind)
    .bind(body)
    .bind(content_hash)
    .bind(admin_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| AppError::db("upsert theme file", e))?;
    touch_theme(tx, theme_id, admin_id).await
}

/// Deletes one file inside the caller's transaction.
pub async fn delete_file(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    path: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM theme_files WHERE theme_id = $1 AND path = $2")
        .bind(theme_id)
        .bind(path)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::db("delete theme file", e))?;
    touch_theme(tx, theme_id, admin_id).await
}

/// Replaces a theme's settings schema inside the caller's
/// transaction (the schema also lives as the
/// `settings_schema.json` file row; the column is the
/// read copy the customizer and descriptor consume).
pub async fn update_schema(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    schema_json: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    sqlx::query("UPDATE themes SET settings_schema = $2 WHERE id = $1")
        .bind(theme_id)
        .bind(schema_json)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::db("update theme schema", e))?;
    touch_theme(tx, theme_id, admin_id).await
}

/// Replaces a theme's draft customizer values inside the
/// caller's transaction.
pub async fn update_settings_values(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    values_json: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    sqlx::query("UPDATE themes SET settings_values = $2 WHERE id = $1")
        .bind(theme_id)
        .bind(values_json)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::db("update theme settings values", e))?;
    touch_theme(tx, theme_id, admin_id).await
}

/// Publishes a theme's draft values inside the caller's
/// transaction: the published column takes the draft
/// column's content (§9.4), atomically with the audit
/// row the service writes beside it.
pub async fn publish_settings(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    admin_id: i64,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE themes SET published_settings_values = settings_values, \
         updated_by = $2, updated_at = now() WHERE id = $1",
    )
    .bind(theme_id)
    .bind(admin_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| AppError::db("publish theme settings", e))?;
    Ok(())
}

/// Renames a theme inside the caller's transaction.
pub async fn rename_theme(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    name: &str,
    admin_id: i64,
) -> Result<(), AppError> {
    sqlx::query("UPDATE themes SET name = $2 WHERE id = $1")
        .bind(theme_id)
        .bind(name)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::db("rename theme", e))?;
    touch_theme(tx, theme_id, admin_id).await
}

/// Stamps a theme's `updated_by`/`updated_at` inside the
/// caller's transaction: every write path ends here, so
/// the library list's "last edited" is always honest.
async fn touch_theme(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    theme_id: i64,
    admin_id: i64,
) -> Result<(), AppError> {
    sqlx::query("UPDATE themes SET updated_by = $2, updated_at = now() WHERE id = $1")
        .bind(theme_id)
        .bind(admin_id)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::db("touch theme", e))?;
    Ok(())
}

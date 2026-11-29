//! Page template repository: `page_templates`
//! (CMS_SPEC §10).

use sqlx::PgPool;

use crate::error::AppError;
use crate::models::PageTemplate;

/// The template column set, bound once so every read
/// agrees about the shape.
const TEMPLATE_COLUMNS: &str = "id, name, blocks, created_by, created_at, updated_at";

/// Returns every template, in creation order (the admin
/// list and the page form's template select share it).
pub async fn list_all(pool: &PgPool) -> Result<Vec<PageTemplate>, AppError> {
    sqlx::query_as::<_, PageTemplate>(&format!(
        "SELECT {TEMPLATE_COLUMNS} FROM page_templates ORDER BY id"
    ))
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("list page templates", e))
}

/// Counts the templates (the pages hub's card).
pub async fn count_all(pool: &PgPool) -> Result<i64, AppError> {
    sqlx::query_scalar("SELECT COUNT(*) FROM page_templates")
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::db("count page templates", e))
}

/// Returns one template by ID, or `None`.
pub async fn find_by_id(pool: &PgPool, id: i64) -> Result<Option<PageTemplate>, AppError> {
    sqlx::query_as::<_, PageTemplate>(&format!(
        "SELECT {TEMPLATE_COLUMNS} FROM page_templates WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::db("find page template", e))
}

/// How many pages currently render through a template:
/// the delete guard's measure — a template in use is
/// never deleted from under its pages.
pub async fn count_usage(pool: &PgPool, template_id: i64) -> Result<i64, AppError> {
    sqlx::query_scalar("SELECT COUNT(*) FROM content_pages WHERE template_id = $1")
        .bind(template_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::db("count page template usage", e))
}

/// Inserts a template inside the caller's transaction
/// and returns its new ID.
pub async fn insert(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    name: &str,
    blocks: &str,
    admin_id: i64,
) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO page_templates (name, blocks, created_by) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(blocks)
    .bind(admin_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| AppError::db("insert page template", e))?;
    Ok(row.0)
}

/// Stores a template's name and blocks inside the
/// caller's transaction, stamping `updated_at`.
pub async fn update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: i64,
    name: &str,
    blocks: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE page_templates SET name = $1, blocks = $2, updated_at = now() WHERE id = $3",
    )
    .bind(name)
    .bind(blocks)
    .bind(id)
    .execute(&mut **tx)
    .await
    .map_err(|e| AppError::db("update page template", e))?;
    Ok(())
}

/// Deletes a template inside the caller's transaction.
/// The service refuses while any page uses it, so this
/// never orphans an assignment.
pub async fn delete(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: i64,
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM page_templates WHERE id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::db("delete page template", e))?;
    Ok(())
}

/// Returns the template's current `updated_at` with the
/// row locked: the edit form's staleness guard compares
/// its form ticket's stamp against this value inside the
/// update transaction.
pub async fn updated_at_for_update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: i64,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, AppError> {
    let value = sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
        "SELECT updated_at FROM page_templates WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(value)
}

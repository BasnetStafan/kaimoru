//! Admin page template rules (CMS_SPEC §10).
//!
//! A template is a named, reusable block list. Pages
//! assign one by ID and the storefront renders the
//! template's blocks in place of the page's own — a live
//! reference, so one template edit lands on every
//! assigned page at once. The rules here mirror the
//! content pages': the name is required and capped, the
//! blocks parse and validate whole into the canonical
//! storage form, every write is audited, and a template
//! that pages still use cannot be deleted — the refusal
//! names the usage count, so no page is ever silently
//! orphaned back to its own blocks.

use sqlx::PgPool;

use crate::error::AppError;
use crate::models::PageTemplate;
use crate::repositories::page_template_repository;
use crate::services::admin::audit_service;
use crate::validation::FieldError;

/// Template name limit, in characters (the page title's
/// cap: a name is a heading-sized label).
const NAME_MAX_CHARS: usize = 80;

/// The raw template form as submitted.
#[derive(Clone, Default)]
pub struct TemplateInput {
    /// Name as typed.
    pub name: String,
    /// Builder blocks as submitted: the editor's JSON
    /// (CMS_SPEC §10); empty means no blocks.
    pub blocks: String,
}

impl From<&PageTemplate> for TemplateInput {
    /// The editor's initial values: the stored template,
    /// verbatim.
    fn from(template: &PageTemplate) -> Self {
        Self {
            name: template.name.clone(),
            blocks: template.blocks.clone(),
        }
    }
}

/// A template form that passed validation, ready to store.
#[derive(Debug)]
pub struct ValidatedTemplate {
    /// Trimmed name.
    pub name: String,
    /// Builder blocks in canonical storage form.
    pub blocks: String,
}

/// Validates the template form, reporting every failing
/// field at once (the content pages' discipline).
pub fn validate_template(input: &TemplateInput) -> Result<ValidatedTemplate, Vec<FieldError>> {
    let mut errors = Vec::new();
    let name = input.name.trim().to_string();
    if name.is_empty() {
        errors.push(FieldError::new(
            "name",
            "テンプレート名を入力してください。",
        ));
    } else if name.chars().count() > NAME_MAX_CHARS {
        errors.push(FieldError::new(
            "name",
            &format!("テンプレート名は{NAME_MAX_CHARS}文字以内で入力してください。"),
        ));
    }
    let mut blocks = "[]".to_string();
    match crate::models::page_block::parse_blocks(&input.blocks) {
        Ok(list) => match crate::models::page_block::validate_blocks(&list) {
            Ok(normalised) => {
                blocks = crate::models::page_block::to_storage(&normalised);
            }
            Err(message) => errors.push(FieldError::new("blocks", &message)),
        },
        Err(message) => errors.push(FieldError::new("blocks", &message)),
    }
    if errors.is_empty() {
        Ok(ValidatedTemplate { name, blocks })
    } else {
        Err(errors)
    }
}

/// A template plus how many pages render through it,
/// for the admin list.
pub struct TemplateSummary {
    /// The template row.
    pub template: PageTemplate,
    /// Pages currently assigned to it.
    pub usage_count: i64,
}

/// Returns every template with its usage count (the
/// admin list).
pub async fn list_templates(pool: &PgPool) -> Result<Vec<TemplateSummary>, AppError> {
    let templates = page_template_repository::list_all(pool).await?;
    let mut out = Vec::with_capacity(templates.len());
    for template in templates {
        let usage_count = page_template_repository::count_usage(pool, template.id).await?;
        out.push(TemplateSummary {
            template,
            usage_count,
        });
    }
    Ok(out)
}

/// Returns the plain template list (the page form's
/// select and the hub count ride the repository too).
pub async fn list_all(pool: &PgPool) -> Result<Vec<PageTemplate>, AppError> {
    page_template_repository::list_all(pool).await
}

/// Counts the templates (the pages hub's row).
pub async fn count_templates(pool: &PgPool) -> Result<i64, AppError> {
    page_template_repository::count_all(pool).await
}

/// Returns one template for the editor, or `NotFound`.
pub async fn get_template(pool: &PgPool, id: i64) -> Result<PageTemplate, AppError> {
    page_template_repository::find_by_id(pool, id)
        .await?
        .ok_or(AppError::NotFound)
}

/// Whether a template ID names an existing template:
/// the page save's assignment check.
pub async fn template_exists(pool: &PgPool, id: i64) -> Result<bool, AppError> {
    Ok(page_template_repository::find_by_id(pool, id)
        .await?
        .is_some())
}

/// Creates a template and audits it in the same
/// transaction.
pub async fn create_template(
    pool: &PgPool,
    admin_id: i64,
    template: &ValidatedTemplate,
) -> Result<i64, AppError> {
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    let id = page_template_repository::insert(&mut tx, &template.name, &template.blocks, admin_id)
        .await?;
    audit_service::record(
        &mut tx,
        admin_id,
        "content.template.create",
        "page_template",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    tracing::info!(
        admin_id,
        template_id = id,
        "content.template.create: template created"
    );
    Ok(id)
}

/// Saves a template under the form-ticket staleness
/// guard; a submit that changes nothing writes nothing.
/// Every assigned page picks the change up on its next
/// render — that is the live reference working as meant.
pub async fn update_template(
    pool: &PgPool,
    admin_id: i64,
    id: i64,
    template: &ValidatedTemplate,
    expected: i64,
) -> Result<(), AppError> {
    let current = get_template(pool, id).await?;
    if current.name == template.name && current.blocks == template.blocks {
        return Ok(());
    }
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    let stamp = page_template_repository::updated_at_for_update(&mut tx, id).await?;
    crate::services::form_ticket_service::ensure_fresh(stamp, expected)?;
    page_template_repository::update(&mut tx, id, &template.name, &template.blocks).await?;
    audit_service::record(
        &mut tx,
        admin_id,
        "content.template.update",
        "page_template",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    tracing::info!(
        admin_id,
        template_id = id,
        "content.template.update: template saved"
    );
    Ok(())
}

/// Deletes a template and audits it in the same
/// transaction. A template still assigned to pages is
/// refused with its usage count — unassign first, so a
/// page never falls back to its own blocks by surprise.
pub async fn delete_template(pool: &PgPool, admin_id: i64, id: i64) -> Result<(), AppError> {
    let _template = get_template(pool, id).await?;
    let usage = page_template_repository::count_usage(pool, id).await?;
    if usage > 0 {
        return Err(AppError::Conflict(format!(
            "このテンプレートは{usage}件のページで使用中のため削除できません。先に各ページでテンプレートを解除してください。"
        )));
    }
    let mut tx = pool.begin().await.map_err(|e| AppError::db("begin", e))?;
    page_template_repository::delete(&mut tx, id).await?;
    audit_service::record(
        &mut tx,
        admin_id,
        "content.template.delete",
        "page_template",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|e| AppError::db("commit", e))?;
    tracing::info!(
        admin_id,
        template_id = id,
        "content.template.delete: template deleted"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_requires_a_name_and_canonicalises_blocks() {
        let errors = validate_template(&TemplateInput {
            name: "  ".to_string(),
            blocks: "[]".to_string(),
        })
        .expect_err("a blank name must refuse");
        assert!(errors.iter().any(|e| e.field == "name"));
        let ok = validate_template(&TemplateInput {
            name: " キャンペーン ".to_string(),
            blocks: "[]".to_string(),
        })
        .expect("valid template");
        assert_eq!(ok.name, "キャンペーン");
        assert_eq!(ok.blocks, "[]");
    }

    #[test]
    fn validate_refuses_a_group_inside_a_group() {
        let errors = validate_template(&TemplateInput {
            name: "x".to_string(),
            blocks: "[{\"type\":\"group\",\"children\":[{\"type\":\"group\",\"children\":[]}]}]"
                .to_string(),
        })
        .expect_err("nested groups must refuse");
        assert!(errors.iter().any(|e| e.field == "blocks"));
    }
}

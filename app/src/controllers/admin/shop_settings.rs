//! Shop settings.
//!
//! The operator's page for the shop's own words: name, contact,
//! footer and SEO defaults (CMS spec C-1). The rules live in
//! `crate::services::admin::shop_settings_service` — lengths,
//! the email and URL shapes, and the audited write. Money and
//! security configuration are not on this page at all.
//!
//! Success answers with a redirect back to this page (the admin
//! surface's Post/Redirect/Get pattern). A settings save rotates
//! no CSRF token: the middleware rotates only when the session's
//! principal or credential fingerprint moves, and a shop
//! settings save moves neither.

use axum::{
    Form, Router,
    extract::State,
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use serde::Deserialize;
use sqlx::PgPool;
use tower_sessions::Session;

use super::{db_error, layout_for, render, set_flash};
use crate::services::admin::shop_settings_service::{
    self, PointsSettingsInput, RankSettingsInput, ShippingSettingsInput, ShopSettingsInput,
    ThemeSettingsInput,
};
use crate::session::CurrentAdmin;
use crate::validation::field_error;
use crate::views::admin::shop_settings::{HomepageOption, ShopSettingsView, ThemeSettingsView};

/// Routes for the shop settings surface: the words form and
/// the shipping/delivery form are separate posts on the same
/// page, each with its own save and completion message.
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/admin/settings/shop", get(page).post(update))
        .route(
            "/admin/settings/shop/shipping",
            axum::routing::post(update_shipping),
        )
        .route(
            "/admin/settings/shop/points",
            axum::routing::post(update_points),
        )
        .route(
            "/admin/settings/shop/ranks",
            axum::routing::post(update_ranks),
        )
        .route("/admin/settings/theme", get(theme_page).post(update_theme))
}

/// The shop settings form body: every field a string, exactly
/// as typed — trimming and validation live in the service.
#[derive(Deserialize)]
pub struct ShopSettingsForm {
    /// Shop name.
    shop_name: String,
    /// Tagline.
    tagline: String,
    /// Shop description.
    shop_description: String,
    /// Contact email.
    contact_email: String,
    /// Contact URL.
    contact_url: String,
    /// Support note.
    support_note: String,
    /// Footer note.
    footer_note: String,
    /// Copyright holder.
    copyright_holder: String,
    /// Top page title override.
    top_title: String,
    /// Default meta description.
    default_meta_description: String,
    /// Mail signature text. Optional in the form: a
    /// client that does not send the field leaves the
    /// stored signature untouched.
    mail_signature: Option<String>,
    /// Qualified-invoice registration number; a client
    /// that omits the field submits the default empty value,
    /// which the caller resolves like the signature.
    invoice_registration_number: Option<String>,
    /// Maintenance toggle: the checkbox posts `on`
    /// when ticked and nothing when not.
    maintenance_mode: Option<String>,
    /// The maintenance page's message.
    maintenance_message: Option<String>,
    /// Homepage assignment: the chosen page's ID, empty
    /// for the default homepage. An older form without
    /// the field submits nothing, which the caller
    /// resolves to the stored assignment (the signature
    /// rule: a missing field never clears a setting).
    homepage_page_id: Option<String>,
    /// The one-time form ticket minted when this page was
    /// rendered (see `form_ticket_service`); empty when a
    /// client posts without rendering the page, which the
    /// save treats as stale.
    #[serde(default)]
    form_ticket: String,
}

impl ShopSettingsForm {
    /// Carries the submitted form into the service's input
    /// shape. The mail signature arrives resolved by the
    /// caller: a client that omits the field (an older
    /// form) passes the stored signature through, so
    /// saving the other settings never wipes it.
    fn into_input(
        self,
        mail_signature: String,
        invoice_registration_number: String,
        homepage_page_id: String,
    ) -> ShopSettingsInput {
        ShopSettingsInput {
            shop_name: self.shop_name,
            tagline: self.tagline,
            shop_description: self.shop_description,
            contact_email: self.contact_email,
            contact_url: self.contact_url,
            support_note: self.support_note,
            footer_note: self.footer_note,
            copyright_holder: self.copyright_holder,
            top_title: self.top_title,
            default_meta_description: self.default_meta_description,
            mail_signature,
            invoice_registration_number,
            maintenance_mode: self.maintenance_mode.as_deref() == Some("on"),
            maintenance_message: self.maintenance_message.clone().unwrap_or_default(),
            homepage_page_id,
        }
    }
}

/// The settings page, freshly rendered with the stored values.
/// The form-ticket scope of the singleton settings row.
/// Both section forms on the settings page share it: any
/// save moves the row's stamp and stales the other form.
const SETTINGS_TICKET_SCOPE: &str = "shop_settings";

/// Mints a settings ticket at the row's current stamp,
/// read from the repository (the `ShopSettings` struct
/// does not carry `updated_at`).
async fn settings_ticket(pool: &PgPool, session: &Session) -> String {
    // A failed stamp read is logged and reads as 0, a value
    // no real stamp equals, so the ticket fails closed (the
    // rule `profile_stamp` documents on the member side).
    let stamp = match crate::repositories::shop_settings_repository::updated_at(pool).await {
        Ok(stamp) => stamp.map(|t| t.timestamp_micros()).unwrap_or(0),
        Err(e) => {
            tracing::error!("shop settings stamp read failed: {e}");
            0
        }
    };
    crate::services::form_ticket_service::issue(session, SETTINGS_TICKET_SCOPE, stamp).await
}

/// The homepage select's options for one render: the
/// published standard pages, with the option the given
/// raw value names marked selected. A failed candidate
/// read logs and degrades to no options (the select then
/// offers only the default) — the settings page must
/// never fail over a decoration.
async fn homepage_options(pool: &PgPool, selected_raw: &str) -> Vec<HomepageOption> {
    match shop_settings_service::homepage_candidates(pool).await {
        Ok(rows) => rows
            .into_iter()
            .map(|(id, title, slug)| HomepageOption {
                value: id.to_string(),
                label: format!("{title}（/pages/{slug}）"),
                selected: selected_raw == id.to_string(),
            })
            .collect(),
        Err(e) => {
            tracing::error!("homepage candidate read failed: {e}");
            Vec::new()
        }
    }
}

/// The stale-save refusal shared by both section saves:
/// the flash explains, the reloaded page shows the
/// current values.
async fn settings_stale(session: &Session) -> Response {
    set_flash(session, crate::messages::STALE_FORM_MESSAGE).await;
    Redirect::to("/admin/settings/shop").into_response()
}

pub async fn page(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
) -> Response {
    match shop_settings_service::get_settings(&pool).await {
        Ok(settings) => {
            let mut view = ShopSettingsView::new(
                layout_for(&pool, &admin, &session).await,
                ShopSettingsInput::from(&settings),
                ShippingSettingsInput::from_settings(&settings),
                PointsSettingsInput::from_settings(&settings),
                payment_methods_label(),
            );
            view.rank_values = RankSettingsInput::from_settings(&settings);
            view.form_ticket = settings_ticket(&pool, &session).await;
            view.homepage_options =
                homepage_options(&pool, &view.values.homepage_page_id.clone()).await;
            render(view)
        }
        Err(e) => db_error("shop settings", e),
    }
}

/// Handles the settings save.
pub async fn update(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(form): Form<ShopSettingsForm>,
) -> Response {
    // Spend the settings ticket before anything else: a
    // submit without a valid ticket was not rendered from
    // the current settings, so it is refused as stale. A
    // ticket whose stamp has gone stale is refused by the
    // service's check instead.
    let Some(expected) = crate::services::form_ticket_service::consume(
        &session,
        SETTINGS_TICKET_SCOPE,
        &form.form_ticket,
    )
    .await
    else {
        return settings_stale(&session).await;
    };
    // A form without the mail signature field keeps the
    // stored signature (see `into_input`).
    let mail_signature = match form.mail_signature.clone() {
        Some(value) => value,
        None => match shop_settings_service::get_settings(&pool).await {
            Ok(current) => current.mail_signature,
            Err(e) => return db_error("shop settings", e),
        },
    };
    // Same rule for the registration number: an older
    // form without the field must not clear a stored number.
    let invoice_registration_number = match form.invoice_registration_number.clone() {
        Some(value) => value,
        None => match shop_settings_service::get_settings(&pool).await {
            Ok(current) => current.invoice_registration_number,
            Err(e) => return db_error("shop settings", e),
        },
    };
    // Same rule for the homepage assignment: an older
    // form without the field keeps the stored assignment.
    let homepage_page_id = match form.homepage_page_id.clone() {
        Some(value) => value,
        None => match shop_settings_service::get_settings(&pool).await {
            Ok(current) => current
                .homepage_page_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            Err(e) => return db_error("shop settings", e),
        },
    };
    let input: ShopSettingsInput = form.into_input(
        mail_signature,
        invoice_registration_number,
        homepage_page_id,
    );
    // The validator merges onto the stored row, so the
    // shipping section (not this form's concern) rides through.
    let current = match shop_settings_service::get_settings(&pool).await {
        Ok(current) => current,
        Err(e) => return db_error("shop settings", e),
    };
    // Field errors first, all at once: a refused submit shows
    // every problem together, never one per round trip.
    let settings = match shop_settings_service::validate_settings(&input, &current) {
        Ok(settings) => settings,
        Err(errors) => {
            let mut view = ShopSettingsView::new(
                layout_for(&pool, &admin, &session).await,
                input,
                ShippingSettingsInput::from_settings(&current),
                PointsSettingsInput::from_settings(&current),
                payment_methods_label(),
            );
            view.rank_values = RankSettingsInput::from_settings(&current);
            view.shop_name_error = field_error(&errors, "shop_name");
            view.tagline_error = field_error(&errors, "tagline");
            view.shop_description_error = field_error(&errors, "shop_description");
            view.contact_email_error = field_error(&errors, "contact_email");
            view.contact_url_error = field_error(&errors, "contact_url");
            view.support_note_error = field_error(&errors, "support_note");
            view.footer_note_error = field_error(&errors, "footer_note");
            view.copyright_holder_error = field_error(&errors, "copyright_holder");
            view.top_title_error = field_error(&errors, "top_title");
            view.default_meta_description_error = field_error(&errors, "default_meta_description");
            view.mail_signature_error = field_error(&errors, "mail_signature");
            view.invoice_number_error = field_error(&errors, "invoice_registration_number");
            view.maintenance_message_error = field_error(&errors, "maintenance_message");
            view.homepage_page_id_error = field_error(&errors, "homepage_page_id");
            view.form_ticket = settings_ticket(&pool, &session).await;
            view.homepage_options =
                homepage_options(&pool, &view.values.homepage_page_id.clone()).await;
            return render(view);
        }
    };
    // The assignment's async half: the named page must
    // exist, be published and be standard-layout. A
    // refusal re-renders the form with the one error, the
    // validation path's shape.
    match shop_settings_service::check_homepage_assignment(&pool, &settings).await {
        Ok(None) => {}
        Ok(Some(error)) => {
            let mut view = ShopSettingsView::new(
                layout_for(&pool, &admin, &session).await,
                input,
                ShippingSettingsInput::from_settings(&current),
                PointsSettingsInput::from_settings(&current),
                payment_methods_label(),
            );
            view.rank_values = RankSettingsInput::from_settings(&current);
            view.homepage_page_id_error = Some(error.message.clone());
            view.form_ticket = settings_ticket(&pool, &session).await;
            view.homepage_options =
                homepage_options(&pool, &view.values.homepage_page_id.clone()).await;
            return render(view);
        }
        Err(e) => return db_error("shop settings homepage check", e),
    }
    match shop_settings_service::update_settings(&pool, admin.id, &settings, expected).await {
        Ok(()) => {
            set_flash(&session, "店舗設定を保存しました").await;
            Redirect::to("/admin/settings/shop").into_response()
        }
        Err(crate::error::AppError::Conflict(_)) => settings_stale(&session).await,
        Err(e) => db_error("shop settings", e),
    }
}

/// The currently offered payment methods as one label line
/// （クレジットカード・…・代金引換）, from the same derivation
/// the checkout uses — the settings page's factual hint beside
/// the meta description field.
fn payment_methods_label() -> String {
    crate::services::payment_service::offered_methods()
        .iter()
        .map(|method| method.label())
        .collect::<Vec<_>>()
        .join("・")
}

/// Handles the shipping/delivery section's save. The form
/// posts raw pairs: the amount fields by name, and one
/// `enabled_slot` / `enabled_carrier` pair per checked box —
/// the disabled sets are the catalogue minus the checked
/// ones, so an unchecked box needs no hidden companion field.
pub async fn update_shipping(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    // Spend the settings ticket first (it arrives as one
    // of the raw pairs): a submit without a valid ticket
    // was not rendered from the current settings, so it is
    // refused as stale, exactly like the main form's save.
    let submitted_ticket = pairs
        .iter()
        .find(|(name, _)| name == "form_ticket")
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    let Some(expected) = crate::services::form_ticket_service::consume(
        &session,
        SETTINGS_TICKET_SCOPE,
        &submitted_ticket,
    )
    .await
    else {
        return settings_stale(&session).await;
    };
    let field = |name: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let enabled = |name: &str| {
        pairs
            .iter()
            .filter(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .collect::<Vec<_>>()
    };
    let enabled_slots = enabled("enabled_slot");
    let enabled_carriers = enabled("enabled_carrier");
    let input = ShippingSettingsInput {
        shipping_flat_yen: field("shipping_flat_yen"),
        free_shipping_threshold_yen: field("free_shipping_threshold_yen"),
        cod_fee_yen: field("cod_fee_yen"),
        gift_enabled: pairs.iter().any(|(k, v)| k == "gift_enabled" && v == "on"),
        gift_fee_yen: field("gift_fee_yen"),
        delivery_earliest_offset_days: field("delivery_earliest_offset_days"),
        delivery_latest_offset_days: field("delivery_latest_offset_days"),
        disabled_delivery_slots: crate::models::delivery::DELIVERY_SLOTS
            .iter()
            .map(|s| s.code)
            .filter(|code| *code != "none" && !enabled_slots.iter().any(|c| c == code))
            .map(str::to_string)
            .collect(),
        disabled_carriers: crate::models::carrier::CARRIERS
            .iter()
            .map(|c| c.code)
            .filter(|code| !enabled_carriers.iter().any(|c| c == code))
            .map(str::to_string)
            .collect(),
    };
    let current = match shop_settings_service::get_settings(&pool).await {
        Ok(current) => current,
        Err(e) => return db_error("shop settings", e),
    };
    let settings = match shop_settings_service::validate_shipping(&input, &current) {
        Ok(settings) => settings,
        Err(errors) => {
            let mut view = ShopSettingsView::new(
                layout_for(&pool, &admin, &session).await,
                ShopSettingsInput::from(&current),
                input,
                PointsSettingsInput::from_settings(&current),
                payment_methods_label(),
            );
            view.rank_values = RankSettingsInput::from_settings(&current);
            view.shipping_flat_error = field_error(&errors, "shipping_flat_yen");
            view.free_shipping_threshold_error =
                field_error(&errors, "free_shipping_threshold_yen");
            view.cod_fee_error = field_error(&errors, "cod_fee_yen");
            view.gift_fee_error = field_error(&errors, "gift_fee_yen");
            view.delivery_earliest_error = field_error(&errors, "delivery_earliest_offset_days");
            view.delivery_latest_error = field_error(&errors, "delivery_latest_offset_days");
            view.form_ticket = settings_ticket(&pool, &session).await;
            return render(view);
        }
    };
    match shop_settings_service::update_settings(&pool, admin.id, &settings, expected).await {
        Ok(()) => {
            set_flash(&session, "送料・配送設定を保存しました").await;
            Redirect::to("/admin/settings/shop").into_response()
        }
        Err(crate::error::AppError::Conflict(_)) => settings_stale(&session).await,
        Err(e) => db_error("shop settings", e),
    }
}

/// Handles the points section's save (EC V2 core 1): the
/// same ticket discipline as the other sections — the form
/// was rendered from the current settings, so a stale save
/// is refused rather than overwriting a newer one.
pub async fn update_points(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    let submitted_ticket = pairs
        .iter()
        .find(|(name, _)| name == "form_ticket")
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    let Some(expected) = crate::services::form_ticket_service::consume(
        &session,
        SETTINGS_TICKET_SCOPE,
        &submitted_ticket,
    )
    .await
    else {
        return settings_stale(&session).await;
    };
    let field = |name: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let input = PointsSettingsInput {
        points_enabled: pairs
            .iter()
            .any(|(k, v)| k == "points_enabled" && v == "on"),
        points_earn_percent: field("points_earn_percent"),
        points_expiry_days: field("points_expiry_days"),
    };
    let current = match shop_settings_service::get_settings(&pool).await {
        Ok(current) => current,
        Err(e) => return db_error("shop settings", e),
    };
    let settings = match shop_settings_service::validate_points(&input, &current) {
        Ok(settings) => settings,
        Err(errors) => {
            let mut view = ShopSettingsView::new(
                layout_for(&pool, &admin, &session).await,
                ShopSettingsInput::from(&current),
                ShippingSettingsInput::from_settings(&current),
                input,
                payment_methods_label(),
            );
            view.rank_values = RankSettingsInput::from_settings(&current);
            view.points_earn_error = field_error(&errors, "points_earn_percent");
            view.points_expiry_error = field_error(&errors, "points_expiry_days");
            view.form_ticket = settings_ticket(&pool, &session).await;
            return render(view);
        }
    };
    match shop_settings_service::update_settings(&pool, admin.id, &settings, expected).await {
        Ok(()) => {
            set_flash(&session, "ポイント設定を保存しました").await;
            Redirect::to("/admin/settings/shop").into_response()
        }
        Err(crate::error::AppError::Conflict(_)) => settings_stale(&session).await,
        Err(e) => db_error("shop settings", e),
    }
}

/// Handles the membership-rank section's save
/// (MERCHANT_FEATURES_SPEC section 4): the same ticket
/// discipline as the other sections.
pub async fn update_ranks(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    let submitted_ticket = pairs
        .iter()
        .find(|(name, _)| name == "form_ticket")
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    let Some(expected) = crate::services::form_ticket_service::consume(
        &session,
        SETTINGS_TICKET_SCOPE,
        &submitted_ticket,
    )
    .await
    else {
        return settings_stale(&session).await;
    };
    let field = |name: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let input = RankSettingsInput {
        rank_bronze_threshold_yen: field("rank_bronze_threshold_yen"),
        rank_silver_threshold_yen: field("rank_silver_threshold_yen"),
        rank_gold_threshold_yen: field("rank_gold_threshold_yen"),
        rank_bronze_earn_percent: field("rank_bronze_earn_percent"),
        rank_silver_earn_percent: field("rank_silver_earn_percent"),
        rank_gold_earn_percent: field("rank_gold_earn_percent"),
    };
    let current = match shop_settings_service::get_settings(&pool).await {
        Ok(current) => current,
        Err(e) => return db_error("shop settings", e),
    };
    let settings = match shop_settings_service::validate_ranks(&input, &current) {
        Ok(settings) => settings,
        Err(errors) => {
            let mut view = ShopSettingsView::new(
                layout_for(&pool, &admin, &session).await,
                ShopSettingsInput::from(&current),
                ShippingSettingsInput::from_settings(&current),
                PointsSettingsInput::from_settings(&current),
                payment_methods_label(),
            );
            view.rank_values = input;
            view.rank_bronze_threshold_error = field_error(&errors, "rank_bronze_threshold_yen");
            view.rank_silver_threshold_error = field_error(&errors, "rank_silver_threshold_yen");
            view.rank_gold_threshold_error = field_error(&errors, "rank_gold_threshold_yen");
            view.rank_bronze_percent_error = field_error(&errors, "rank_bronze_earn_percent");
            view.rank_silver_percent_error = field_error(&errors, "rank_silver_earn_percent");
            view.rank_gold_percent_error = field_error(&errors, "rank_gold_earn_percent");
            view.form_ticket = settings_ticket(&pool, &session).await;
            view.homepage_options =
                homepage_options(&pool, &view.values.homepage_page_id.clone()).await;
            return render(view);
        }
    };
    match shop_settings_service::update_settings(&pool, admin.id, &settings, expected).await {
        Ok(()) => {
            set_flash(&session, "会員ランク設定を保存しました").await;
            Redirect::to("/admin/settings/shop").into_response()
        }
        Err(crate::error::AppError::Conflict(_)) => settings_stale(&session).await,
        Err(e) => db_error("shop settings", e),
    }
}

/// Fills the テーマ hub's DB-theme sections on the
/// theme settings view (internal themes design record §9.5): the live
/// theme for the top card, and — owners only — the
/// library rows for the foot section. A read failure
/// leaves the sections empty rather than failing the
/// settings page: the knobs are the page's job, the hub
/// is an addition to it.
async fn fill_theme_hub(
    pool: &PgPool,
    admin: &crate::models::AdminIdentity,
    view: &mut ThemeSettingsView,
) {
    view.is_owner = admin.is_owner();
    let settings = crate::services::shop_settings_service::load(pool).await;
    let active_id = settings.active_theme_id;
    if let Ok(themes) = crate::repositories::theme_repository::list_themes(pool).await {
        view.active_theme = active_id.and_then(|id| {
            themes.iter().find(|t| t.id == id).map(|t| {
                crate::views::admin::shop_settings::HubTheme {
                    id: t.id,
                    name: t.name.clone(),
                    is_active: true,
                }
            })
        });
        if admin.is_owner() {
            view.library = themes
                .iter()
                .map(|t| crate::views::admin::shop_settings::HubTheme {
                    id: t.id,
                    name: t.name.clone(),
                    is_active: active_id == Some(t.id),
                })
                .collect();
        }
    }
}

/// The theme form body: the four knobs as typed —
/// validation lives in the service.
#[derive(Deserialize)]
pub struct ThemeForm {
    /// Accent colour as typed.
    #[serde(default)]
    theme_accent: String,
    /// Font stack key.
    #[serde(default)]
    theme_font: String,
    /// Button radius key.
    #[serde(default)]
    theme_button_radius: String,
    /// Content width key.
    #[serde(default)]
    theme_content_width: String,
    /// Theme preset key.
    #[serde(default)]
    theme_preset: String,
    /// Paper colour as typed.
    #[serde(default)]
    theme_paper: String,
    /// Ink colour as typed.
    #[serde(default)]
    theme_ink: String,
    /// Surface colour as typed.
    #[serde(default)]
    theme_surface: String,
    /// The settings form ticket (the shared scope).
    #[serde(default)]
    form_ticket: String,
}

/// The theme page's stale-save refusal: the flash
/// explains, the reloaded page shows the current values.
async fn theme_stale(session: &Session) -> Response {
    set_flash(session, crate::messages::STALE_FORM_MESSAGE).await;
    Redirect::to("/admin/settings/theme").into_response()
}

/// GET /admin/settings/theme: the theme form with the
/// stored knobs.
pub async fn theme_page(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
) -> Response {
    match shop_settings_service::get_settings(&pool).await {
        Ok(settings) => {
            let mut view = ThemeSettingsView::new(
                layout_for(&pool, &admin, &session).await,
                ThemeSettingsInput::from_settings(&settings),
            );
            view.form_ticket = settings_ticket(&pool, &session).await;
            fill_theme_hub(&pool, &admin, &mut view).await;
            render(view)
        }
        Err(e) => db_error("theme settings", e),
    }
}

/// POST /admin/settings/theme: save the theme knobs. The
/// ticket discipline is the settings page's own (shared
/// scope, the row's stamp), and the write goes through
/// the same audited `update_settings` — a theme save is
/// a settings save.
pub async fn update_theme(
    State(pool): State<PgPool>,
    CurrentAdmin(admin): CurrentAdmin,
    session: Session,
    Form(form): Form<ThemeForm>,
) -> Response {
    let Some(expected) = crate::services::form_ticket_service::consume(
        &session,
        SETTINGS_TICKET_SCOPE,
        &form.form_ticket,
    )
    .await
    else {
        return theme_stale(&session).await;
    };
    let current = match shop_settings_service::get_settings(&pool).await {
        Ok(current) => current,
        Err(e) => return db_error("theme settings", e),
    };
    let input = ThemeSettingsInput {
        theme_accent: form.theme_accent,
        theme_font: form.theme_font,
        theme_button_radius: form.theme_button_radius,
        theme_content_width: form.theme_content_width,
        // A post that carries no preset at all (a client
        // older than the picker) keeps the stored one:
        // the field only ever changes when a key is named,
        // and a named key still has to pass the closed set.
        theme_preset: if form.theme_preset.is_empty() {
            current.theme_preset.clone()
        } else {
            form.theme_preset
        },
        theme_paper: form.theme_paper,
        theme_ink: form.theme_ink,
        theme_surface: form.theme_surface,
    };
    let settings = match shop_settings_service::validate_theme(&input, &current) {
        Ok(settings) => settings,
        Err(errors) => {
            let mut view = ThemeSettingsView::new(layout_for(&pool, &admin, &session).await, input);
            view.accent_error = field_error(&errors, "theme_accent");
            view.font_error = field_error(&errors, "theme_font");
            view.radius_error = field_error(&errors, "theme_button_radius");
            view.width_error = field_error(&errors, "theme_content_width");
            view.preset_error = field_error(&errors, "theme_preset");
            view.paper_error = field_error(&errors, "theme_paper");
            view.ink_error = field_error(&errors, "theme_ink");
            view.surface_error = field_error(&errors, "theme_surface");
            view.form_ticket = settings_ticket(&pool, &session).await;
            return render(view);
        }
    };
    match shop_settings_service::update_settings(&pool, admin.id, &settings, expected).await {
        Ok(()) => {
            set_flash(&session, "テーマ設定を保存しました").await;
            Redirect::to("/admin/settings/theme").into_response()
        }
        Err(crate::error::AppError::Conflict(_)) => theme_stale(&session).await,
        Err(e) => db_error("theme settings", e),
    }
}

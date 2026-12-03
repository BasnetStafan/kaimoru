//! Shop settings view.
//!
//! One form for the whole `shop_settings` row, grouped the way
//! EC-CUBE groups its 基本設定： identity, contact, footer, SEO.
//! Every value is plain text and renders escaped — an operator
//! typing markup into a field sees the literal characters on
//! the storefront, by design (the form says so).

use askama::Template;

use crate::controllers::admin::AdminLayout;
use crate::services::admin::shop_settings_service::{
    PointsSettingsInput, RankSettingsInput, ShippingSettingsInput, ShopSettingsInput,
};

/// One checkbox row of the shipping section: a catalogue
/// entry and whether the shop offers it.
pub struct ShippingOption {
    /// Catalogue code the checkbox submits when enabled.
    pub code: &'static str,
    /// Japanese label beside the checkbox.
    pub label: &'static str,
    /// Whether the shop currently offers it (checked).
    pub enabled: bool,
}

/// Builds the slot checkbox rows from the catalogue and the
/// input's disabled set. `none` is always enabled and carries
/// no checkbox semantics — it renders checked and disabled.
pub fn slot_options(input: &ShippingSettingsInput) -> Vec<ShippingOption> {
    crate::models::delivery::DELIVERY_SLOTS
        .iter()
        .map(|slot| ShippingOption {
            code: slot.code,
            label: slot.label,
            enabled: !input.disabled_delivery_slots.iter().any(|c| c == slot.code),
        })
        .collect()
}

/// Builds the carrier checkbox rows from the catalogue and
/// the input's disabled set.
pub fn carrier_options(input: &ShippingSettingsInput) -> Vec<ShippingOption> {
    crate::models::carrier::CARRIERS
        .iter()
        .map(|carrier| ShippingOption {
            code: carrier.code,
            label: carrier.label,
            enabled: !input.disabled_carriers.iter().any(|c| c == carrier.code),
        })
        .collect()
}

/// The shop settings page.
#[derive(Template)]
#[template(path = "admin/pages/shop_settings.html")]
pub struct ShopSettingsView {
    /// The one-time form ticket minted for this render of
    /// the settings page (see `form_ticket_service`); both
    /// section forms on the page carry the same ticket.
    pub form_ticket: String,
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key: highlights 店舗設定 in the
    /// sidebar while this page is shown.
    pub nav: &'static str,
    /// The form values: the stored settings, or the submitted
    /// ones when validation failed (so the operator fixes them
    /// instead of retyping).
    pub values: ShopSettingsInput,
    /// Shop name field error.
    pub shop_name_error: Option<String>,
    /// Tagline field error.
    pub tagline_error: Option<String>,
    /// Shop description field error.
    pub shop_description_error: Option<String>,
    /// Contact email field error.
    pub contact_email_error: Option<String>,
    /// Contact URL field error.
    pub contact_url_error: Option<String>,
    /// Support note field error.
    pub support_note_error: Option<String>,
    /// Footer note field error.
    pub footer_note_error: Option<String>,
    /// Copyright holder field error.
    pub copyright_holder_error: Option<String>,
    /// Top title field error.
    pub top_title_error: Option<String>,
    /// Default meta description field error.
    pub default_meta_description_error: Option<String>,
    /// Mail signature field error.
    pub mail_signature_error: Option<String>,
    /// Error under the registration-number field, when set.
    pub invoice_number_error: Option<String>,
    /// The maintenance message's validation error.
    pub maintenance_message_error: Option<String>,
    /// The payment methods currently in effect, as one joined
    /// label line: a factual hint beside the meta description
    /// field, derived by the controller from the same source
    /// the checkout offers.
    pub payment_methods_label: String,
    /// The shipping section's form values (its own form, its
    /// own save — the back-office rule's per-section shape).
    pub shipping_values: ShippingSettingsInput,
    /// Delivery slot checkbox rows.
    pub slot_options: Vec<ShippingOption>,
    /// Carrier checkbox rows.
    pub carrier_options: Vec<ShippingOption>,
    /// Shipping fee field error.
    pub shipping_flat_error: Option<String>,
    /// Free-shipping threshold field error.
    pub free_shipping_threshold_error: Option<String>,
    /// COD fee field error.
    pub cod_fee_error: Option<String>,
    /// Gift wrapping fee field error.
    pub gift_fee_error: Option<String>,
    /// Earliest offset field error.
    pub delivery_earliest_error: Option<String>,
    /// Latest offset field error.
    pub delivery_latest_error: Option<String>,
    /// The homepage select's options (published standard
    /// pages); the controller fills this after `new`, the
    /// same pattern as the form ticket.
    pub homepage_options: Vec<HomepageOption>,
    /// Homepage assignment field error.
    pub homepage_page_id_error: Option<String>,
    /// The points section's form values (its own form, its
    /// own save, like the shipping section).
    pub points_values: PointsSettingsInput,
    /// Earn percent field error.
    pub points_earn_error: Option<String>,
    /// Expiry days field error.
    pub points_expiry_error: Option<String>,
    /// The membership-rank section's form values (its own
    /// form, its own save, like the points section); the
    /// controller fills this after `new`, the homepage
    /// options' pattern.
    pub rank_values: RankSettingsInput,
    /// Bronze threshold field error.
    pub rank_bronze_threshold_error: Option<String>,
    /// Silver threshold field error.
    pub rank_silver_threshold_error: Option<String>,
    /// Gold threshold field error.
    pub rank_gold_threshold_error: Option<String>,
    /// Bronze tier percent field error.
    pub rank_bronze_percent_error: Option<String>,
    /// Silver tier percent field error.
    pub rank_silver_percent_error: Option<String>,
    /// Gold tier percent field error.
    pub rank_gold_percent_error: Option<String>,
}

impl ShopSettingsView {
    /// Builds the page around one set of form values, with no
    /// field errors.
    pub fn new(
        layout: AdminLayout,
        values: ShopSettingsInput,
        shipping_values: ShippingSettingsInput,
        points_values: PointsSettingsInput,
        payment_methods_label: String,
    ) -> Self {
        let slot_options = slot_options(&shipping_values);
        let carrier_options = carrier_options(&shipping_values);
        Self {
            form_ticket: String::new(),
            layout,
            nav: "shop_settings",
            values,
            shipping_values,
            points_values,
            points_earn_error: None,
            points_expiry_error: None,
            rank_values: RankSettingsInput::default(),
            rank_bronze_threshold_error: None,
            rank_silver_threshold_error: None,
            rank_gold_threshold_error: None,
            rank_bronze_percent_error: None,
            rank_silver_percent_error: None,
            rank_gold_percent_error: None,
            slot_options,
            carrier_options,
            shipping_flat_error: None,
            free_shipping_threshold_error: None,
            cod_fee_error: None,
            gift_fee_error: None,
            delivery_earliest_error: None,
            delivery_latest_error: None,
            payment_methods_label,
            homepage_options: Vec::new(),
            homepage_page_id_error: None,
            shop_name_error: None,
            tagline_error: None,
            shop_description_error: None,
            contact_email_error: None,
            contact_url_error: None,
            support_note_error: None,
            footer_note_error: None,
            copyright_holder_error: None,
            top_title_error: None,
            default_meta_description_error: None,
            mail_signature_error: None,
            invoice_number_error: None,
            maintenance_message_error: None,
        }
    }
}

/// One option of the homepage select: a published
/// standard page the operator may put at `/`.
pub struct HomepageOption {
    /// The page's ID, as the submitted value.
    pub value: String,
    /// The option label: the page's title and slug.
    pub label: String,
    /// Whether the current form values name this page.
    pub selected: bool,
}

/// The theme settings page (CMS_SPEC §10): the four
/// storefront appearance knobs on their own page under
/// the settings area, following the shop settings page's
/// ticket discipline (the same shared scope — any
/// settings save stales the others' tickets).
/// One theme in the テーマ hub's live card / library
/// section (internal themes design record §9.5): the minimum the hub
/// shows about a DB theme.
pub struct HubTheme {
    /// Theme id.
    pub id: i64,
    /// Theme name.
    pub name: String,
    /// Whether this theme is the live one.
    pub is_active: bool,
}

#[derive(Template)]
#[template(path = "admin/pages/settings/theme.html")]
pub struct ThemeSettingsView {
    /// The one-time form ticket minted for this render.
    pub form_ticket: String,
    /// Sidebar layout state.
    pub layout: AdminLayout,
    /// Active navigation key: highlights テーマ設定.
    pub nav: &'static str,
    /// The form values: the stored knobs, or the
    /// submitted ones when validation failed.
    pub values: crate::services::admin::shop_settings_service::ThemeSettingsInput,
    /// Accent field error.
    pub accent_error: Option<String>,
    /// Font field error.
    pub font_error: Option<String>,
    /// Button radius field error.
    pub radius_error: Option<String>,
    /// Content width field error.
    pub width_error: Option<String>,
    /// Theme preset field error.
    pub preset_error: Option<String>,
    /// Paper colour field error.
    pub paper_error: Option<String>,
    /// Ink colour field error.
    pub ink_error: Option<String>,
    /// Surface colour field error.
    pub surface_error: Option<String>,
    /// The live DB theme, when one is published: the
    /// hub's top card (§9.5). `None` under the compiled
    /// default.
    pub active_theme: Option<HubTheme>,
    /// The theme library, for the owner-only section at
    /// the hub's foot. Empty for non-owners.
    pub library: Vec<HubTheme>,
    /// Whether the signed-in admin is an owner: the
    /// library section renders only for owners (the
    /// routes themselves are owner-gated regardless).
    pub is_owner: bool,
}

impl ThemeSettingsView {
    /// Builds the page around one set of values, with no
    /// field errors.
    pub fn new(
        layout: AdminLayout,
        values: crate::services::admin::shop_settings_service::ThemeSettingsInput,
    ) -> Self {
        Self {
            form_ticket: String::new(),
            layout,
            nav: "theme_settings",
            values,
            accent_error: None,
            font_error: None,
            radius_error: None,
            width_error: None,
            preset_error: None,
            paper_error: None,
            ink_error: None,
            surface_error: None,
            active_theme: None,
            library: Vec::new(),
            is_owner: false,
        }
    }
}

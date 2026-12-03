//! Shop settings model.
//! The operator-editable settings of the shop, held as one
//! typed row (CMS spec C-1): the shop's words, plus — since
//! the shipping/delivery settings domain — the fees and the
//! delivery window an operator legitimately tunes. Developer
//! configuration still never lives here: payment flags and
//! secrets stay in config and environment variables.

/// The shop's settings: the single `shop_settings` row.
#[derive(Clone, sqlx::FromRow)]
pub struct ShopSettings {
    /// Shop name, shown in the header logo, page titles and footer.
    pub shop_name: String,
    /// One-line catchphrase; empty when the shop has none.
    pub tagline: String,
    /// Plain-text shop introduction; also the meta description
    /// fallback when no SEO default is set.
    pub shop_description: String,
    /// Public contact address; empty hides the footer's contact
    /// line (no channel chosen yet is a valid state).
    pub contact_email: String,
    /// Contact page URL: an internal `/…` path or an `https:` URL.
    pub contact_url: String,
    /// Support note shown beside the contact line (hours and the like).
    pub support_note: String,
    /// Extra plain-text line in the footer; empty shows nothing.
    pub footer_note: String,
    /// Copyright holder; empty falls back to the shop name.
    pub copyright_holder: String,
    /// Top page `<title>` override; empty uses the name pattern.
    pub top_title: String,
    /// Default meta description; empty falls back to the shop
    /// description.
    pub default_meta_description: String,
    /// Mail signature for the notification mails' `{signature}`
    /// tag; empty falls back to the shop name.
    pub mail_signature: String,
    /// Flat shipping fee in integer yen (tax included).
    pub shipping_flat_yen: i64,
    /// Product subtotal at or above which shipping is free,
    /// in integer yen.
    pub free_shipping_threshold_yen: i64,
    /// Cash-on-delivery fee in integer yen (tax included),
    /// flat per order.
    pub cod_fee_yen: i64,
    /// Days after the order date of the earliest selectable
    /// delivery date.
    pub delivery_earliest_offset_days: i32,
    /// Days after the order date of the latest selectable
    /// delivery date.
    pub delivery_latest_offset_days: i32,
    /// Comma-joined delivery slot codes the shop does not
    /// offer; empty offers the whole catalogue.
    pub disabled_delivery_slots: String,
    /// Comma-joined carrier codes the shop does not use;
    /// empty offers the whole catalogue.
    pub disabled_carriers: String,
    /// Qualified-invoice registration number
    /// (適格請求書発行事業者登録番号, `T` + 13 digits); empty =
    /// not registered, in which case printed documents omit
    /// it entirely. The value is the owner's fact (D-5) —
    /// never defaulted or invented here.
    pub invoice_registration_number: String,
    /// Whether the points programme is live (EC V2 core 1;
    /// internal points design record). Off until the operator turns it
    /// on: no earn, no spend, no points UI.
    pub points_enabled: bool,
    /// Points earned per 100 yen of the earn base (1 = 1%).
    pub points_earn_percent: i32,
    /// Days a points grant stays spendable.
    pub points_expiry_days: i32,
    /// Whether the storefront is closed for maintenance
    ///.
    pub maintenance_mode: bool,
    /// The closed page's message; empty renders the
    /// code default.
    pub maintenance_message: String,
    /// Theme accent colour (CMS_SPEC §10): a `#RRGGBB`
    /// hex the storefront's `--accent` token takes;
    /// empty = the built-in accent.
    pub theme_accent: String,
    /// Theme font stack key (CMS_SPEC §10): `noto` (the
    /// built-in stack), `serif` or `rounded` — curated
    /// system stacks, never a download.
    pub theme_font: String,
    /// Theme button radius key (CMS_SPEC §10): `square`,
    /// `rounded` (the built-in) or `pill`.
    pub theme_button_radius: String,
    /// Theme content width key (CMS_SPEC §10): `narrow`,
    /// `standard` (the built-in) or `wide`.
    pub theme_content_width: String,
    /// Theme preset key (`default`/`bold`/`minimal`/`soft`):
    /// the named storefront design the CSS layer applies
    /// under the knobs (MERCHANT_FEATURES_SPEC section 9).
    pub theme_preset: String,
    /// Theme paper colour: a `#RRGGBB` hex the
    /// storefront's `--paper` token takes (the page
    /// background); empty = the built-in paper.
    pub theme_paper: String,
    /// Theme ink colour: a `#RRGGBB` hex the `--ink`
    /// token takes (the base text colour); empty = the
    /// built-in ink.
    pub theme_ink: String,
    /// Theme surface colour: a `#RRGGBB` hex the
    /// `--surface` token takes (cards and panels);
    /// empty = the built-in surface.
    pub theme_surface: String,
    /// The content page the storefront homepage renders
    /// (CMS_SPEC §10); `None` keeps the built-in default
    /// homepage. Only a published standard-layout page
    /// ever resolves — the home controller falls back to
    /// the default homepage on any other state, so a
    /// stored ID can never break the top page.
    pub homepage_page_id: Option<i64>,
    /// Lifetime counted spend at which the bronze rank
    /// begins, in yen (MERCHANT_FEATURES_SPEC section 4).
    pub rank_bronze_threshold_yen: i64,
    /// Lifetime counted spend at which the silver rank begins.
    pub rank_silver_threshold_yen: i64,
    /// Lifetime counted spend at which the gold rank begins.
    pub rank_gold_threshold_yen: i64,
    /// Bronze tier's point earn percent; `None` = the shop rate.
    pub rank_bronze_earn_percent: Option<i32>,
    /// Silver tier's point earn percent; `None` = the shop rate.
    pub rank_silver_earn_percent: Option<i32>,
    /// Gold tier's point earn percent; `None` = the shop rate.
    pub rank_gold_earn_percent: Option<i32>,
    /// Whether the checkout gift section is offered
    /// (MERCHANT_FEATURES_SPEC section 7). Defaults to
    /// true: gift V1 shipped always-available, and the
    /// switch exists so an operator can turn it off.
    pub gift_enabled: bool,
    /// The gift wrapping fee in yen, charged when the
    /// buyer chooses wrapping; 0 offers no paid wrapping.
    pub gift_fee_yen: i64,
    /// The DB theme currently live on the storefront
    /// (internal themes design record §6.5); `None` is the compiled
    /// default theme. Deleting the theme clears the
    /// pointer at the database level (ON DELETE SET NULL).
    pub active_theme_id: Option<i64>,
}

/// The fee triple the pricing path consumes, lifted out of
/// the settings row: [`crate::services::cart_service::totals`]
/// takes it as a parameter (the `TaxParams` pattern), so the
/// pure totals computation never reads the database itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeeSettings {
    /// Flat shipping fee in integer yen.
    pub shipping_flat_yen: i64,
    /// Free-shipping threshold in integer yen.
    pub free_shipping_threshold_yen: i64,
    /// Cash-on-delivery fee in integer yen.
    pub cod_fee_yen: i64,
    /// Gift wrapping fee in integer yen, already gated by
    /// the gift switch: 0 while gift options are off, so
    /// the totals path needs no second check.
    pub gift_fee_yen: i64,
}

impl FeeSettings {
    /// The long-standing hard-coded fees: the fallback when
    /// no settings row can be read, and the pricing module's
    /// constants are these same values.
    pub fn fallback() -> Self {
        Self {
            shipping_flat_yen: crate::pricing::SHIPPING_FLAT_YEN,
            free_shipping_threshold_yen: crate::pricing::FREE_SHIPPING_THRESHOLD_YEN,
            cod_fee_yen: crate::pricing::COD_FEE_YEN,
            gift_fee_yen: 0,
        }
    }
}

/// The points triple the order/checkout paths consume,
/// lifted out of the settings row (the `FeeSettings`
/// pattern, so the pure computations never read the
/// database).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointsSettings {
    /// Whether the programme is live.
    pub enabled: bool,
    /// Points earned per 100 yen of the earn base.
    pub earn_percent: i32,
    /// Days a grant stays spendable.
    pub expiry_days: i32,
}

impl PointsSettings {
    /// The spec defaults: the fallback when no settings row
    /// can be read (programme off, so a broken settings read
    /// never starts handing out points).
    pub fn fallback() -> Self {
        Self {
            enabled: false,
            earn_percent: 1,
            expiry_days: 180,
        }
    }
}

/// The membership rank knobs the rank rules consume,
/// lifted out of the settings row (the `PointsSettings`
/// pattern). A tier's earn percent is optional: `None`
/// means the shop rate applies to that tier, so the
/// shipped defaults leave earn resolution unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RankSettings {
    /// Lifetime counted spend at which bronze begins, in yen.
    pub bronze_threshold_yen: i64,
    /// Lifetime counted spend at which silver begins, in yen.
    pub silver_threshold_yen: i64,
    /// Lifetime counted spend at which gold begins, in yen.
    pub gold_threshold_yen: i64,
    /// Bronze tier's earn percent; `None` = the shop rate.
    pub bronze_earn_percent: Option<i32>,
    /// Silver tier's earn percent; `None` = the shop rate.
    pub silver_earn_percent: Option<i32>,
    /// Gold tier's earn percent; `None` = the shop rate.
    pub gold_earn_percent: Option<i32>,
}

impl RankSettings {
    /// The spec defaults: the fallback when no settings row
    /// can be read (default thresholds, no tier rates, so a
    /// broken settings read never changes anyone's earn).
    pub fn fallback() -> Self {
        Self {
            bronze_threshold_yen: crate::models::member_rank::BRONZE_THRESHOLD_DEFAULT_YEN,
            silver_threshold_yen: crate::models::member_rank::SILVER_THRESHOLD_DEFAULT_YEN,
            gold_threshold_yen: crate::models::member_rank::GOLD_THRESHOLD_DEFAULT_YEN,
            bronze_earn_percent: None,
            silver_earn_percent: None,
            gold_earn_percent: None,
        }
    }
}

impl ShopSettings {
    /// Returns the rank settings the rank rules consume.
    pub fn rank_settings(&self) -> RankSettings {
        RankSettings {
            bronze_threshold_yen: self.rank_bronze_threshold_yen,
            silver_threshold_yen: self.rank_silver_threshold_yen,
            gold_threshold_yen: self.rank_gold_threshold_yen,
            bronze_earn_percent: self.rank_bronze_earn_percent,
            silver_earn_percent: self.rank_silver_earn_percent,
            gold_earn_percent: self.rank_gold_earn_percent,
        }
    }

    /// Returns the points settings the order paths consume.
    pub fn points_settings(&self) -> PointsSettings {
        PointsSettings {
            enabled: self.points_enabled,
            earn_percent: self.points_earn_percent,
            expiry_days: self.points_expiry_days,
        }
    }

    /// Returns the settings the templates hard-coded before this
    /// table existed.
    ///
    /// The belt-and-braces read path: if the row is ever missing
    /// (or the read fails), the store keeps rendering with these
    /// values instead of failing every page.
    pub fn fallback() -> Self {
        Self {
            shop_name: "Agentic Store".to_string(),
            tagline: String::new(),
            shop_description: "AIエージェントと買い物ができるECストア".to_string(),
            contact_email: String::new(),
            contact_url: String::new(),
            support_note: String::new(),
            footer_note: String::new(),
            copyright_holder: String::new(),
            top_title: String::new(),
            default_meta_description:
                "Agentic Store — AIエージェントと買い物ができるECストア。商品検索、カート、代金引換でのご注文ができます。"
                    .to_string(),
            mail_signature: String::new(),
            shipping_flat_yen: crate::pricing::SHIPPING_FLAT_YEN,
            free_shipping_threshold_yen: crate::pricing::FREE_SHIPPING_THRESHOLD_YEN,
            cod_fee_yen: crate::pricing::COD_FEE_YEN,
            delivery_earliest_offset_days:
                crate::models::delivery::DELIVERY_EARLIEST_OFFSET_DAYS as i32,
            delivery_latest_offset_days: crate::models::delivery::DELIVERY_LATEST_OFFSET_DAYS
                as i32,
            disabled_delivery_slots: String::new(),
            disabled_carriers: String::new(),
            invoice_registration_number: String::new(),
            points_enabled: false,
            points_earn_percent: 1,
            points_expiry_days: 180,
            maintenance_mode: false,
            maintenance_message: String::new(),
            theme_accent: String::new(),
            theme_font: "noto".to_string(),
            theme_button_radius: "rounded".to_string(),
            theme_content_width: "standard".to_string(),
            theme_preset: "default".to_string(),
            theme_paper: String::new(),
            theme_ink: String::new(),
            theme_surface: String::new(),
            homepage_page_id: None,
            rank_bronze_threshold_yen:
                crate::models::member_rank::BRONZE_THRESHOLD_DEFAULT_YEN,
            rank_silver_threshold_yen:
                crate::models::member_rank::SILVER_THRESHOLD_DEFAULT_YEN,
            rank_gold_threshold_yen: crate::models::member_rank::GOLD_THRESHOLD_DEFAULT_YEN,
            rank_bronze_earn_percent: None,
            rank_silver_earn_percent: None,
            rank_gold_earn_percent: None,
            gift_enabled: true,
            gift_fee_yen: 0,
            active_theme_id: None,
        }
    }

    /// Returns the theme knobs the storefront consumes.
    pub fn theme_settings(&self) -> ThemeSettings {
        ThemeSettings {
            accent: self.theme_accent.clone(),
            font: self.theme_font.clone(),
            button_radius: self.theme_button_radius.clone(),
            content_width: self.theme_content_width.clone(),
            preset: self.theme_preset.clone(),
            paper: self.theme_paper.clone(),
            ink: self.theme_ink.clone(),
            surface: self.theme_surface.clone(),
        }
    }

    /// The stored theme preset key, validated against the
    /// closed set: an unknown stored value reads as the
    /// default preset, so the layout attribute can only
    /// ever carry a known key.
    pub fn theme_preset_key(&self) -> &'static str {
        match self.theme_preset.as_str() {
            "bold" => "bold",
            "minimal" => "minimal",
            "soft" => "soft",
            _ => "default",
        }
    }

    /// The storefront's theme override CSS: empty while
    /// every knob is at its default (the layout then
    /// emits nothing at all and the built-in look is
    /// byte-identical), else the one `<style>` block's
    /// contents mapping the knobs onto the stylesheet's
    /// design tokens.
    pub fn theme_override_css(&self) -> String {
        self.theme_settings().override_css()
    }

    /// Returns the fee set the pricing path consumes. The
    /// gift wrapping fee is gated here: while the gift
    /// switch is off the fee reads 0, so no totals path
    /// can charge for a section checkout does not offer.
    pub fn fee_settings(&self) -> FeeSettings {
        FeeSettings {
            shipping_flat_yen: self.shipping_flat_yen,
            free_shipping_threshold_yen: self.free_shipping_threshold_yen,
            cod_fee_yen: self.cod_fee_yen,
            gift_fee_yen: if self.gift_enabled {
                self.gift_fee_yen
            } else {
                0
            },
        }
    }

    /// Returns the delivery window offsets in days, as the
    /// `(earliest, latest)` pair the delivery model consumes.
    pub fn delivery_offsets(&self) -> (i64, i64) {
        (
            i64::from(self.delivery_earliest_offset_days),
            i64::from(self.delivery_latest_offset_days),
        )
    }

    /// Whether a delivery slot code is disabled by the shop.
    /// The `none` slot is never disabled: a shopper must
    /// always be able to place an order without a preference.
    pub fn slot_disabled(&self, code: &str) -> bool {
        code != "none"
            && self
                .disabled_delivery_slots
                .split(',')
                .any(|c| c.trim() == code)
    }

    /// Whether a carrier code is disabled by the shop.
    pub fn carrier_disabled(&self, code: &str) -> bool {
        self.disabled_carriers.split(',').any(|c| c.trim() == code)
    }

    /// Returns the logo text: the shop name upper-cased, the
    /// stylised rendering the header has always used (a no-op
    /// for Japanese names, which have no letter case).
    pub fn logo_text(&self) -> String {
        self.shop_name.to_uppercase()
    }

    /// Returns the copyright holder: the stored holder, or the
    /// shop name when none is set.
    pub fn copyright_holder(&self) -> &str {
        if self.copyright_holder.is_empty() {
            &self.shop_name
        } else {
            &self.copyright_holder
        }
    }

    /// Returns the meta description for a page: the SEO default,
    /// or the shop description when no default is set.
    pub fn meta_description(&self) -> &str {
        if self.default_meta_description.is_empty() {
            &self.shop_description
        } else {
            &self.default_meta_description
        }
    }

    /// Returns the top page's `<title>`: the override when set,
    /// otherwise the long-standing `name | トップページ` pattern.
    pub fn top_page_title(&self) -> String {
        if self.top_title.is_empty() {
            format!("{} | トップページ", self.shop_name)
        } else {
            self.top_title.clone()
        }
    }

    /// Whether the footer's contact line renders at all: it
    /// needs at least an address or a page to point at.
    pub fn has_contact(&self) -> bool {
        !self.contact_email.is_empty() || !self.contact_url.is_empty()
    }
}

/// The theme values the storefront consumes, lifted
/// out of the settings row (the `FeeSettings` pattern):
/// a preset key plus the appearance knobs — accent,
/// paper, ink and surface colours, font stack, button
/// radius, content width — each with a built-in default
/// the override CSS stays silent about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeSettings {
    /// Accent colour as stored: a `#RRGGBB` hex, or
    /// empty for the built-in accent.
    pub accent: String,
    /// Font stack key: `noto`, `serif` or `rounded`.
    pub font: String,
    /// Button radius key: `square`, `rounded` or `pill`.
    pub button_radius: String,
    /// Content width key: `narrow`, `standard` or `wide`.
    pub content_width: String,
    /// Theme preset key: `default`, `bold`, `minimal` or
    /// `soft`. The preset is the base look; the knobs
    /// above fine-tune on top of it.
    pub preset: String,
    /// Paper colour as stored: a `#RRGGBB` hex, or empty
    /// for the built-in paper.
    pub paper: String,
    /// Ink colour as stored: a `#RRGGBB` hex, or empty
    /// for the built-in ink.
    pub ink: String,
    /// Surface colour as stored: a `#RRGGBB` hex, or
    /// empty for the built-in surface.
    pub surface: String,
}

/// The closed set of theme preset keys the admin form may
/// store. The save path refuses anything else; the CSS
/// builder and the layout attribute degrade an unknown
/// stored value to `default`.
pub const THEME_PRESET_KEYS: [&str; 4] = ["default", "bold", "minimal", "soft"];

/// Whether a stored accent value is a strict `#RRGGBB`
/// hex colour. The admin service validates with this
/// same rule, and the CSS builder re-checks with it —
/// so the emitted override can only ever contain a
/// validated colour, never raw input.
pub fn is_valid_accent(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

impl ThemeSettings {
    /// The built-in look: every knob at its default.
    pub fn fallback() -> Self {
        Self {
            accent: String::new(),
            font: "noto".to_string(),
            button_radius: "rounded".to_string(),
            content_width: "standard".to_string(),
            preset: "default".to_string(),
            paper: String::new(),
            ink: String::new(),
            surface: String::new(),
        }
    }

    /// Whether every knob sits at its default.
    pub fn is_default(&self) -> bool {
        *self == Self::fallback()
    }

    /// The font stack a key names; `None` for the
    /// default key (and for an unknown key, which the
    /// save path refuses — an unknown stored value
    /// degrades to the built-in stack, never to output).
    fn font_stack(&self) -> Option<&'static str> {
        match self.font.as_str() {
            "serif" => Some(
                "\"Hiragino Mincho ProN\", \"Yu Mincho\", \"YuMincho\", \"Noto Serif JP\", serif",
            ),
            "rounded" => Some(
                "\"Hiragino Maru Gothic ProN\", \"Hiragino Maru Gothic Pro\", \"Yu Gothic\", \"Noto Sans JP\", sans-serif",
            ),
            _ => None,
        }
    }

    /// Builds the override CSS for the storefront
    /// layout's `<style>` element: the selected preset's
    /// stylesheet first (token overrides plus rules
    /// scoped to the layout's `data-theme-preset`
    /// attribute), then the knob `:root` variables, so a
    /// knob always wins over the preset it fine-tunes.
    /// Assembled from the validated accent (re-checked
    /// here), the closed enum tables and the preset
    /// constants — no stored string reaches the output
    /// except the accent hex itself, after validation.
    /// Empty while the preset is the default and every
    /// knob is at its default.
    pub fn override_css(&self) -> String {
        let mut out = String::new();
        // The preset is the base look: its token overrides
        // and attribute-scoped rules come first, so the
        // knob variables below override the preset's where
        // both set the same variable.
        if let Some(css) = theme_preset_css(&self.preset) {
            out.push_str(css);
        }
        let mut vars = String::new();
        if is_valid_accent(&self.accent) {
            let accent = &self.accent;
            vars.push_str(&format!(
                "--accent:{accent};--accent-dark:color-mix(in srgb,{accent} 55%,#000);--accent-tint:color-mix(in srgb,{accent} 12%,#fff);--focus-ring:0 0 0 3px color-mix(in srgb,{accent} 15%,transparent);"
            ));
        }
        // The base colours ride the same knob block, so a
        // set knob wins over a preset that names the token
        // (the soft preset's paper, the bold preset's ink)
        // exactly as the accent knob does. Each is emitted
        // only when it carries a validated hex — an unset
        // knob stays silent and the built-in (or preset)
        // value stands.
        if is_valid_accent(&self.paper) {
            vars.push_str(&format!("--paper:{};", self.paper));
        }
        if is_valid_accent(&self.ink) {
            vars.push_str(&format!("--ink:{};", self.ink));
        }
        if is_valid_accent(&self.surface) {
            vars.push_str(&format!("--surface:{};", self.surface));
        }
        if let Some(stack) = self.font_stack() {
            vars.push_str(&format!("--font-body:{stack};"));
        }
        match self.button_radius.as_str() {
            "square" => vars.push_str("--btn-radius:0px;"),
            "pill" => vars.push_str("--btn-radius:999px;"),
            _ => {}
        }
        match self.content_width.as_str() {
            "narrow" => vars.push_str("--wrap:960px;"),
            "wide" => vars.push_str("--wrap:1360px;"),
            _ => {}
        }
        if !vars.is_empty() {
            out.push_str(&format!(":root{{{vars}}}"));
        }
        out
    }
}

/// The stylesheet a theme preset contributes: token
/// overrides plus rules scoped to the layout's
/// `data-theme-preset` attribute. `None` for the default
/// preset — the built-in look emits nothing, which is
/// what keeps the default preset byte-identical — and
/// for an unknown key, which degrades to the built-in
/// look rather than reaching the output.
pub fn theme_preset_css(preset: &str) -> Option<&'static str> {
    match preset {
        "bold" => Some(BOLD_PRESET_CSS),
        "minimal" => Some(MINIMAL_PRESET_CSS),
        "soft" => Some(SOFT_PRESET_CSS),
        _ => None,
    }
}

/// ボールド: a saturated accent, larger display type,
/// denser cards with strong borders.
const BOLD_PRESET_CSS: &str = ":root{--accent:#B91C1C;--accent-dark:color-mix(in srgb,#B91C1C 55%,#000);--accent-tint:color-mix(in srgb,#B91C1C 12%,#fff);--focus-ring:0 0 0 3px color-mix(in srgb,#B91C1C 18%,transparent);--ink:#17130E;--line:#D9CDB8;}[data-theme-preset=\"bold\"] h1{font-size:2.1rem;}[data-theme-preset=\"bold\"] h2{font-size:1.45rem;}[data-theme-preset=\"bold\"] .product-grid{gap:12px;}[data-theme-preset=\"bold\"] .product-card{border:2px solid var(--ink);padding:10px;}[data-theme-preset=\"bold\"] .product-card .price{font-size:19px;}[data-theme-preset=\"bold\"] .primary-button,[data-theme-preset=\"bold\"] .add-cart-button{font-weight:800;}";

/// ミニマル: monochrome tokens, square corners, no
/// shadows, generous whitespace.
const MINIMAL_PRESET_CSS: &str = ":root{--accent:#1A1A1A;--accent-dark:#000000;--accent-tint:#F2F2F2;--focus-ring:0 0 0 3px rgba(0,0,0,0.18);--line:#E3E3E3;--tint:#FAFAFA;--tint-strong:#F0F0F0;--btn-radius:0px;--r-sm:0px;--r-md:0px;--r-lg:0px;--r-xl:0px;--shadow-sm:none;--shadow-md:none;}[data-theme-preset=\"minimal\"] .product-grid{gap:28px;}[data-theme-preset=\"minimal\"] .product-card{box-shadow:none;}";

/// ソフト: a warm paper tint, a pastel rose accent,
/// large radii, pill buttons and soft shadows.
const SOFT_PRESET_CSS: &str = ":root{--accent:#C4557B;--accent-dark:color-mix(in srgb,#C4557B 60%,#000);--accent-tint:#FBEEF2;--focus-ring:0 0 0 3px color-mix(in srgb,#C4557B 18%,transparent);--paper:#FDF9F3;--tint:#FBF3E4;--line:#EBDCC8;--btn-radius:999px;--r-sm:12px;--r-md:16px;--r-lg:20px;--r-xl:24px;--shadow-sm:0 2px 8px rgba(122,72,20,0.08);--shadow-md:0 14px 30px rgba(122,72,20,0.12);}[data-theme-preset=\"soft\"] .product-card{box-shadow:var(--shadow-sm);}[data-theme-preset=\"soft\"] .product-grid{gap:20px;}";

#[cfg(test)]
mod theme_tests {
    use super::*;

    #[test]
    fn base_colour_knobs_emit_only_when_set() {
        // Unset knobs emit nothing: the default look's
        // byte-identical property covers the new tokens.
        let theme = ThemeSettings::fallback();
        assert_eq!(theme.override_css(), "");
        // Set knobs emit their tokens inside the knob
        // block, after any preset CSS, so they win over a
        // preset naming the same token (soft's paper).
        let mut theme = ThemeSettings::fallback();
        theme.paper = "#101418".to_string();
        theme.ink = "#E8E4DA".to_string();
        theme.surface = "#1B2129".to_string();
        assert_eq!(
            theme.override_css(),
            ":root{--paper:#101418;--ink:#E8E4DA;--surface:#1B2129;}"
        );
        theme.preset = "soft".to_string();
        let css = theme.override_css();
        let preset_at = css.find("--paper:#FDF9F3").expect("preset paper present");
        let knob_at = css.find("--paper:#101418").expect("knob paper present");
        assert!(
            knob_at > preset_at,
            "the knob block follows the preset: {css}"
        );
        // An invalid stored value never reaches the output.
        let mut theme = ThemeSettings::fallback();
        theme.paper = "red".to_string();
        assert_eq!(theme.override_css(), "");
    }

    #[test]
    fn default_preset_emits_nothing() {
        // The default preset with default knobs is the
        // pre-preset state: no style block at all.
        assert_eq!(ThemeSettings::fallback().override_css(), "");
        let mut theme = ThemeSettings::fallback();
        theme.preset = "default".to_string();
        assert_eq!(theme.override_css(), "");
    }

    #[test]
    fn each_preset_emits_its_scoped_stylesheet() {
        for (key, marker) in [
            ("bold", "--accent:#B91C1C;"),
            ("minimal", "--accent:#1A1A1A;"),
            ("soft", "--accent:#C4557B;"),
        ] {
            let mut theme = ThemeSettings::fallback();
            theme.preset = key.to_string();
            let css = theme.override_css();
            assert!(css.contains(marker), "{key} misses its accent");
            assert!(
                css.contains(&format!("[data-theme-preset=\"{key}\"]")),
                "{key} misses its attribute scope"
            );
        }
    }

    #[test]
    fn an_unknown_preset_degrades_to_no_output() {
        let mut theme = ThemeSettings::fallback();
        theme.preset = "evil\"; } body { display:none".to_string();
        assert_eq!(theme.override_css(), "");
        assert_eq!(theme_preset_css("evil"), None);
    }

    #[test]
    fn knobs_are_emitted_after_the_preset_so_they_win() {
        let mut theme = ThemeSettings::fallback();
        theme.preset = "bold".to_string();
        theme.accent = "#123456".to_string();
        let css = theme.override_css();
        let preset_at = css.find("--accent:#B91C1C;").unwrap();
        let knob_at = css.find("--accent:#123456;").unwrap();
        assert!(preset_at < knob_at);
    }

    #[test]
    fn defaults_emit_no_override() {
        assert_eq!(ThemeSettings::fallback().override_css(), "");
        let mut settings = ShopSettings::fallback();
        assert_eq!(settings.theme_override_css(), "");
        settings.theme_accent = "#B91C1C".to_string();
        let css = settings.theme_override_css();
        assert!(css.contains("--accent:#B91C1C;"));
        assert!(css.starts_with(":root{"));
    }

    #[test]
    fn an_unvalidated_accent_never_reaches_the_css() {
        let theme = ThemeSettings {
            accent: "red; } body { display:none".to_string(),
            ..ThemeSettings::fallback()
        };
        assert!(!theme.override_css().contains("display"));
        assert!(theme.override_css().is_empty());
        assert!(is_valid_accent("#0F766E"));
        assert!(!is_valid_accent("0F766E"));
        assert!(!is_valid_accent("#0F766"));
    }

    #[test]
    fn enum_knobs_map_to_their_tokens() {
        let theme = ThemeSettings {
            font: "serif".to_string(),
            button_radius: "pill".to_string(),
            content_width: "wide".to_string(),
            ..ThemeSettings::fallback()
        };
        let css = theme.override_css();
        assert!(css.contains("--font-body:"));
        assert!(css.contains("Mincho"));
        assert!(css.contains("--btn-radius:999px;"));
        assert!(css.contains("--wrap:1360px;"));
        // Unknown stored values degrade to no override.
        let unknown = ThemeSettings {
            font: "comic".to_string(),
            ..ThemeSettings::fallback()
        };
        assert_eq!(unknown.override_css(), "");
    }
}

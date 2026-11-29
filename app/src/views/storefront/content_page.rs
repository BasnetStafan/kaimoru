//! Content page view.
//! Data for the one generic long-form page (CMS spec C-2):
//! the system pages and the custom pages render through this
//! single template, so there is exactly one storefront shape
//! for operator-written text. Landing pages (CMS_SPEC §9)
//! are the deliberate exception: their own view and layout,
//! because a campaign page's minimal chrome is the point.

use askama::Template;

use crate::views::storefront::header::Header;

/// Renders storefront/pages/content.html.
#[derive(Template)]
#[template(path = "storefront/pages/content.html")]
pub struct ContentView {
    /// Shared header state.
    pub header: Header,
    /// Page title (the heading).
    pub title: String,
    /// Rendered body HTML — see the template for why this one
    /// value is allowed through unescaped.
    pub body_html: String,
    /// Whether the body is a builder block render: the
    /// template then links the block stylesheet
    /// (`css/blocks.css`), which pages without blocks
    /// never load.
    pub blocks_css: bool,
    /// Per-item custom CSS (CMS_SPEC §10), render-ready:
    /// breakout-neutralised by the controller; the
    /// template emits it as one `<style>` element when
    /// non-empty.
    pub custom_css: String,
    /// 最終更新日 label (`YYYY年M月D日`); `None` on the admin
    /// preview, where the body has never been saved.
    pub updated_label: Option<String>,
}

/// Renders storefront/pages/landing.html: one landing page
/// in the minimal-chrome layout (CMS_SPEC §9).
#[derive(Template)]
#[template(path = "storefront/pages/landing.html")]
pub struct LandingView {
    /// Shared header state (the landing layout reads the
    /// shop identity, cart count and asset fingerprint).
    pub header: Header,
    /// Page title (the heading).
    pub title: String,
    /// Rendered body HTML with embeds expanded — the same
    /// unescaped-block discipline as [`ContentView`].
    pub body_html: String,
    /// Whether the body is a builder block render: the
    /// template then links the block stylesheet
    /// (`css/blocks.css`), which pages without blocks
    /// never load.
    pub blocks_css: bool,
    /// Per-item custom CSS (CMS_SPEC §10), render-ready:
    /// breakout-neutralised by the controller; the
    /// template emits it as one `<style>` element when
    /// non-empty.
    pub custom_css: String,
    /// The resolved meta description (the page's own, else
    /// the shop default; the controller resolves the chain).
    pub meta_description: String,
}

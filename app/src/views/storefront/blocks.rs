//! Page builder block views (CMS_SPEC §10).
//!
//! One Askama view per block type, rendered by the page
//! block service into the block sequence's HTML. The
//! product and category blocks have no view here: they
//! expand through the blog embed path (shortcode
//! placeholders), exactly like body embeds, so their cards
//! are byte-identical to an embed's.

use askama::Template;

/// Renders parts/blocks/hero.html: the headline block with
/// an optional image and call-to-action button.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/hero.html")]
pub struct HeroBlockView {
    /// The headline line.
    pub headline: String,
    /// Supporting text under the headline; may be empty.
    pub subtext: String,
    /// Uploads image path; empty renders no image.
    pub image_path: String,
    /// CTA button label; empty (with the URL) renders no
    /// button.
    pub cta_label: String,
    /// CTA button target.
    pub cta_url: String,
}

/// Renders parts/blocks/rich_text.html: a text block whose
/// HTML was already produced by the shared body pipeline
/// (Markdown render + sanitize, or sanitized HTML).
#[derive(Template)]
#[template(path = "storefront/parts/blocks/rich_text.html")]
pub struct RichTextBlockView {
    /// The rendered body HTML (template renders it raw).
    pub html: String,
}

/// Renders parts/blocks/image.html: one image with an
/// optional caption and an optional wrapping link.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/image.html")]
pub struct ImageBlockView {
    /// Uploads image path.
    pub image_path: String,
    /// Caption under the image; may be empty.
    pub caption: String,
    /// Alt text (the caption serves when empty — the
    /// service resolves that before building the view).
    pub alt: String,
    /// Optional link target wrapping the image.
    pub link_url: String,
}

/// Renders parts/blocks/image_text.html: the two-column
/// image-and-text block.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/image_text.html")]
pub struct ImageTextBlockView {
    /// Uploads image path.
    pub image_path: String,
    /// Whether the image sits on the right (text left).
    pub image_right: bool,
    /// The text column's headline; may be empty.
    pub headline: String,
    /// The text column's rendered HTML (shared pipeline).
    pub body_html: String,
}

/// Renders parts/blocks/cta.html: the banner with one
/// button.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/cta.html")]
pub struct CtaBlockView {
    /// The banner's text.
    pub text: String,
    /// The button's label.
    pub button_label: String,
    /// The button's target.
    pub button_url: String,
}

/// One FAQ pair as the template sees it: the question
/// plain, the answer already Markdown-rendered.
pub struct FaqPairView {
    /// The question (escaped by the template).
    pub question: String,
    /// The answer's rendered HTML (template renders raw).
    pub answer_html: String,
}

/// Renders parts/blocks/faq.html: the accordion of
/// question/answer pairs (native details/summary, no
/// script needed).
#[derive(Template)]
#[template(path = "storefront/parts/blocks/faq.html")]
pub struct FaqBlockView {
    /// The pairs, in authored order.
    pub items: Vec<FaqPairView>,
}

/// Renders parts/blocks/spacer.html: a divider rule or a
/// plain vertical gap.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/spacer.html")]
pub struct SpacerBlockView {
    /// Whether this spacer is the divider style.
    pub divider: bool,
}

/// Renders parts/blocks/html.html: the owner's raw HTML,
/// rendered exactly as written (CMS_SPEC §10 — the block
/// exists to bypass the sanitizer; see the spec for the
/// decision record).
#[derive(Template)]
#[template(path = "storefront/parts/blocks/html.html")]
pub struct HtmlBlockView {
    /// The authored HTML (template renders it raw).
    pub html: String,
}

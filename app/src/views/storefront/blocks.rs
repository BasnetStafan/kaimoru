//! Page builder block views (CMS_SPEC §10).
//!
//! One Askama view per block type, rendered by the page
//! block service into the block sequence's HTML. The
//! product and category blocks have no view here: they
//! expand through the blog embed path (shortcode
//! placeholders), exactly like body embeds, so their cards
//! are byte-identical to an embed's.

use askama::Template;

/// The responsive `srcset` for a block image (the
/// derivative pair at the configured caps); `None` when
/// no derivative applies — the block templates then emit
/// no `srcset` at all, exactly as before.
fn block_image_srcset(image_path: &str) -> Option<String> {
    crate::util::image_paths::srcset(
        image_path,
        crate::config::CONFIG.image_thumb_max_px,
        crate::config::CONFIG.image_medium_max_px,
    )
}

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

impl HeroBlockView {
    /// The image's responsive `srcset` (see
    /// the module's shared helper).
    pub fn image_srcset(&self) -> Option<String> {
        block_image_srcset(&self.image_path)
    }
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

impl ImageBlockView {
    /// The image's responsive `srcset` (see
    /// the module's shared helper).
    pub fn image_srcset(&self) -> Option<String> {
        block_image_srcset(&self.image_path)
    }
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

impl ImageTextBlockView {
    /// The image's responsive `srcset` (see
    /// the module's shared helper).
    pub fn image_srcset(&self) -> Option<String> {
        block_image_srcset(&self.image_path)
    }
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

/// One slide as the template sees it.
pub struct SlideView {
    /// Uploads image path.
    pub image_path: String,
    /// Caption under the image; may be empty.
    pub caption: String,
}

impl SlideView {
    /// The image's responsive `srcset` (see
    /// the module's shared helper).
    pub fn image_srcset(&self) -> Option<String> {
        block_image_srcset(&self.image_path)
    }
}

/// Renders parts/blocks/slideshow.html: the scroll-snap
/// carousel (stylesheet-only, no script, no autoplay).
#[derive(Template)]
#[template(path = "storefront/parts/blocks/slideshow.html")]
pub struct SlideshowBlockView {
    /// The slides, in authored order.
    pub slides: Vec<SlideView>,
}

/// One column as the template sees it: the headline
/// plain, the text already Markdown-rendered.
pub struct ColumnView {
    /// The column's headline; may be empty.
    pub title: String,
    /// The text's rendered HTML (template renders raw).
    pub text_html: String,
    /// Uploads image path; empty renders no image.
    pub image_path: String,
    /// Link target wrapping the image and headline;
    /// empty renders them unlinked.
    pub link_url: String,
}

impl ColumnView {
    /// The image's responsive `srcset` (see
    /// the module's shared helper).
    pub fn image_srcset(&self) -> Option<String> {
        block_image_srcset(&self.image_path)
    }
}

/// Renders parts/blocks/columns.html: the row of text
/// columns.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/columns.html")]
pub struct ColumnsBlockView {
    /// The columns, in authored order.
    pub items: Vec<ColumnView>,
}

/// Renders parts/blocks/featured_product.html: one
/// product at feature size — the embed card's data
/// (purchasability resolved by the shared embed card) with a
/// large image and a description line. Rendered by the
/// block-embed expansion, not by `render_one`: the
/// product data is a batch catalogue load.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/featured_product.html")]
pub struct FeaturedProductBlockView {
    /// The embed card (product + purchasability action).
    pub card: crate::views::storefront::blog_embed::BlogEmbedCard,
    /// The description to show: the product's own when
    /// it carries one, else the block's manual text;
    /// empty renders no line.
    pub description: String,
}

/// One category card of a category-list block.
#[derive(Clone)]
pub struct CategoryListCardView {
    /// The category's display name.
    pub name: String,
    /// A representative product image (the category's
    /// first public product's thumbnail); empty renders
    /// a name-only card.
    pub image_path: String,
}

impl CategoryListCardView {
    /// The image's responsive `srcset` (see
    /// the module's shared helper).
    pub fn image_srcset(&self) -> Option<String> {
        block_image_srcset(&self.image_path)
    }
}

/// Renders parts/blocks/category_list.html: the grid of
/// category cards. Rendered by the block-embed
/// expansion, like the featured product.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/category_list.html")]
pub struct CategoryListBlockView {
    /// The cards, in the block's pick order (missing or
    /// non-public categories already dropped).
    pub cards: Vec<CategoryListCardView>,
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

/// Renders `parts/blocks/product_grid.html`: catalogue
/// cards in a grid (CMS_SPEC §10) — the same cards the
/// blog embeds render, so price, stock and add-to-cart
/// behaviour cannot drift from the catalogue's.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/product_grid.html")]
pub struct ProductGridBlockView {
    /// The cards, in display order; empty renders
    /// nothing (the expansion strips the block).
    pub cards: Vec<crate::views::storefront::blog_embed::BlogEmbedCard>,
}

/// One post of the 新着記事 block.
pub struct LatestPostItem {
    /// The post's slug (the card's link target).
    pub slug: String,
    /// The post's title.
    pub title: String,
    /// The cover thumbnail path, when the post has a
    /// cover image.
    pub cover_thumb_path: Option<String>,
    /// The excerpt (the post's own, else derived).
    pub excerpt: String,
    /// The published date label (JST).
    pub published_label: String,
}

/// Renders `parts/blocks/latest_posts.html`: the newest
/// live posts as cards (CMS_SPEC §10).
#[derive(Template)]
#[template(path = "storefront/parts/blocks/latest_posts.html")]
pub struct LatestPostsBlockView {
    /// The posts, newest first; empty renders nothing.
    pub items: Vec<LatestPostItem>,
}

/// One review of the 最新レビュー block.
pub struct RecentReviewItem {
    /// The reviewed product's ID (the card's link).
    pub product_id: i64,
    /// The reviewed product's name.
    pub product_name: String,
    /// The star fill percentage for the rating.
    pub stars_pct: i64,
    /// The comment excerpt (truncated for the card).
    pub excerpt: String,
    /// The review's date label (JST).
    pub date_label: String,
}

/// Renders `parts/blocks/recent_reviews.html`: the
/// newest publicly displayable reviews (CMS_SPEC §10).
#[derive(Template)]
#[template(path = "storefront/parts/blocks/recent_reviews.html")]
pub struct RecentReviewsBlockView {
    /// The reviews, newest first; empty renders nothing.
    pub items: Vec<RecentReviewItem>,
}

/// Renders `parts/blocks/newsletter.html`: the
/// mail-magazine signup form (CMS_SPEC §10). The form
/// posts to the newsletter endpoint; the view carries
/// only the block's copy.
#[derive(Template)]
#[template(path = "storefront/parts/blocks/newsletter.html")]
pub struct NewsletterBlockView {
    /// The heading (the service substitutes the default
    /// when the block's is empty).
    pub heading: String,
    /// The note under the heading; empty renders none.
    pub note: String,
}

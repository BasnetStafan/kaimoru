//! Page builder rendering (CMS_SPEC §10).
//!
//! Turns a stored block list into storefront HTML. The
//! pipeline mirrors the body pipeline: each block renders
//! through its own template partial; product and category
//! blocks emit the blog shortcode placeholders, and the
//! assembled HTML then goes through the same embed
//! expansion the blog uses — one batch load for every
//! product and category on the page, cards identical to
//! body embeds. Text blocks are Markdown, rendered by the
//! shared body pipeline; the HTML block is the documented
//! exception, rendered raw.
//!
//! A block whose visibility is `none` is skipped by
//! every render in this module except the preview render:
//! [`render_preview`] is the admin editor's looking glass,
//! where a parked block stays visible — dimmed, badged
//! and wrapped in a `data-block-index` element the
//! editor's script links against. Those wrappers and
//! their styles exist only in preview output; the
//! storefront never receives them. Two wrappers ARE
//! storefront markup, deliberately: a block with a
//! non-default design or a device-limited visibility is
//! wrapped in a `pb-design` element carrying the preset
//! classes (see the design wrapper below). Featured-product,
//! category-list, product-grid, latest-posts and
//! recent-reviews blocks emit markers carrying the
//! block's index path (dot-joined inside a group) that
//! [`expand_block_embeds`] replaces after batch loads —
//! the same catalogue batch the blog embeds use, one
//! query per automatic grid feed, one feed read for all
//! post blocks, one for all review blocks. A group
//! renders its children through the same level render,
//! so nesting costs no extra queries.

use askama::Template;

use sqlx::PgPool;

use std::collections::HashMap;

use crate::models::Product;
use crate::models::page_block::{PageBlock, Visibility, parse_blocks, validate_blocks};
use crate::repositories::{
    category_repository, post_repository, product_repository, review_repository,
};
use crate::services::blog_service;
use crate::util::{markdown, shortcode};
use crate::views::storefront::blocks::{
    CategoryListBlockView, CategoryListCardView, ColumnView, ColumnsBlockView, CtaBlockView,
    FaqBlockView, FaqPairView, FeaturedProductBlockView, HeroBlockView, HtmlBlockView,
    ImageBlockView, ImageTextBlockView, LatestPostItem, LatestPostsBlockView, NewsletterBlockView,
    ProductGridBlockView, RecentReviewItem, RecentReviewsBlockView, RichTextBlockView, SlideView,
    SlideshowBlockView, SpacerBlockView,
};
use crate::views::storefront::blog_embed::BlogEmbedCard;

/// Renders the block list to HTML with product/category
/// placeholders still in place (the marked form the blog
/// render cache stores). Hidden blocks are skipped: this
/// is a public render. Synchronous: no database access.
pub fn render_marked(blocks: &[PageBlock]) -> String {
    shortcode::mark_embeds(&render_level(blocks, ""))
}

/// One level of the public render (the top level, or one
/// group's children): hidden blocks skipped, each block
/// in its design wrapper. A block's path — its index at
/// the top level, dot-joined indices inside a group
/// ("2.1" is the second child of the third block) —
/// addresses it for the catalogue markers and the
/// preview's click linkage.
fn render_level(blocks: &[PageBlock], prefix: &str) -> String {
    let mut out = String::new();
    for (index, block) in blocks.iter().enumerate() {
        if block.is_hidden() {
            continue;
        }
        let path = join_path(prefix, index);
        out.push_str(&wrap_design(block, &render_one(block, &path)));
        out.push('\n');
    }
    out
}

/// Joins one level's index onto a block path prefix.
fn join_path(prefix: &str, index: usize) -> String {
    if prefix.is_empty() {
        index.to_string()
    } else {
        format!("{prefix}.{index}")
    }
}

/// Wraps one block's HTML in its design/visibility
/// wrapper when the block carries any non-default
/// presentation: the wrapper is a `pb-design` element
/// whose classes the block stylesheet maps to the
/// background tint, the padding steps, the full-width
/// breakout and the device hiding. An all-default block
/// renders bare — existing pages' HTML is unchanged.
fn wrap_design(block: &PageBlock, inner: &str) -> String {
    let design = block.design();
    let mut classes: Vec<&str> = vec!["pb-design"];
    classes.extend(design.wrapper_classes());
    if let Some(class) = block.visibility().wrapper_class() {
        classes.push(class);
    }
    if classes.len() == 1 {
        return inner.to_string();
    }
    format!("<div class=\"{}\">{inner}</div>", classes.join(" "))
}

/// The preview-only styles: block wrappers, the hidden
/// block's dimming and badge, the selection outline and
/// the invalid-payload note. They travel with preview
/// HTML only — the storefront stylesheet never carries
/// them, because the markup they style is never served
/// publicly.
const PREVIEW_STYLE: &str = "<style>.pb-preview-block{position:relative}.pb-preview-block:not(.pb-preview-block-selected):not(.pb-preview-block-hidden):hover{outline:2px solid rgba(15,118,110,.55);outline-offset:2px;cursor:pointer}.pb-preview-block-hidden{opacity:.45;outline:2px dashed #b3261e;outline-offset:-2px}.pb-preview-hidden-badge{position:absolute;top:6px;right:6px;z-index:2;background:#b3261e;color:#fff;font-size:12px;line-height:1;padding:4px 8px;border-radius:999px}.pb-preview-block-selected{outline:3px solid #0f766e;outline-offset:2px}.pb-preview-error{border:1px solid #b3261e;background:#fdecec;border-radius:8px;padding:16px;margin:16px 0;color:#7a1a14}.pb-preview-error-detail{white-space:pre-line}.pb-preview-device-badge{position:absolute;top:6px;right:6px;z-index:2;background:#8a6d00;color:#fff;font-size:12px;line-height:1;padding:4px 8px;border-radius:999px}.pb-preview-block-deviceoff{opacity:.45;outline:2px dashed #8a6d00;outline-offset:-2px}.pb-preview-block .pb-vis-desktop,.pb-preview-block .pb-vis-mobile{display:block!important}</style>";

/// Renders the block list for the admin preview: every
/// block — hidden ones included, dimmed and badged —
/// wrapped in an element carrying its index path, with
/// product/category placeholders still in place.
/// Synchronous: no database access.
pub fn render_preview_marked(blocks: &[PageBlock]) -> String {
    let mut out = String::from(PREVIEW_STYLE);
    out.push_str(&preview_level(blocks, ""));
    shortcode::mark_embeds(&out)
}

/// One level of the preview render: every block wrapped
/// in its path-addressed preview element, hidden ones
/// dimmed and badged. A group's children render through
/// this same function inside the group's section, so a
/// hidden child stays visible (marked) in the preview
/// exactly like a hidden top-level block.
fn preview_level(blocks: &[PageBlock], prefix: &str) -> String {
    let mut out = String::new();
    for (index, block) in blocks.iter().enumerate() {
        let path = join_path(prefix, index);
        match block.visibility() {
            Visibility::None => {
                out.push_str(&format!(
                    "<div class=\"pb-preview-block pb-preview-block-hidden\" data-block-index=\"{path}\"><span class=\"pb-preview-hidden-badge\">非表示</span>"
                ));
            }
            Visibility::Desktop | Visibility::Mobile => {
                let device = if block.visibility() == Visibility::Desktop {
                    "desktop"
                } else {
                    "mobile"
                };
                out.push_str(&format!(
                    "<div class=\"pb-preview-block\" data-block-index=\"{path}\" data-visibility=\"{device}\"><span class=\"pb-preview-device-badge\">{}</span>",
                    block.visibility().badge_label()
                ));
            }
            Visibility::All => {
                out.push_str(&format!(
                    "<div class=\"pb-preview-block\" data-block-index=\"{path}\">"
                ));
            }
        }
        let inner = match block {
            PageBlock::Group { children, .. } => format!(
                "<section class=\"pb-block pb-group\">{}</section>",
                preview_level(children, &path)
            ),
            _ => render_one(block, &path),
        };
        out.push_str(&wrap_design(block, &inner));
        out.push_str("</div>\n");
    }
    out
}

/// Renders the block list for the admin preview:
/// The marked preview render plus the shared embed
/// expansion, exactly as publishing expands them.
pub async fn render_preview(pool: &PgPool, blocks: &[PageBlock]) -> String {
    let marked = render_preview_marked(blocks);
    let expanded = blog_service::expand_embeds(pool, &marked).await;
    expand_block_embeds(pool, blocks, &expanded).await
}

/// The preview body for an invalid block payload: an
/// inline note in place of the blocks — the preview never
/// fails and never falls back to the body, which would
/// hide that the blocks the operator is editing are
/// broken. The message is form-facing text and is escaped
/// here; it can carry an operator's own URL.
pub fn preview_error_html(message: &str) -> String {
    format!(
        "{PREVIEW_STYLE}<div class=\"pb-preview-error\" role=\"alert\"><p>ブロックにエラーがあるため、プレビューを表示できません。</p><p class=\"pb-preview-error-detail\">{}</p></div>",
        crate::util::xml::escape_xml(message)
    )
}

/// A resolved admin-preview body: the HTML to serve and
/// whether it is a block render — the preview page links
/// the block stylesheet exactly when a published builder
/// page would.
pub struct PreviewBody {
    /// The body HTML.
    pub html: String,
    /// Whether the HTML is a builder block render.
    pub renders_blocks: bool,
}

/// Resolves an admin preview's `blocks` payload to the
/// body the preview serves: `None` when the payload
/// carries no blocks (the preview then renders the body,
/// as it did before blocks existed); the preview render
/// for a valid list; the error note for a payload that
/// fails to parse or validate. Shared by both preview
/// handlers (content pages and blog posts).
pub async fn preview_body(pool: &PgPool, raw: &str) -> Option<PreviewBody> {
    if raw.trim().is_empty() {
        return None;
    }
    match parse_blocks(raw).and_then(|blocks| validate_blocks(&blocks)) {
        Ok(blocks) if !blocks.is_empty() => Some(PreviewBody {
            html: render_preview(pool, &blocks).await,
            renders_blocks: true,
        }),
        Ok(_) => None,
        Err(message) => Some(PreviewBody {
            html: preview_error_html(&message),
            renders_blocks: false,
        }),
    }
}

/// Renders the block list to final storefront HTML:
/// The marked public render plus the shared embed expansion.
pub async fn render(pool: &PgPool, blocks: &[PageBlock]) -> String {
    let marked = render_marked(blocks);
    let expanded = blog_service::expand_embeds(pool, &marked).await;
    expand_block_embeds(pool, blocks, &expanded).await
}

/// The block-embed markers the single-block render emits for the
/// two catalogue-backed block types: the block's index
/// path is all they carry — the expansion resolves the
/// block from the same list, so a marker can never name
/// a product or category the block does not.
fn featured_marker(path: &str) -> String {
    format!("<!--pb-featured:{path}-->")
}

/// The product-grid marker for the block at `path`.
fn grid_marker(path: &str) -> String {
    format!("<!--pb-grid:{path}-->")
}

/// The latest-posts marker for the block at `path`.
fn posts_marker(path: &str) -> String {
    format!("<!--pb-posts:{path}-->")
}

/// The recent-reviews marker for the block at `path`.
fn reviews_marker(path: &str) -> String {
    format!("<!--pb-reviews:{path}-->")
}

/// See the marker constructors above.
fn catlist_marker(path: &str) -> String {
    format!("<!--pb-catlist:{path}-->")
}

/// Finds every block-embed marker of one kind in `html`,
/// as (block path, marker text) pairs. A path is one
/// index, or dot-joined indices for a block inside a
/// group; anything else is not a marker this module
/// emitted and is left alone.
fn block_markers(html: &str, kind: &str) -> Vec<(String, String)> {
    let prefix = format!("<!--pb-{kind}:");
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find(&prefix) {
        let after = &rest[at + prefix.len()..];
        let Some(end) = after.find("-->") else {
            break;
        };
        let path = &after[..end];
        if !path.is_empty()
            && path
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        {
            out.push((path.to_string(), format!("{prefix}{path}-->")));
        }
        rest = &after[end + 3..];
    }
    out
}

/// Resolves a block path against a block list: the
/// first segment indexes the list, each further segment
/// indexes the previous block's children.
fn block_at_path<'a>(blocks: &'a [PageBlock], path: &str) -> Option<&'a PageBlock> {
    let mut segments = path.split('.');
    let first: usize = segments.next()?.parse().ok()?;
    let mut block = blocks.get(first)?;
    for segment in segments {
        let index: usize = segment.parse().ok()?;
        block = block.children().get(index)?;
    }
    Some(block)
}

/// Expands the featured-product and category-list
/// markers in rendered block HTML: one batch load for
/// every featured product, one for every picked
/// category and one for their representative images —
/// the blog embeds' no-N+1 shape. A missing or
/// non-public target renders nothing (the no-oracle
/// rule); a catalogue failure logs and strips the
/// markers, keeping the page.
pub async fn expand_block_embeds(pool: &PgPool, blocks: &[PageBlock], html: &str) -> String {
    if !html.contains("<!--pb-") {
        return html.to_string();
    }
    let featured = block_markers(html, "featured");
    let catlists = block_markers(html, "catlist");
    let grids = block_markers(html, "grid");
    let post_markers = block_markers(html, "posts");
    let review_markers = block_markers(html, "reviews");
    if featured.is_empty()
        && catlists.is_empty()
        && grids.is_empty()
        && post_markers.is_empty()
        && review_markers.is_empty()
    {
        return html.to_string();
    }
    let strip = |html: &str| {
        let mut out = html.to_string();
        for (_, marker) in featured
            .iter()
            .chain(catlists.iter())
            .chain(grids.iter())
            .chain(post_markers.iter())
            .chain(review_markers.iter())
        {
            out = out.replace(marker, "");
        }
        out
    };
    // Featured products: one batch load.
    let mut products: HashMap<i64, Product> = HashMap::new();
    if !featured.is_empty() {
        let ids: Vec<i64> = featured
            .iter()
            .filter_map(|(path, _)| match block_at_path(blocks, path) {
                Some(PageBlock::FeaturedProduct { product_id, .. }) => Some(*product_id),
                _ => None,
            })
            .collect();
        match product_repository::catalog_products(pool, &ids).await {
            Ok(rows) => products = rows.into_iter().map(|p| (p.id, p)).collect(),
            Err(e) => {
                tracing::error!("block featured product load failed: {e}");
                return strip(html);
            }
        }
    }
    // Category lists: the picked categories, then their
    // representative images via the showcase load keyed
    // by category name (the category page's predicate).
    let mut catlist_cards: HashMap<String, Vec<CategoryListCardView>> = HashMap::new();
    if !catlists.is_empty() {
        let ids: Vec<i64> = catlists
            .iter()
            .flat_map(|(path, _)| match block_at_path(blocks, path) {
                Some(PageBlock::CategoryList { category_ids, .. }) => category_ids.clone(),
                _ => Vec::new(),
            })
            .collect();
        let categories = match category_repository::find_active_by_ids(pool, &ids).await {
            Ok(rows) => rows
                .into_iter()
                .map(|c| (c.id, c))
                .collect::<HashMap<_, _>>(),
            Err(e) => {
                tracing::error!("block category list load failed: {e}");
                return strip(html);
            }
        };
        let names: Vec<String> = categories.values().map(|c| c.name.clone()).collect();
        let thumbs = match product_repository::catalog_products_for_categories(pool, &names).await {
            Ok(rows) => {
                let mut first: HashMap<String, String> = HashMap::new();
                for product in rows {
                    first
                        .entry(product.category.clone())
                        .or_insert_with(|| product.thumb_image_path());
                }
                first
            }
            Err(e) => {
                tracing::error!("block category list image load failed: {e}");
                return strip(html);
            }
        };
        for (path, _) in &catlists {
            let Some(PageBlock::CategoryList { category_ids, .. }) = block_at_path(blocks, path)
            else {
                continue;
            };
            let cards: Vec<CategoryListCardView> = category_ids
                .iter()
                .filter_map(|id| categories.get(id))
                .map(|category| CategoryListCardView {
                    name: category.name.clone(),
                    image_path: thumbs.get(&category.name).cloned().unwrap_or_default(),
                })
                .collect();
            catlist_cards.insert(path.clone(), cards);
        }
    }
    let mut out = html.to_string();
    for (path, marker) in &featured {
        let replacement = match block_at_path(blocks, path) {
            Some(PageBlock::FeaturedProduct {
                product_id,
                description,
                ..
            }) => products
                .get(product_id)
                .map(|product| render_featured(product, description))
                .unwrap_or_default(),
            _ => String::new(),
        };
        out = out.replace(marker, &replacement);
    }
    for (path, marker) in &catlists {
        let replacement = catlist_cards
            .get(path)
            .filter(|cards| !cards.is_empty())
            .map(|cards| {
                CategoryListBlockView {
                    cards: cards.clone(),
                }
                .render()
                .unwrap_or_default()
            })
            .unwrap_or_default();
        out = out.replace(marker, &replacement);
    }

    // Product grids (CMS_SPEC §10): manual picks resolve
    // through the one catalogue batch the blog embeds
    // use; each automatic feed — keyed by (source,
    // count) — costs one query no matter how many grids
    // ask for it.
    if !grids.is_empty() {
        let mut manual_ids: Vec<i64> = Vec::new();
        let mut feeds: Vec<(String, i64)> = Vec::new();
        for (path, _) in &grids {
            if let Some(PageBlock::ProductGrid {
                source,
                count,
                product_ids,
                ..
            }) = block_at_path(blocks, path)
            {
                if source == "manual" {
                    manual_ids.extend(product_ids.iter().copied());
                } else {
                    let key = (source.clone(), *count);
                    if !feeds.contains(&key) {
                        feeds.push(key);
                    }
                }
            }
        }
        let manual_products: HashMap<i64, Product> = if manual_ids.is_empty() {
            HashMap::new()
        } else {
            match product_repository::catalog_products(pool, &manual_ids).await {
                Ok(rows) => rows.into_iter().map(|row| (row.id, row)).collect(),
                Err(e) => {
                    tracing::error!("block grid product load failed: {e}");
                    HashMap::new()
                }
            }
        };
        let mut feed_products: HashMap<(String, i64), Vec<Product>> = HashMap::new();
        for (source, count) in &feeds {
            let loaded = if source == "ranking" {
                product_repository::find_ranking(pool, *count).await
            } else {
                product_repository::find_new_arrivals(pool, *count).await
            };
            match loaded {
                Ok(rows) => {
                    feed_products.insert((source.clone(), *count), rows);
                }
                Err(e) => {
                    tracing::error!("block grid feed load failed: {e}");
                }
            }
        }
        for (path, marker) in &grids {
            let replacement = match block_at_path(blocks, path) {
                Some(PageBlock::ProductGrid {
                    source,
                    count,
                    product_ids,
                    ..
                }) => {
                    let picked: Vec<&Product> = if source == "manual" {
                        product_ids
                            .iter()
                            .filter_map(|id| manual_products.get(id))
                            .collect()
                    } else {
                        feed_products
                            .get(&(source.clone(), *count))
                            .map(|rows| rows.iter().collect())
                            .unwrap_or_default()
                    };
                    if picked.is_empty() {
                        String::new()
                    } else {
                        ProductGridBlockView {
                            cards: picked
                                .iter()
                                .map(|product| BlogEmbedCard::new((*product).clone()))
                                .collect(),
                        }
                        .render()
                        .unwrap_or_default()
                    }
                }
                _ => String::new(),
            };
            out = out.replace(marker, &replacement);
        }
    }

    // Latest posts: one feed read at the largest count
    // any block asks for; each block slices its share.
    if !post_markers.is_empty() {
        let max_count = post_markers
            .iter()
            .filter_map(|(path, _)| match block_at_path(blocks, path) {
                Some(PageBlock::LatestPosts { count, .. }) => Some(*count),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        let posts = match post_repository::list_live_for_feed(pool, max_count).await {
            Ok(rows) => rows,
            Err(e) => {
                tracing::error!("block posts load failed: {e}");
                Vec::new()
            }
        };
        for (path, marker) in &post_markers {
            let replacement = match block_at_path(blocks, path) {
                Some(PageBlock::LatestPosts { count, .. }) => {
                    let items: Vec<LatestPostItem> = posts
                        .iter()
                        .take(usize::try_from(*count).unwrap_or(0))
                        .map(|view| LatestPostItem {
                            slug: view.post.slug.clone(),
                            title: view.post.title.clone(),
                            cover_thumb_path: view.post.cover_thumb_path(),
                            excerpt: view.post.excerpt_or_derived(),
                            published_label: view.post.published_label(),
                        })
                        .collect();
                    if items.is_empty() {
                        String::new()
                    } else {
                        LatestPostsBlockView { items }.render().unwrap_or_default()
                    }
                }
                _ => String::new(),
            };
            out = out.replace(marker, &replacement);
        }
    }

    // Recent reviews: the same one-read-then-slice shape.
    if !review_markers.is_empty() {
        let max_count = review_markers
            .iter()
            .filter_map(|(path, _)| match block_at_path(blocks, path) {
                Some(PageBlock::RecentReviews { count, .. }) => Some(*count),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        let reviews = match review_repository::find_recent_public(pool, max_count).await {
            Ok(rows) => rows,
            Err(e) => {
                tracing::error!("block reviews load failed: {e}");
                Vec::new()
            }
        };
        for (path, marker) in &review_markers {
            let replacement = match block_at_path(blocks, path) {
                Some(PageBlock::RecentReviews { count, .. }) => {
                    let items: Vec<RecentReviewItem> = reviews
                        .iter()
                        .take(usize::try_from(*count).unwrap_or(0))
                        .map(|review| RecentReviewItem {
                            product_id: review.product_id,
                            product_name: review.product_name.clone(),
                            stars_pct: crate::models::review::stars_fill_percent(review.rating),
                            excerpt: excerpt_of(&review.comment),
                            date_label: crate::models::jst::jst_date_label(review.created_at),
                        })
                        .collect();
                    if items.is_empty() {
                        String::new()
                    } else {
                        RecentReviewsBlockView { items }
                            .render()
                            .unwrap_or_default()
                    }
                }
                _ => String::new(),
            };
            out = out.replace(marker, &replacement);
        }
    }
    out
}

/// A review comment's card excerpt: the first
/// [`REVIEW_EXCERPT_CHARS`] characters, with an ellipsis
/// when the comment runs longer. Character-based, so a
/// multi-byte comment never splits mid-character.
fn excerpt_of(comment: &str) -> String {
    let trimmed = comment.trim();
    if trimmed.chars().count() <= REVIEW_EXCERPT_CHARS {
        return trimmed.to_string();
    }
    let head: String = trimmed.chars().take(REVIEW_EXCERPT_CHARS).collect();
    format!("{head}…")
}

/// How many characters of a review comment a
/// 最新レビュー card shows.
const REVIEW_EXCERPT_CHARS: usize = 120;

/// Renders one featured product at feature size; the
/// description is the product's own when it carries
/// one, else the block's manual text. A render failure
/// degrades to no block, like a missing product.
fn render_featured(product: &Product, manual_description: &str) -> String {
    let description = if product.description.trim().is_empty() {
        manual_description.to_string()
    } else {
        product.description.clone()
    };
    let view = FeaturedProductBlockView {
        card: BlogEmbedCard::new(product.clone()),
        description,
    };
    match view.render() {
        Ok(html) => html,
        Err(e) => {
            tracing::error!("featured product block render failed: {e}");
            String::new()
        }
    }
}

/// A text block's body through the shared body pipeline:
/// Markdown source rendered exactly as a Markdown body.
fn body_html(body: &str) -> String {
    markdown::render_markdown(body)
}

/// One block's HTML (placeholders not yet marked). The
/// block's path rides along for the two catalogue-backed
/// types, whose markers carry it (see
/// [`expand_block_embeds`]), and for a group, whose
/// children render through [`render_level`] under it.
fn render_one(block: &PageBlock, path: &str) -> String {
    match block {
        PageBlock::Hero {
            headline,
            subtext,
            image_path,
            cta_label,
            cta_url,
            ..
        } => HeroBlockView {
            headline: headline.clone(),
            subtext: subtext.clone(),
            image_path: image_path.clone(),
            cta_label: cta_label.clone(),
            cta_url: cta_url.clone(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::RichText { body, .. } => RichTextBlockView {
            html: body_html(body),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Image {
            image_path,
            caption,
            alt,
            link_url,
            ..
        } => ImageBlockView {
            image_path: image_path.clone(),
            caption: caption.clone(),
            alt: if alt.is_empty() {
                caption.clone()
            } else {
                alt.clone()
            },
            link_url: link_url.clone(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::ImageText {
            image_path,
            headline,
            body,
            image_side,
            ..
        } => ImageTextBlockView {
            image_path: image_path.clone(),
            image_right: image_side == "right",
            headline: headline.clone(),
            body_html: body_html(body),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Product { product_id, .. } => format!(
            "<section class=\"pb-block pb-product\">{}</section>",
            shortcode::placeholder(shortcode::EmbedKind::Product, *product_id)
        ),
        PageBlock::Category { category_id, .. } => format!(
            "<section class=\"pb-block pb-category\">{}</section>",
            shortcode::placeholder(shortcode::EmbedKind::Category, *category_id)
        ),
        PageBlock::Cta {
            text,
            button_label,
            button_url,
            ..
        } => CtaBlockView {
            text: text.clone(),
            button_label: button_label.clone(),
            button_url: button_url.clone(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Faq { items, .. } => FaqBlockView {
            items: items
                .iter()
                .map(|item| FaqPairView {
                    question: item.question.clone(),
                    answer_html: body_html(&item.answer),
                })
                .collect(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Spacer { style, .. } => SpacerBlockView {
            divider: style == "divider",
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Html { html, .. } => HtmlBlockView { html: html.clone() }
            .render()
            .unwrap_or_default(),
        PageBlock::Slideshow { slides, .. } => SlideshowBlockView {
            slides: slides
                .iter()
                .map(|slide| SlideView {
                    image_path: slide.image_path.clone(),
                    caption: slide.caption.clone(),
                })
                .collect(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::FeaturedProduct { .. } => featured_marker(path),
        PageBlock::Columns { items, .. } => ColumnsBlockView {
            items: items
                .iter()
                .map(|item| ColumnView {
                    title: item.title.clone(),
                    text_html: body_html(&item.text),
                    image_path: item.image_path.clone(),
                    link_url: item.link_url.clone(),
                })
                .collect(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::CategoryList { .. } => catlist_marker(path),
        PageBlock::ProductGrid { .. } => grid_marker(path),
        PageBlock::LatestPosts { .. } => posts_marker(path),
        PageBlock::RecentReviews { .. } => reviews_marker(path),
        PageBlock::Newsletter { heading, note, .. } => NewsletterBlockView {
            heading: if heading.is_empty() {
                "メールマガジン登録".to_string()
            } else {
                heading.clone()
            },
            note: note.clone(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Group { children, .. } => format!(
            "<section class=\"pb-block pb-group\">{}</section>",
            render_level(children, path)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::page_block::{BlockDesign, FaqItem, Visibility};

    #[test]
    fn feed_blocks_emit_their_markers() {
        let html = render_marked(&[
            PageBlock::ProductGrid {
                source: "newest".to_string(),
                count: 8,
                product_ids: Vec::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::LatestPosts {
                count: 3,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::RecentReviews {
                count: 3,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
        ]);
        assert!(html.contains("<!--pb-grid:0-->"), "{html}");
        assert!(html.contains("<!--pb-posts:1-->"), "{html}");
        assert!(html.contains("<!--pb-reviews:2-->"), "{html}");
    }

    #[test]
    fn newsletter_block_renders_the_form_with_default_heading() {
        let html = render_marked(&[PageBlock::Newsletter {
            heading: String::new(),
            note: String::new(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains("メールマガジン登録"));
        assert!(html.contains(r#"action="/newsletter/subscribe""#));
        assert!(html.contains(r#"name="email""#));
    }

    #[test]
    fn review_excerpt_truncates_on_a_character_boundary() {
        let short = excerpt_of("  良い商品でした  ");
        assert_eq!(short, "良い商品でした");
        let long = "あ".repeat(200);
        let cut = excerpt_of(&long);
        assert_eq!(cut.chars().count(), 121);
        assert!(cut.ends_with('…'));
    }

    #[test]
    fn hero_renders_headline_and_cta() {
        let html = render_marked(&[PageBlock::Hero {
            headline: "春のセール".to_string(),
            subtext: String::new(),
            image_path: String::new(),
            cta_label: "見る".to_string(),
            cta_url: "/products".to_string(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains("春のセール"));
        assert!(html.contains("href=\"/products\""));
    }

    #[test]
    fn product_block_emits_the_embed_placeholder() {
        let html = render_marked(&[PageBlock::Product {
            product_id: 7,
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains(&shortcode::placeholder(shortcode::EmbedKind::Product, 7)));
    }

    #[test]
    fn html_block_passes_through_verbatim() {
        let raw = "<div class=\"custom-x\"><a href=\"/sale\">SALE</a></div>";
        let html = render_marked(&[PageBlock::Html {
            html: raw.to_string(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains(raw));
    }

    #[test]
    fn faq_renders_pairs_as_details() {
        let html = render_marked(&[PageBlock::Faq {
            items: vec![FaqItem {
                question: "送料は？".to_string(),
                answer: "全国一律です。".to_string(),
            }],
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains("<details"));
        assert!(html.contains("送料は？"));
        assert!(html.contains("全国一律です。"));
    }

    #[test]
    fn render_marked_skips_hidden_blocks() {
        let html = render_marked(&[
            PageBlock::RichText {
                body: "見える段落".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::RichText {
                body: "隠れた段落".to_string(),
                visibility: Visibility::None,
                design: BlockDesign::default(),
            },
        ]);
        assert!(html.contains("見える段落"));
        assert!(!html.contains("隠れた段落"));
    }

    #[test]
    fn preview_marked_wraps_blocks_and_marks_hidden() {
        let html = render_preview_marked(&[
            PageBlock::RichText {
                body: "見える段落".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::RichText {
                body: "隠れた段落".to_string(),
                visibility: Visibility::None,
                design: BlockDesign::default(),
            },
        ]);
        // Both blocks render in the preview, each wrapped
        // with its list index; only the hidden one carries
        // the hidden styling and the badge.
        assert!(html.contains("見える段落"));
        assert!(html.contains("隠れた段落"));
        assert!(html.contains("data-block-index=\"0\""));
        assert!(html.contains("data-block-index=\"1\""));
        assert!(html.contains("pb-preview-block-hidden"));
        assert!(html.contains("非表示"));
        assert_eq!(
            html.matches("pb-preview-block pb-preview-block-hidden")
                .count(),
            1
        );
    }

    #[test]
    fn preview_error_note_escapes_the_message() {
        let html = preview_error_html("リンク「<script>」は使用できません");
        assert!(html.contains("pb-preview-error"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
    }

    #[test]
    fn rich_text_uses_the_body_pipeline() {
        let html = render_marked(&[PageBlock::RichText {
            body: "**太字**".to_string(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains("<strong>太字</strong>"));
    }
    #[test]
    fn design_wrapper_carries_the_preset_classes() {
        let design = BlockDesign {
            bg: crate::models::page_block::BlockBackground::Muted,
            pad_top: crate::models::page_block::PadStep::Large,
            width: crate::models::page_block::BlockWidth::Full,
            ..BlockDesign::default()
        };
        let html = render_marked(&[PageBlock::RichText {
            body: "本文".to_string(),
            visibility: Visibility::All,
            design,
        }]);
        assert!(html.contains("pb-design pb-bg-muted pb-pt-l pb-full"));
        // An all-default block renders bare: no wrapper.
        let bare = render_marked(&[PageBlock::RichText {
            body: "本文".to_string(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }]);
        assert!(!bare.contains("pb-design"));
    }

    #[test]
    fn device_visibility_wraps_but_none_is_skipped() {
        let html = render_marked(&[PageBlock::RichText {
            body: "モバイルだけ".to_string(),
            visibility: Visibility::Mobile,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains("pb-vis-mobile"));
        assert!(html.contains("モバイルだけ"));
        let gone = render_marked(&[PageBlock::RichText {
            body: "消える".to_string(),
            visibility: Visibility::None,
            design: BlockDesign::default(),
        }]);
        assert!(!gone.contains("消える"));
    }

    #[test]
    fn new_types_render_and_emit_markers() {
        let html = render_marked(&[
            PageBlock::Slideshow {
                slides: vec![
                    crate::models::page_block::SlideItem {
                        image_path: "/static/images/uploads/a.png".to_string(),
                        caption: "一枚目".to_string(),
                    },
                    crate::models::page_block::SlideItem {
                        image_path: "/static/images/uploads/b.png".to_string(),
                        caption: String::new(),
                    },
                ],
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::FeaturedProduct {
                product_id: 9,
                description: String::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::CategoryList {
                category_ids: vec![3],
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
        ]);
        assert!(html.contains("pb-slideshow"));
        assert!(html.contains("一枚目"));
        assert!(html.contains("<!--pb-featured:1-->"));
        assert!(html.contains("<!--pb-catlist:2-->"));
    }

    #[test]
    fn preview_marks_device_limited_blocks() {
        let html = render_preview_marked(&[PageBlock::RichText {
            body: "PCだけ".to_string(),
            visibility: Visibility::Desktop,
            design: BlockDesign::default(),
        }]);
        assert!(html.contains("data-visibility=\"desktop\""));
        assert!(html.contains("PCのみ"));
        assert!(html.contains("PCだけ"));
    }

    /// A rich-text leaf for the group rendering tests.
    fn leaf(body: &str, visibility: Visibility) -> PageBlock {
        PageBlock::RichText {
            body: body.to_string(),
            visibility,
            design: BlockDesign::default(),
        }
    }

    /// A group wrapping the given children.
    fn group(children: Vec<PageBlock>) -> PageBlock {
        PageBlock::Group {
            children,
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }
    }

    #[test]
    fn a_group_renders_its_children_in_order_and_skips_hidden() {
        let blocks = vec![group(vec![
            leaf("子A", Visibility::All),
            leaf("隠し子", Visibility::None),
            leaf("子B", Visibility::All),
        ])];
        let html = render_marked(&blocks);
        assert!(html.contains("pb-group"), "{html}");
        assert!(html.contains("子A") && html.contains("子B"));
        assert!(!html.contains("隠し子"));
        assert!(html.find("子A").unwrap() < html.find("子B").unwrap());
        // A hidden group renders nothing at all.
        let hidden = vec![PageBlock::Group {
            children: vec![leaf("子", Visibility::All)],
            visibility: Visibility::None,
            design: BlockDesign::default(),
        }];
        assert_eq!(render_marked(&hidden), "");
    }

    #[test]
    fn markers_inside_a_group_carry_the_child_path() {
        let blocks = vec![group(vec![PageBlock::FeaturedProduct {
            product_id: 7,
            description: String::new(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }])];
        let html = render_marked(&blocks);
        assert!(html.contains("<!--pb-featured:0.0-->"), "{html}");
        let found = block_markers(&html, "featured");
        assert_eq!(
            found,
            vec![("0.0".to_string(), "<!--pb-featured:0.0-->".to_string())]
        );
        assert!(matches!(
            block_at_path(&blocks, "0.0"),
            Some(PageBlock::FeaturedProduct { product_id: 7, .. })
        ));
        assert!(block_at_path(&blocks, "0.1").is_none());
        assert!(block_at_path(&blocks, "x").is_none());
    }

    #[test]
    fn the_preview_addresses_children_by_path() {
        let blocks = vec![
            leaf("親の前", Visibility::All),
            group(vec![
                leaf("子A", Visibility::All),
                leaf("隠し子", Visibility::None),
            ]),
        ];
        let html = render_preview_marked(&blocks);
        assert!(html.contains(r#"data-block-index="1""#), "{html}");
        assert!(html.contains(r#"data-block-index="1.0""#), "{html}");
        assert!(html.contains(r#"data-block-index="1.1""#), "{html}");
        // The hidden child is present (marked) in the
        // preview, unlike the public render.
        assert!(html.contains("隠し子"));
    }
}

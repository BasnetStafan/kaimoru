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

use askama::Template;

use sqlx::PgPool;

use crate::models::page_block::PageBlock;
use crate::services::blog_service;
use crate::util::{markdown, shortcode};
use crate::views::storefront::blocks::{
    CtaBlockView, FaqBlockView, FaqPairView, HeroBlockView, HtmlBlockView, ImageBlockView,
    ImageTextBlockView, RichTextBlockView, SpacerBlockView,
};

/// Renders the block list to HTML with product/category
/// placeholders still in place (the marked form the blog
/// render cache stores). Synchronous: no database access.
pub fn render_marked(blocks: &[PageBlock]) -> String {
    let mut out = String::new();
    for block in blocks {
        out.push_str(&render_one(block));
        out.push('\n');
    }
    shortcode::mark_embeds(&out)
}

/// Renders the block list to final storefront HTML:
/// [`render_marked`] plus the shared embed expansion.
pub async fn render(pool: &PgPool, blocks: &[PageBlock]) -> String {
    blog_service::expand_embeds(pool, &render_marked(blocks)).await
}

/// A text block's body through the shared body pipeline:
/// Markdown source rendered exactly as a Markdown body.
fn body_html(body: &str) -> String {
    markdown::render_markdown(body)
}

/// One block's HTML (placeholders not yet marked).
fn render_one(block: &PageBlock) -> String {
    match block {
        PageBlock::Hero {
            headline,
            subtext,
            image_path,
            cta_label,
            cta_url,
        } => HeroBlockView {
            headline: headline.clone(),
            subtext: subtext.clone(),
            image_path: image_path.clone(),
            cta_label: cta_label.clone(),
            cta_url: cta_url.clone(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::RichText { body } => RichTextBlockView {
            html: body_html(body),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Image {
            image_path,
            caption,
            alt,
            link_url,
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
        } => ImageTextBlockView {
            image_path: image_path.clone(),
            image_right: image_side == "right",
            headline: headline.clone(),
            body_html: body_html(body),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Product { product_id } => format!(
            "<section class=\"pb-block pb-product\">{}</section>",
            shortcode::placeholder(shortcode::EmbedKind::Product, *product_id)
        ),
        PageBlock::Category { category_id } => format!(
            "<section class=\"pb-block pb-category\">{}</section>",
            shortcode::placeholder(shortcode::EmbedKind::Category, *category_id)
        ),
        PageBlock::Cta {
            text,
            button_label,
            button_url,
        } => CtaBlockView {
            text: text.clone(),
            button_label: button_label.clone(),
            button_url: button_url.clone(),
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Faq { items } => FaqBlockView {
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
        PageBlock::Spacer { style } => SpacerBlockView {
            divider: style == "divider",
        }
        .render()
        .unwrap_or_default(),
        PageBlock::Html { html } => HtmlBlockView { html: html.clone() }
            .render()
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::page_block::FaqItem;

    #[test]
    fn hero_renders_headline_and_cta() {
        let html = render_marked(&[PageBlock::Hero {
            headline: "春のセール".to_string(),
            subtext: String::new(),
            image_path: String::new(),
            cta_label: "見る".to_string(),
            cta_url: "/products".to_string(),
        }]);
        assert!(html.contains("春のセール"));
        assert!(html.contains("href=\"/products\""));
    }

    #[test]
    fn product_block_emits_the_embed_placeholder() {
        let html = render_marked(&[PageBlock::Product { product_id: 7 }]);
        assert!(html.contains(&shortcode::placeholder(shortcode::EmbedKind::Product, 7)));
    }

    #[test]
    fn html_block_passes_through_verbatim() {
        let raw = "<div class=\"custom-x\"><a href=\"/sale\">SALE</a></div>";
        let html = render_marked(&[PageBlock::Html {
            html: raw.to_string(),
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
        }]);
        assert!(html.contains("<details"));
        assert!(html.contains("送料は？"));
        assert!(html.contains("全国一律です。"));
    }

    #[test]
    fn rich_text_uses_the_body_pipeline() {
        let html = render_marked(&[PageBlock::RichText {
            body: "**太字**".to_string(),
        }]);
        assert!(html.contains("<strong>太字</strong>"));
    }
}

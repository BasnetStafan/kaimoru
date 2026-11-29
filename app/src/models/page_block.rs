//! Page builder blocks (CMS_SPEC §10).
//!
//! A content page or blog post may carry a list of typed
//! blocks beside its free-form body. The list is stored as
//! a JSON array in the item's `blocks` column and parsed
//! into [`PageBlock`] here — the one definition of the
//! block shapes, their field limits and their validation,
//! shared by both admin services, both render paths and
//! the excerpt derivation.
//!
//! Validation is fail-closed and total: a payload that
//! does not parse, names an unknown type, or breaks a
//! field rule is refused whole as one form error — a save
//! never stores a half-valid list and never silently
//! drops a block. The `html` block is the deliberate
//! exception to the sanitising discipline: its content is
//! stored and rendered exactly as written, by the owner's
//! explicit decision (CMS_SPEC §10) — every other block's
//! text is escaped or Markdown-rendered as its type says.

use serde::{Deserialize, Serialize};

use crate::util::markdown;

/// Most blocks one item may carry: a page is a page, not
/// a database — and the editor stays usable.
pub const MAX_BLOCKS: usize = 30;
/// Most question/answer pairs in one FAQ block.
pub const MAX_FAQ_ITEMS: usize = 20;
/// Character cap for a hero headline and an image-text
/// headline.
pub const HEADLINE_MAX_CHARS: usize = 120;
/// Character cap for a hero subtext and a CTA banner text.
pub const TEXT_MAX_CHARS: usize = 300;
/// Character cap for a rich-text or image-text body
/// (Markdown source).
pub const BLOCK_BODY_MAX_CHARS: usize = 20_000;
/// Character cap for the raw HTML block — the body limit's
/// builder share, chosen so one block cannot dwarf the
/// item's own 50,000-character body budget.
pub const HTML_MAX_CHARS: usize = 20_000;
/// Character cap for a caption, a FAQ question, an alt
/// text and a CTA button label's companions (see each
/// check).
pub const SHORT_TEXT_MAX_CHARS: usize = 200;
/// Character cap for a FAQ answer (Markdown source).
pub const ANSWER_MAX_CHARS: usize = 1_000;
/// Character cap for a button label.
pub const LABEL_MAX_CHARS: usize = 40;

/// The block type keys with their Japanese editor labels,
/// in picker order. The editor's type picker and the
/// block headings read this one list.
pub const BLOCK_TYPES: &[(&str, &str)] = &[
    ("hero", "ヒーロー"),
    ("rich_text", "テキスト"),
    ("image", "画像"),
    ("image_text", "画像＋テキスト"),
    ("product", "商品"),
    ("category", "カテゴリ"),
    ("cta", "CTAバナー"),
    ("faq", "よくある質問"),
    ("spacer", "余白・区切り"),
    ("html", "HTML（そのまま表示）"),
];

/// One question/answer pair of a [`PageBlock::Faq`]: the
/// question is plain text (escaped at render), the answer
/// is Markdown source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaqItem {
    /// The question, plain text.
    pub question: String,
    /// The answer, Markdown source.
    pub answer: String,
}

/// One builder block. Serialised as a JSON object with a
/// `type` tag; the storage form is the canonical
/// re-serialisation of the parsed value, so what is
/// stored is exactly what validation saw.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PageBlock {
    /// A lead visual: headline, optional subtext, optional
    /// uploaded image, optional call-to-action button.
    Hero {
        /// The headline (required).
        headline: String,
        /// Supporting line under the headline.
        #[serde(default)]
        subtext: String,
        /// Uploaded image path (`/static/images/uploads/…`).
        #[serde(default)]
        image_path: String,
        /// Button label; the button renders only with a URL.
        #[serde(default)]
        cta_label: String,
        /// Button destination (the shared URL allowlist).
        #[serde(default)]
        cta_url: String,
    },
    /// Free text in Markdown — the body discipline,
    /// block-sized. Embed shortcodes work here as they do
    /// in a landing body.
    RichText {
        /// Markdown source.
        #[serde(default)]
        body: String,
    },
    /// One uploaded image with an optional caption and an
    /// optional link around it.
    Image {
        /// Uploaded image path (required).
        image_path: String,
        /// Caption under the image.
        #[serde(default)]
        caption: String,
        /// Alt text; the caption serves when empty.
        #[serde(default)]
        alt: String,
        /// Optional link destination for the image.
        #[serde(default)]
        link_url: String,
    },
    /// A two-column pairing of an uploaded image and
    /// Markdown text with a headline.
    ImageText {
        /// Uploaded image path (required).
        image_path: String,
        /// The column's headline.
        #[serde(default)]
        headline: String,
        /// Markdown source.
        #[serde(default)]
        body: String,
        /// Which side the image sits on: `left` or `right`.
        #[serde(default)]
        image_side: String,
    },
    /// One product showcase — the blog embed's card,
    /// rendered by the same expansion, so purchasability,
    /// stock states and CSRF behaviour are identical.
    Product {
        /// The product's ID.
        product_id: i64,
    },
    /// One category showcase — the blog embed's grid,
    /// same expansion as [`PageBlock::Product`].
    Category {
        /// The (product) category's ID.
        category_id: i64,
    },
    /// A banner line with one button.
    Cta {
        /// The banner's line of text.
        #[serde(default)]
        text: String,
        /// Button label (required).
        button_label: String,
        /// Button destination (required, allowlisted).
        button_url: String,
    },
    /// Question/answer pairs, an accordion on the
    /// storefront.
    Faq {
        /// The pairs, in display order.
        #[serde(default)]
        items: Vec<FaqItem>,
    },
    /// Vertical room, or a rule: `space` or `divider`.
    Spacer {
        /// `space` (room only) or `divider` (a rule).
        #[serde(default)]
        style: String,
    },
    /// Raw HTML, rendered exactly as written — the
    /// owner's explicit exception to the sanitising
    /// discipline (see the module doc). Size-capped like
    /// every other field; the content itself is not
    /// inspected.
    Html {
        /// The HTML source, verbatim.
        #[serde(default)]
        html: String,
    },
}

impl PageBlock {
    /// The block's type key (its editor heading and its
    /// serialised `type` tag).
    pub fn type_key(&self) -> &'static str {
        match self {
            PageBlock::Hero { .. } => "hero",
            PageBlock::RichText { .. } => "rich_text",
            PageBlock::Image { .. } => "image",
            PageBlock::ImageText { .. } => "image_text",
            PageBlock::Product { .. } => "product",
            PageBlock::Category { .. } => "category",
            PageBlock::Cta { .. } => "cta",
            PageBlock::Faq { .. } => "faq",
            PageBlock::Spacer { .. } => "spacer",
            PageBlock::Html { .. } => "html",
        }
    }

    /// The block type's Japanese editor label.
    pub fn type_label(&self) -> &'static str {
        type_label(self.type_key())
    }

    /// A blank block of one type, for the editor's
    /// add-block templates; `None` for an unknown key.
    pub fn empty(key: &str) -> Option<PageBlock> {
        match key {
            "hero" => Some(PageBlock::Hero {
                headline: String::new(),
                subtext: String::new(),
                image_path: String::new(),
                cta_label: String::new(),
                cta_url: String::new(),
            }),
            "rich_text" => Some(PageBlock::RichText {
                body: String::new(),
            }),
            "image" => Some(PageBlock::Image {
                image_path: String::new(),
                caption: String::new(),
                alt: String::new(),
                link_url: String::new(),
            }),
            "image_text" => Some(PageBlock::ImageText {
                image_path: String::new(),
                headline: String::new(),
                body: String::new(),
                image_side: "left".to_string(),
            }),
            "product" => Some(PageBlock::Product { product_id: 0 }),
            "category" => Some(PageBlock::Category { category_id: 0 }),
            "cta" => Some(PageBlock::Cta {
                text: String::new(),
                button_label: String::new(),
                button_url: String::new(),
            }),
            "faq" => Some(PageBlock::Faq { items: Vec::new() }),
            "spacer" => Some(PageBlock::Spacer {
                style: "space".to_string(),
            }),
            "html" => Some(PageBlock::Html {
                html: String::new(),
            }),
            _ => None,
        }
    }
}

/// The Japanese editor label of one block type key.
pub fn type_label(key: &str) -> &'static str {
    BLOCK_TYPES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, label)| *label)
        .unwrap_or("ブロック")
}

/// Parses a stored or submitted block list. An empty or
/// whitespace-only value is the empty list (the opt-out);
/// anything else must be a JSON array of known blocks.
///
/// # Errors
/// Returns the form-facing message when the value does
/// not parse or names an unknown block type.
pub fn parse_blocks(raw: &str) -> Result<Vec<PageBlock>, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(raw).map_err(|_| "ブロックのデータ形式が不正です。".to_string())
}

/// The canonical storage form of a block list: what the
/// column holds, so a stored value is always the exact
/// re-serialisation of the validated blocks.
pub fn to_storage(blocks: &[PageBlock]) -> String {
    serde_json::to_string(blocks).unwrap_or_else(|_| "[]".to_string())
}

/// Whether a stored value carries any blocks. A stored
/// value that does not parse reads as no blocks here;
/// the render paths log that case (see
/// [`stored_blocks`]).
pub fn has_blocks(raw: &str) -> bool {
    parse_blocks(raw).is_ok_and(|blocks| !blocks.is_empty())
}

/// Parses a stored value for rendering: a corrupt stored
/// value (unreachable through the save path, which
/// validates) logs and reads as no blocks, so one bad row
/// degrades to its body instead of failing the page.
pub fn stored_blocks(raw: &str) -> Vec<PageBlock> {
    match parse_blocks(raw) {
        Ok(blocks) => blocks,
        Err(e) => {
            tracing::error!("stored blocks do not parse, rendering the body instead: {e}");
            Vec::new()
        }
    }
}

/// Whether an image reference names an uploaded image:
/// block images ride the existing upload machinery, so
/// the only acceptable shape is its served prefix —
/// external image URLs are refused, as they are in
/// stored HTML bodies.
fn is_upload_path(path: &str) -> bool {
    path.starts_with(crate::util::image_paths::UPLOADS_PREFIX)
}

/// Checks one optional URL field: empty is the field's
/// own business (the caller's required checks), a
/// non-empty value must pass the shared destination
/// allowlist ([`markdown::url_allowed`]).
fn check_url(value: &str, errors: &mut Vec<String>) {
    if !value.is_empty() && !markdown::url_allowed(value) {
        errors.push(format!(
            "リンク「{value}」は使用できません。リンクには https:、http:、mailto:、または「/」で始まるパスを使ってください。"
        ));
    }
}

/// Checks one Markdown field's links against the shared
/// allowlist, naming the offending link.
fn check_markdown_links(source: &str, errors: &mut Vec<String>) {
    if let Some(bad) = markdown::find_invalid_url(source) {
        errors.push(format!(
            "リンク「{bad}」は使用できません。リンクには https:、http:、mailto:、または「/」で始まるパスを使ってください。"
        ));
    }
}

/// Checks a character cap.
fn check_len(value: &str, max: usize, label: &str, errors: &mut Vec<String>) {
    if value.chars().count() > max {
        errors.push(format!("{label}は{max}文字以内で入力してください。"));
    }
}

/// Validates a parsed block list and returns the
/// normalised list to store: strings trimmed, defaults
/// filled (spacer style, image side). Every rule failure
/// is collected and reported together as the one
/// `blocks` form error's lines.
///
/// # Errors
/// Returns the joined Japanese messages when any block
/// breaks a rule (count, required field, cap, URL
/// allowlist, image path shape, unknown style/side).
pub fn validate_blocks(blocks: &[PageBlock]) -> Result<Vec<PageBlock>, String> {
    if blocks.len() > MAX_BLOCKS {
        return Err(format!("ブロックは{MAX_BLOCKS}件までです。"));
    }
    let mut errors: Vec<String> = Vec::new();
    let mut out: Vec<PageBlock> = Vec::with_capacity(blocks.len());
    for (index, block) in blocks.iter().enumerate() {
        let at = format!("{}番目のブロック", index + 1);
        let normalised = match block.clone() {
            PageBlock::Hero {
                headline,
                subtext,
                image_path,
                cta_label,
                cta_url,
            } => {
                let headline = headline.trim().to_string();
                let subtext = subtext.trim().to_string();
                let image_path = image_path.trim().to_string();
                let cta_label = cta_label.trim().to_string();
                let cta_url = cta_url.trim().to_string();
                if headline.is_empty() {
                    errors.push(format!("{at}（ヒーロー）の見出しを入力してください。"));
                }
                check_len(
                    &headline,
                    HEADLINE_MAX_CHARS,
                    "ヒーローの見出し",
                    &mut errors,
                );
                check_len(&subtext, TEXT_MAX_CHARS, "ヒーローの補足文", &mut errors);
                if !image_path.is_empty() && !is_upload_path(&image_path) {
                    errors.push(format!(
                        "{at}（ヒーロー）の画像は、アップロード済み画像のパスを指定してください。"
                    ));
                }
                check_len(&cta_label, LABEL_MAX_CHARS, "ボタンの文字", &mut errors);
                if cta_label.is_empty() != cta_url.is_empty() {
                    errors.push(format!(
                        "{at}（ヒーロー）のボタンは、文字とリンク先を両方入力してください。"
                    ));
                }
                check_url(&cta_url, &mut errors);
                PageBlock::Hero {
                    headline,
                    subtext,
                    image_path,
                    cta_label,
                    cta_url,
                }
            }
            PageBlock::RichText { body } => {
                check_len(&body, BLOCK_BODY_MAX_CHARS, "テキスト", &mut errors);
                check_markdown_links(&body, &mut errors);
                PageBlock::RichText { body }
            }
            PageBlock::Image {
                image_path,
                caption,
                alt,
                link_url,
            } => {
                let image_path = image_path.trim().to_string();
                let caption = caption.trim().to_string();
                let alt = alt.trim().to_string();
                let link_url = link_url.trim().to_string();
                if image_path.is_empty() || !is_upload_path(&image_path) {
                    errors.push(format!(
                        "{at}（画像）の画像は、アップロード済み画像のパスを指定してください。"
                    ));
                }
                check_len(&caption, SHORT_TEXT_MAX_CHARS, "キャプション", &mut errors);
                check_len(&alt, SHORT_TEXT_MAX_CHARS, "代替テキスト", &mut errors);
                check_url(&link_url, &mut errors);
                PageBlock::Image {
                    image_path,
                    caption,
                    alt,
                    link_url,
                }
            }
            PageBlock::ImageText {
                image_path,
                headline,
                body,
                image_side,
            } => {
                let image_path = image_path.trim().to_string();
                let headline = headline.trim().to_string();
                let image_side = if image_side == "right" {
                    "right".to_string()
                } else {
                    "left".to_string()
                };
                if image_path.is_empty() || !is_upload_path(&image_path) {
                    errors.push(format!(
                        "{at}（画像＋テキスト）の画像は、アップロード済み画像のパスを指定してください。"
                    ));
                }
                check_len(&headline, HEADLINE_MAX_CHARS, "見出し", &mut errors);
                check_len(&body, BLOCK_BODY_MAX_CHARS, "本文", &mut errors);
                check_markdown_links(&body, &mut errors);
                PageBlock::ImageText {
                    image_path,
                    headline,
                    body,
                    image_side,
                }
            }
            PageBlock::Product { product_id } => {
                if product_id <= 0 {
                    errors.push(format!("{at}（商品）の商品を選んでください。"));
                }
                PageBlock::Product { product_id }
            }
            PageBlock::Category { category_id } => {
                if category_id <= 0 {
                    errors.push(format!("{at}（カテゴリ）のカテゴリを選んでください。"));
                }
                PageBlock::Category { category_id }
            }
            PageBlock::Cta {
                text,
                button_label,
                button_url,
            } => {
                let text = text.trim().to_string();
                let button_label = button_label.trim().to_string();
                let button_url = button_url.trim().to_string();
                check_len(&text, TEXT_MAX_CHARS, "バナーの文", &mut errors);
                if button_label.is_empty() {
                    errors.push(format!(
                        "{at}（CTAバナー）のボタンの文字を入力してください。"
                    ));
                }
                check_len(&button_label, LABEL_MAX_CHARS, "ボタンの文字", &mut errors);
                if button_url.is_empty() {
                    errors.push(format!("{at}（CTAバナー）のリンク先を入力してください。"));
                }
                check_url(&button_url, &mut errors);
                PageBlock::Cta {
                    text,
                    button_label,
                    button_url,
                }
            }
            PageBlock::Faq { items } => {
                if items.len() > MAX_FAQ_ITEMS {
                    errors.push(format!("{at}（よくある質問）は{MAX_FAQ_ITEMS}組までです。"));
                }
                let mut normalised_items = Vec::with_capacity(items.len());
                for item in &items {
                    let question = item.question.trim().to_string();
                    let answer = item.answer.trim().to_string();
                    if question.is_empty() || answer.is_empty() {
                        errors.push(format!(
                            "{at}（よくある質問）の質問と回答は両方入力してください。"
                        ));
                    }
                    check_len(&question, SHORT_TEXT_MAX_CHARS, "質問", &mut errors);
                    check_len(&answer, ANSWER_MAX_CHARS, "回答", &mut errors);
                    check_markdown_links(&answer, &mut errors);
                    normalised_items.push(FaqItem { question, answer });
                }
                PageBlock::Faq {
                    items: normalised_items,
                }
            }
            PageBlock::Spacer { style } => PageBlock::Spacer {
                style: if style == "divider" {
                    "divider".to_string()
                } else {
                    "space".to_string()
                },
            },
            PageBlock::Html { html } => {
                // The owner's explicit exception: the
                // content is not inspected — only its size
                // is capped, like every other field.
                check_len(&html, HTML_MAX_CHARS, "HTML", &mut errors);
                PageBlock::Html { html }
            }
        };
        out.push(normalised);
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors.join("\n"))
    }
}

/// The plain text a block list speaks, for excerpt
/// derivation: hero words, rich-text and image-text
/// Markdown (stripped by the caller through the usual
/// excerpt machinery's text shape — this returns the
/// Markdown source text of text-bearing blocks with
/// markup-bearing blocks contributing their words),
/// FAQ questions and answers, CTA and caption words.
/// Product/category blocks and spacers say nothing; the
/// HTML block's markup is not text and never contributes.
pub fn plain_text(blocks: &[PageBlock]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for block in blocks {
        match block {
            PageBlock::Hero {
                headline, subtext, ..
            } => {
                parts.push(headline.clone());
                if !subtext.is_empty() {
                    parts.push(subtext.clone());
                }
            }
            PageBlock::RichText { body } => parts.push(body.clone()),
            PageBlock::Image { caption, .. } => {
                if !caption.is_empty() {
                    parts.push(caption.clone());
                }
            }
            PageBlock::ImageText { headline, body, .. } => {
                if !headline.is_empty() {
                    parts.push(headline.clone());
                }
                parts.push(body.clone());
            }
            PageBlock::Cta { text, .. } => {
                if !text.is_empty() {
                    parts.push(text.clone());
                }
            }
            PageBlock::Faq { items } => {
                for item in items {
                    parts.push(item.question.clone());
                    parts.push(item.answer.clone());
                }
            }
            PageBlock::Product { .. }
            | PageBlock::Category { .. }
            | PageBlock::Spacer { .. }
            | PageBlock::Html { .. } => {}
        }
    }
    parts.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_blank_parse_to_no_blocks() {
        assert_eq!(parse_blocks(""), Ok(Vec::new()));
        assert_eq!(parse_blocks("  \n "), Ok(Vec::new()));
        assert_eq!(parse_blocks("[]"), Ok(Vec::new()));
        assert!(!has_blocks(""));
        assert!(!has_blocks("[]"));
    }

    #[test]
    fn parse_rejects_garbage_and_unknown_types() {
        assert!(parse_blocks("not json").is_err());
        assert!(parse_blocks("{}").is_err());
        assert!(parse_blocks(r#"[{"type":"video"}]"#).is_err());
        assert!(parse_blocks(r#"[{"type":"product","product_id":"x"}]"#).is_err());
    }

    #[test]
    fn storage_round_trips_through_parse() {
        let blocks = vec![
            PageBlock::Hero {
                headline: "春のセール".to_string(),
                subtext: String::new(),
                image_path: String::new(),
                cta_label: "見る".to_string(),
                cta_url: "/products".to_string(),
            },
            PageBlock::Spacer {
                style: "divider".to_string(),
            },
        ];
        let stored = to_storage(&blocks);
        assert_eq!(parse_blocks(&stored), Ok(blocks));
        assert!(has_blocks(&stored));
    }

    #[test]
    fn validate_trims_and_fills_defaults() {
        let blocks = vec![PageBlock::ImageText {
            image_path: " /static/images/uploads/a-b.png ".to_string(),
            headline: " 見出し ".to_string(),
            body: "本文".to_string(),
            image_side: "weird".to_string(),
        }];
        let out = validate_blocks(&blocks).expect("valid");
        match &out[0] {
            PageBlock::ImageText {
                image_path,
                headline,
                image_side,
                ..
            } => {
                assert_eq!(image_path, "/static/images/uploads/a-b.png");
                assert_eq!(headline, "見出し");
                assert_eq!(image_side, "left");
            }
            other => panic!("unexpected block: {other:?}"),
        }
    }

    #[test]
    fn validate_refuses_bad_urls_images_and_counts() {
        let bad_url = vec![PageBlock::Cta {
            text: String::new(),
            button_label: "押す".to_string(),
            button_url: "javascript:alert(1)".to_string(),
        }];
        assert!(validate_blocks(&bad_url).is_err());
        let bad_image = vec![PageBlock::Image {
            image_path: "https://example.com/x.png".to_string(),
            caption: String::new(),
            alt: String::new(),
            link_url: String::new(),
        }];
        assert!(validate_blocks(&bad_image).is_err());
        let too_many: Vec<PageBlock> = (0..=MAX_BLOCKS)
            .map(|_| PageBlock::Spacer {
                style: "space".to_string(),
            })
            .collect();
        assert!(validate_blocks(&too_many).is_err());
        let no_product = vec![PageBlock::Product { product_id: 0 }];
        assert!(validate_blocks(&no_product).is_err());
    }

    #[test]
    fn html_block_is_capped_but_not_inspected() {
        let ok = vec![PageBlock::Html {
            html: "<div class=\"x\"><script>1</script></div>".to_string(),
        }];
        assert!(validate_blocks(&ok).is_ok());
        let big = vec![PageBlock::Html {
            html: "あ".repeat(HTML_MAX_CHARS + 1),
        }];
        assert!(validate_blocks(&big).is_err());
    }

    #[test]
    fn plain_text_skips_markup_and_silent_blocks() {
        let blocks = vec![
            PageBlock::Hero {
                headline: "見出し".to_string(),
                subtext: "補足".to_string(),
                image_path: String::new(),
                cta_label: String::new(),
                cta_url: String::new(),
            },
            PageBlock::Html {
                html: "<p>生HTML</p>".to_string(),
            },
            PageBlock::Product { product_id: 3 },
            PageBlock::RichText {
                body: "本文です".to_string(),
            },
        ];
        let text = plain_text(&blocks);
        assert!(text.contains("見出し"));
        assert!(text.contains("本文です"));
        assert!(!text.contains("生HTML"));
    }
}

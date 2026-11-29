//! The shared admin block editor (CMS_SPEC §10).
//!
//! One component serves both the content-page form and
//! the blog-post form: the server renders one fieldset per
//! existing block plus one hidden template fieldset per
//! block type, and the editor's script (in admin.js)
//! clones, reorders and removes fieldsets, serialising
//! the list into the form's hidden `blocks` field on every
//! change. The server re-parses and re-validates that JSON
//! at save — the editor's shapes are a convenience, never
//! the authority.
//!
//! Field values are escaped here (the partial prints the
//! assembled HTML raw, the same precedent as the other
//! server-built editor fragments); product and category
//! pickers use the admin searchable-combobox markup, the
//! wrapped `<select>` carrying the value.

use crate::models::page_block::{BLOCK_TYPES, PageBlock, stored_blocks, type_label};
use crate::models::{ProductCategory, ProductOption};
use crate::util::xml::escape_xml;

/// One add-block picker option.
pub struct BlockTypeOption {
    /// The block type key.
    pub key: String,
    /// The Japanese label.
    pub label: String,
}

/// Everything the block-editor partial prints for one
/// form: the current blocks' fieldsets, the add-block
/// templates, and the hidden field's value.
pub struct BlockEditorData {
    /// The hidden `blocks` field's value: the item's
    /// stored JSON, round-tripped verbatim until the
    /// editor's script rewrites it from the fieldsets.
    pub blocks_json: String,
    /// The fieldsets of the item's current blocks.
    pub editor_html: String,
    /// One hidden template fieldset per block type, for
    /// the add-block picker to clone.
    pub templates_html: String,
    /// The type picker's options.
    pub type_options: Vec<BlockTypeOption>,
}

impl BlockEditorData {
    /// The empty editor (a view default; the controllers
    /// replace it with [`build`]'s output).
    pub fn empty() -> Self {
        BlockEditorData {
            blocks_json: String::new(),
            editor_html: String::new(),
            templates_html: String::new(),
            type_options: Vec::new(),
        }
    }
}

/// Builds the editor data for one form from the item's
/// stored (or just-submitted) blocks JSON.
pub fn build(
    blocks_json: &str,
    products: &[ProductOption],
    categories: &[ProductCategory],
) -> BlockEditorData {
    let blocks = stored_blocks(blocks_json);
    let mut editor_html = String::new();
    for block in &blocks {
        editor_html.push_str(&fieldset(block, products, categories, false));
    }
    let mut templates_html = String::new();
    for (key, _) in BLOCK_TYPES {
        if let Some(blank) = PageBlock::empty(key) {
            templates_html.push_str(&fieldset(&blank, products, categories, true));
        }
    }
    BlockEditorData {
        blocks_json: blocks_json.to_string(),
        editor_html,
        templates_html,
        type_options: BLOCK_TYPES
            .iter()
            .map(|(key, label)| BlockTypeOption {
                key: key.to_string(),
                label: label.to_string(),
            })
            .collect(),
    }
}

/// Escapes one value for an HTML attribute or text node.
fn e(value: &str) -> String {
    escape_xml(value)
}

/// One block's fieldset: heading with move/remove
/// buttons, then the type's fields.
fn fieldset(
    block: &PageBlock,
    products: &[ProductOption],
    categories: &[ProductCategory],
    template: bool,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "<fieldset class=\"pb-editor-block\" data-block-type=\"{}\"{}>",
        block.type_key(),
        if template {
            " data-block-template hidden"
        } else {
            ""
        }
    ));
    out.push_str(&format!(
        "<div class=\"pb-editor-block-head\"><span class=\"pb-editor-block-title\">{}</span>\
         <span class=\"pb-editor-block-actions\">\
         <button type=\"button\" class=\"secondary-button\" data-pb-move=\"up\">上へ</button>\
         <button type=\"button\" class=\"secondary-button\" data-pb-move=\"down\">下へ</button>\
         <button type=\"button\" class=\"secondary-button\" data-pb-remove>削除</button>\
         </span></div>",
        type_label(block.type_key())
    ));
    out.push_str(&fields(block, products, categories));
    out.push_str("</fieldset>");
    out
}

/// A labelled text input bound to one block field.
fn text_field(field: &str, label: &str, value: &str, placeholder: &str) -> String {
    format!(
        "<label class=\"pb-editor-field\">{label}<input type=\"text\" data-field=\"{field}\" \
         value=\"{}\" placeholder=\"{}\"></label>",
        e(value),
        e(placeholder)
    )
}

/// A labelled textarea bound to one block field.
fn area_field(field: &str, label: &str, value: &str, rows: u32) -> String {
    format!(
        "<label class=\"pb-editor-field\">{label}<textarea data-field=\"{field}\" \
         rows=\"{rows}\">{}</textarea></label>",
        e(value)
    )
}

/// The searchable-combobox picker for one id field: the
/// admin combobox markup with the `<select>` (nameless,
/// so it never submits on its own) carrying the value the
/// editor script reads.
fn picker_field(field: &str, label: &str, options: &[(i64, &str)], selected: i64) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "<div class=\"pb-editor-field\"><span class=\"pb-editor-field-label\">{label}</span>\
         <div class=\"admin-combobox\" data-combobox><div class=\"admin-combobox-control\">\
         <input type=\"text\" data-combobox-input placeholder=\"検索するか、一覧から選んでください\" \
         autocomplete=\"off\">\
         <button type=\"button\" class=\"admin-combobox-toggle\" data-combobox-toggle \
         aria-label=\"{label}の一覧を開く\"><span aria-hidden=\"true\">▾</span></button></div>\
         <select data-combobox-select data-field=\"{field}\">\
         <option value=\"\">選択してください</option>"
    ));
    for (id, name) in options {
        out.push_str(&format!(
            "<option value=\"{id}\"{}>{}</option>",
            if *id == selected { " selected" } else { "" },
            e(name)
        ));
    }
    out.push_str("</select></div></div>");
    out
}

/// The per-type fields of one block.
fn fields(block: &PageBlock, products: &[ProductOption], categories: &[ProductCategory]) -> String {
    match block {
        PageBlock::Hero {
            headline,
            subtext,
            image_path,
            cta_label,
            cta_url,
        } => {
            let mut out = text_field("headline", "見出し", headline, "");
            out.push_str(&text_field("subtext", "補足文", subtext, ""));
            out.push_str(&text_field(
                "image_path",
                "画像パス（アップロード済み画像）",
                image_path,
                "/static/images/uploads/…",
            ));
            out.push_str(&text_field("cta_label", "ボタンの文字", cta_label, ""));
            out.push_str(&text_field(
                "cta_url",
                "ボタンのリンク先",
                cta_url,
                "/campaign など",
            ));
            out
        }
        PageBlock::RichText { body } => area_field("body", "本文（Markdown）", body, 6),
        PageBlock::Image {
            image_path,
            caption,
            alt,
            link_url,
        } => {
            let mut out = text_field(
                "image_path",
                "画像パス（アップロード済み画像）",
                image_path,
                "/static/images/uploads/…",
            );
            out.push_str(&text_field("caption", "キャプション", caption, ""));
            out.push_str(&text_field("alt", "代替テキスト", alt, ""));
            out.push_str(&text_field("link_url", "リンク先（任意）", link_url, ""));
            out
        }
        PageBlock::ImageText {
            image_path,
            headline,
            body,
            image_side,
        } => {
            let mut out = text_field(
                "image_path",
                "画像パス（アップロード済み画像）",
                image_path,
                "/static/images/uploads/…",
            );
            out.push_str(&text_field("headline", "見出し", headline, ""));
            out.push_str(&area_field("body", "本文（Markdown）", body, 5));
            out.push_str(&format!(
                "<label class=\"pb-editor-field\">画像の位置<select data-field=\"image_side\">\
                 <option value=\"left\"{}>左</option><option value=\"right\"{}>右</option>\
                 </select></label>",
                if image_side == "right" {
                    ""
                } else {
                    " selected"
                },
                if image_side == "right" {
                    " selected"
                } else {
                    ""
                }
            ));
            out
        }
        PageBlock::Product { product_id } => {
            let options: Vec<(i64, &str)> =
                products.iter().map(|p| (p.id, p.name.as_str())).collect();
            picker_field("product_id", "商品", &options, *product_id)
        }
        PageBlock::Category { category_id } => {
            let options: Vec<(i64, &str)> =
                categories.iter().map(|c| (c.id, c.name.as_str())).collect();
            picker_field("category_id", "カテゴリ", &options, *category_id)
        }
        PageBlock::Cta {
            text,
            button_label,
            button_url,
        } => {
            let mut out = text_field("text", "バナーの文", text, "");
            out.push_str(&text_field(
                "button_label",
                "ボタンの文字",
                button_label,
                "",
            ));
            out.push_str(&text_field(
                "button_url",
                "ボタンのリンク先",
                button_url,
                "",
            ));
            out
        }
        PageBlock::Faq { items } => {
            let mut out = String::from("<div class=\"pb-faq-items\" data-faq-items>");
            for item in items {
                out.push_str(&faq_item_fields(&item.question, &item.answer));
            }
            out.push_str("</div>");
            out.push_str(
                "<button type=\"button\" class=\"secondary-button\" data-faq-add>質問を追加</button>",
            );
            out
        }
        PageBlock::Spacer { style } => format!(
            "<label class=\"pb-editor-field\">種類<select data-field=\"style\">\
             <option value=\"space\"{}>余白</option><option value=\"divider\"{}>区切り線</option>\
             </select></label>",
            if style == "divider" { "" } else { " selected" },
            if style == "divider" { " selected" } else { "" }
        ),
        PageBlock::Html { html } => {
            let mut out = String::from(
                "<p class=\"pb-html-warning\">入力したHTMLがそのまま表示されます（整形・無害化されません）。\
                 レイアウトが崩れたり、予期しない表示になる場合があります。</p>",
            );
            out.push_str(&area_field("html", "HTML（そのまま表示）", html, 8));
            out
        }
    }
}

/// One FAQ pair's editor row (also the script's clone
/// source for adding a pair).
pub fn faq_item_fields(question: &str, answer: &str) -> String {
    format!(
        "<div class=\"pb-faq-item-edit\" data-faq-item>\
         <label class=\"pb-editor-field\">質問<input type=\"text\" data-faq-question \
         value=\"{}\"></label>\
         <label class=\"pb-editor-field\">回答（Markdown）<textarea data-faq-answer \
         rows=\"3\">{}</textarea></label>\
         <button type=\"button\" class=\"secondary-button\" data-faq-remove>この質問を削除</button>\
         </div>",
        e(question),
        e(answer)
    )
}

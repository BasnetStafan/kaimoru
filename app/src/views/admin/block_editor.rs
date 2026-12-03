//! The shared admin block editor (CMS_SPEC §10).
//!
//! One component serves both the content-page form and
//! the blog-post form: the server renders one fieldset per
//! existing block plus one hidden template fieldset per
//! block type, and the editor's script (in admin.js)
//! clones, reorders, duplicates and removes fieldsets,
//! serialising the list into the form's hidden `blocks`
//! field on every change. The editor is a Shopify-style
//! rail: each fieldset's head is the compact list row
//! (drag handle, type name, content hint, hidden badge),
//! and the script's drill-in view shows one fieldset's
//! fields and actions at a time — show/hide only, the
//! fieldsets themselves are never re-rendered, so an
//! edit cannot be lost by switching views. The partial
//! also carries the live-preview pane the script feeds
//! through the form's own preview endpoint. The server
//! re-parses and re-validates that JSON at save — the
//! editor's shapes are a convenience, never the authority.
//!
//! Field values are escaped here (the partial prints the
//! assembled HTML raw, the same precedent as the other
//! server-built editor fragments); product and category
//! pickers use the admin searchable-combobox markup, the
//! wrapped `<select>` carrying the value.

use crate::models::page_block::{
    BLOCK_TYPES, BlockAlign, BlockBackground, BlockDesign, BlockWidth, HTML_MAX_CHARS, PadStep,
    PageBlock, Visibility, stored_blocks, type_description, type_label,
};
use crate::models::{ProductCategory, ProductOption};
use crate::util::xml::escape_xml;

/// One add-block picker card.
pub struct BlockTypeOption {
    /// The block type key.
    pub key: String,
    /// The Japanese label.
    pub label: String,
    /// The one-line Japanese description under the label.
    pub description: String,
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
    for (key, _, _) in BLOCK_TYPES {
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
            .map(|(key, _, _)| BlockTypeOption {
                key: key.to_string(),
                label: type_label(key).to_string(),
                description: type_description(key).to_string(),
            })
            .collect(),
    }
}

/// Escapes one value for an HTML attribute or text node.
fn e(value: &str) -> String {
    escape_xml(value)
}

/// One block's fieldset: the compact rail row (drag
/// handle, and the open button carrying the type name, a
/// content hint and the hidden badge), then the type's
/// fields, then the action row the drill-in view shows
/// (hide toggle, duplicate, move up/down, remove). The
/// editor script shows one rail view at a time — list,
/// drill-in, picker — over these same fieldsets. A hidden
/// block's fieldset is dimmed and badged — the operator
/// sees what the storefront will not.
fn fieldset(
    block: &PageBlock,
    products: &[ProductOption],
    categories: &[ProductCategory],
    template: bool,
) -> String {
    let hidden = block.is_hidden();
    let badge = block.visibility().badge_label();
    let mut out = String::new();
    out.push_str(&format!(
        "<fieldset class=\"pb-editor-block{}\" data-block-type=\"{}\"{}>",
        if hidden {
            " pb-editor-block-hidden"
        } else {
            ""
        },
        block.type_key(),
        if template {
            " data-block-template hidden"
        } else {
            ""
        }
    ));
    out.push_str(&format!(
        "<div class=\"pb-editor-block-head\">\
         <span class=\"pb-drag-handle\" data-pb-drag title=\"ドラッグで並べ替え\" aria-hidden=\"true\">⠿</span>\
         <button type=\"button\" class=\"pb-row-main\" data-pb-open aria-label=\"{}の設定を開く\">\
         <span class=\"pb-editor-block-title\">{}</span>\
         <span class=\"pb-row-hint\" data-pb-hint>{}</span>\
         <span class=\"pb-hidden-badge\" data-pb-hidden-badge{}>{}</span>\
         <span class=\"pb-row-chevron\" aria-hidden=\"true\">›</span>\
         </button></div>",
        type_label(block.type_key()),
        type_label(block.type_key()),
        e(&hint(block, products, categories)),
        if badge.is_empty() { " hidden" } else { "" },
        badge
    ));
    out.push_str(&fields(block, products, categories));
    out.push_str(&design_fields(block.design()));
    if !matches!(block, PageBlock::Group { .. }) {
        // The level-move control: the script fills the
        // options (top level / each group) from the live
        // list and moves this fieldset on change. A group
        // itself never carries it — groups cannot nest.
        out.push_str(
            "<div class=\"pb-editor-block-actions pb-move-row\">\
             <label class=\"pb-visibility-field\">移動先<select data-pb-move-target>\
             <option value=\"\">移動先を選ぶ</option></select></label></div>",
        );
    }
    out.push_str(&format!(
        "<div class=\"pb-editor-block-actions\">\
         <label class=\"pb-visibility-field\">表示<select data-pb-visibility>\
         <option value=\"all\"{}>すべてに表示</option>\
         <option value=\"none\"{}>非表示</option>\
         <option value=\"desktop\"{}>PCのみ</option>\
         <option value=\"mobile\"{}>モバイルのみ</option>\
         </select></label>\
         <button type=\"button\" class=\"secondary-button\" data-pb-duplicate>複製</button>\
         <button type=\"button\" class=\"secondary-button\" data-pb-move=\"up\">上に移動</button>\
         <button type=\"button\" class=\"secondary-button\" data-pb-move=\"down\">下に移動</button>\
         <button type=\"button\" class=\"secondary-button\" data-pb-remove>削除</button>\
         </div>",
        if block.visibility() == Visibility::All {
            " selected"
        } else {
            ""
        },
        if block.visibility() == Visibility::None {
            " selected"
        } else {
            ""
        },
        if block.visibility() == Visibility::Desktop {
            " selected"
        } else {
            ""
        },
        if block.visibility() == Visibility::Mobile {
            " selected"
        } else {
            ""
        }
    ));
    out.push_str("</fieldset>");
    out
}

/// The drill-in's design group: the block's background,
/// padding and width presets as four selects the editor
/// script reads by their `data-design` keys. A
/// `<details>` so the group costs no room until opened.
fn design_fields(design: &BlockDesign) -> String {
    let bg = |want: BlockBackground| if design.bg == want { " selected" } else { "" };
    let al = |want: BlockAlign| {
        if design.align == want {
            " selected"
        } else {
            ""
        }
    };
    let pad = |have: PadStep, want: PadStep| if have == want { " selected" } else { "" };
    format!(
        "<details class=\"pb-design-fields\"><summary>デザイン</summary>\
         <label class=\"pb-editor-field\">背景<select data-design=\"bg\">\
         <option value=\"none\"{}>指定なし</option>\
         <option value=\"muted\"{}>やわらかい背景</option>\
         <option value=\"accent\"{}>アクセント背景</option>\
         <option value=\"accent_solid\"{}>アクセント背景（濃）</option></select></label>\
         <label class=\"pb-editor-field\">上の余白<select data-design=\"pad_top\">\
         <option value=\"none\"{}>なし</option><option value=\"small\"{}>小</option>\
         <option value=\"medium\"{}>中</option><option value=\"large\"{}>大</option></select></label>\
         <label class=\"pb-editor-field\">下の余白<select data-design=\"pad_bottom\">\
         <option value=\"none\"{}>なし</option><option value=\"small\"{}>小</option>\
         <option value=\"medium\"{}>中</option><option value=\"large\"{}>大</option></select></label>\
         <label class=\"pb-editor-field\">配置<select data-design=\"align\">\
         <option value=\"default\"{}>ブロック標準</option>\
         <option value=\"left\"{}>左揃え</option><option value=\"center\"{}>中央揃え</option>\
         <option value=\"right\"{}>右揃え</option></select></label>\
         <label class=\"pb-editor-field\">幅<select data-design=\"width\">\
         <option value=\"contained\"{}>コンテンツ幅</option>\
         <option value=\"full\"{}>全幅</option></select></label></details>",
        bg(BlockBackground::None),
        bg(BlockBackground::Muted),
        bg(BlockBackground::Accent),
        bg(BlockBackground::AccentSolid),
        pad(design.pad_top, PadStep::None),
        pad(design.pad_top, PadStep::Small),
        pad(design.pad_top, PadStep::Medium),
        pad(design.pad_top, PadStep::Large),
        pad(design.pad_bottom, PadStep::None),
        pad(design.pad_bottom, PadStep::Small),
        pad(design.pad_bottom, PadStep::Medium),
        pad(design.pad_bottom, PadStep::Large),
        al(BlockAlign::Default),
        al(BlockAlign::Left),
        al(BlockAlign::Center),
        al(BlockAlign::Right),
        if design.width == BlockWidth::Contained {
            " selected"
        } else {
            ""
        },
        if design.width == BlockWidth::Full {
            " selected"
        } else {
            ""
        }
    )
}

/// The rail row's one-line content hint: the words the
/// block will be recognised by in the list — the hero's
/// headline, the FAQ's pair count, the picked product's
/// name. Empty when the block has no words yet; the
/// editor script refreshes it as the fields change,
/// applying the same rough rule.
fn hint(block: &PageBlock, products: &[ProductOption], categories: &[ProductCategory]) -> String {
    match block {
        PageBlock::Hero { headline, .. } => headline.clone(),
        PageBlock::RichText { body, .. } => first_line(body),
        PageBlock::Image { caption, alt, .. } => {
            if caption.is_empty() {
                alt.clone()
            } else {
                caption.clone()
            }
        }
        PageBlock::ImageText { headline, .. } => headline.clone(),
        PageBlock::Product { product_id, .. } => products
            .iter()
            .find(|p| p.id == *product_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("ID: {product_id}")),
        PageBlock::Category { category_id, .. } => categories
            .iter()
            .find(|c| c.id == *category_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| format!("ID: {category_id}")),
        PageBlock::Cta { text, .. } => text.clone(),
        PageBlock::Faq { items, .. } => format!("{}件の質問", items.len()),
        PageBlock::Spacer { style, .. } => {
            if style == "divider" {
                "区切り線".to_string()
            } else {
                "余白".to_string()
            }
        }
        PageBlock::Html { html, .. } => strip_tags(html),
        PageBlock::Slideshow { slides, .. } => format!("{}枚の画像", slides.len()),
        PageBlock::FeaturedProduct { product_id, .. } => products
            .iter()
            .find(|p| p.id == *product_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("ID: {product_id}")),
        PageBlock::Columns { items, .. } => items
            .first()
            .map(|item| item.title.clone())
            .unwrap_or_default(),
        PageBlock::ProductGrid {
            source,
            count,
            product_ids,
            ..
        } => {
            if source == "manual" {
                format!("手動 {}件", product_ids.len())
            } else if source == "ranking" {
                format!("人気 {count}件")
            } else {
                format!("新着 {count}件")
            }
        }
        PageBlock::LatestPosts { count, .. } => format!("記事 {count}件"),
        PageBlock::Newsletter { heading, .. } => {
            if heading.is_empty() {
                "メールマガジン登録".to_string()
            } else {
                heading.clone()
            }
        }
        PageBlock::RecentReviews { count, .. } => format!("レビュー {count}件"),
        PageBlock::Group { children, .. } => format!("{}件のブロック", children.len()),
        PageBlock::CategoryList { category_ids, .. } => category_ids
            .iter()
            .map(|id| {
                categories
                    .iter()
                    .find(|c| c.id == *id)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| format!("ID: {id}"))
            })
            .collect::<Vec<_>>()
            .join("、"),
    }
}

/// The first line of a Markdown body with its leading
/// markers trimmed — the text block's hint. (The editor
/// script applies the same rough rule.)
fn first_line(body: &str) -> String {
    let line = body.lines().next().unwrap_or("");
    line.trim()
        .trim_start_matches(&['#', '>', '*', ' '][..])
        .trim()
        .to_string()
}

/// A rough plain-text view of an HTML fragment for the
/// rail hint: tags dropped, whitespace collapsed. The
/// hint is a label, not a render.
fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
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

/// A labelled code textarea bound to one block field:
/// the HTML block's field, carrying the wide-editing
/// toggle, the line-number gutter and the character
/// count the editor script keeps in step (CMS_SPEC
/// §10). The gutter and the count are display-only —
/// the textarea stays the one value the script
/// serialises, and its `data-code-max` mirrors the
/// server cap the save still enforces.
fn code_area_field(field: &str, label: &str, value: &str, rows: u32, max: usize) -> String {
    format!(
        "<div class=\"pb-editor-field\"><div class=\"pb-code-head\">\
         <span class=\"pb-editor-field-label\">{label}</span>\
         <button type=\"button\" class=\"secondary-button pb-code-toggle\" \
         data-pb-code-toggle aria-pressed=\"false\">コードを広く編集</button></div>\
         <div class=\"code-field\" data-code-wrap>\
         <div class=\"code-gutter\" data-code-gutter aria-hidden=\"true\">1</div>\
         <textarea data-field=\"{field}\" data-code-field data-code-max=\"{max}\" \
         rows=\"{rows}\" wrap=\"off\" spellcheck=\"false\">{}</textarea></div>\
         <span class=\"code-count\" data-code-count></span></div>",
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
            ..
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
        PageBlock::RichText { body, .. } => area_field("body", "本文（Markdown）", body, 6),
        PageBlock::Image {
            image_path,
            caption,
            alt,
            link_url,
            ..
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
            ..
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
        PageBlock::Product { product_id, .. } => {
            let options: Vec<(i64, &str)> =
                products.iter().map(|p| (p.id, p.name.as_str())).collect();
            picker_field("product_id", "商品", &options, *product_id)
        }
        PageBlock::Category { category_id, .. } => {
            let options: Vec<(i64, &str)> =
                categories.iter().map(|c| (c.id, c.name.as_str())).collect();
            picker_field("category_id", "カテゴリ", &options, *category_id)
        }
        PageBlock::Cta {
            text,
            button_label,
            button_url,
            ..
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
        PageBlock::Faq { items, .. } => {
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
        PageBlock::Spacer { style, .. } => format!(
            "<label class=\"pb-editor-field\">種類<select data-field=\"style\">\
             <option value=\"space\"{}>余白</option><option value=\"divider\"{}>区切り線</option>\
             </select></label>",
            if style == "divider" { "" } else { " selected" },
            if style == "divider" { " selected" } else { "" }
        ),
        PageBlock::Html { html, .. } => {
            let mut out = String::from(
                "<p class=\"pb-html-warning\">入力したHTMLがそのまま表示されます（整形・無害化されません）。\
                 レイアウトが崩れたり、予期しない表示になる場合があります。</p>",
            );
            out.push_str(&code_area_field(
                "html",
                "HTML（そのまま表示）",
                html,
                8,
                HTML_MAX_CHARS,
            ));
            out
        }
        PageBlock::Slideshow { slides, .. } => {
            let mut out = String::from("<div class=\"pb-slide-items\" data-slide-items>");
            for slide in slides {
                out.push_str(&slide_item_fields(&slide.image_path, &slide.caption, false));
            }
            out.push_str(&slide_item_fields("", "", true));
            out.push_str("</div>");
            out.push_str(
                "<button type=\"button\" class=\"secondary-button\" data-slide-add>画像を追加</button>",
            );
            out
        }
        PageBlock::FeaturedProduct {
            product_id,
            description,
            ..
        } => {
            let options: Vec<(i64, &str)> =
                products.iter().map(|p| (p.id, p.name.as_str())).collect();
            let mut out = picker_field("product_id", "商品", &options, *product_id);
            out.push_str(&area_field(
                "description",
                "説明（任意：商品に説明がない場合に表示）",
                description,
                3,
            ));
            out
        }
        PageBlock::Columns { items, .. } => {
            let mut out = String::from("<div class=\"pb-column-items\" data-column-items>");
            for item in items {
                out.push_str(&column_item_fields(
                    &item.title,
                    &item.text,
                    &item.image_path,
                    &item.link_url,
                    false,
                ));
            }
            out.push_str(&column_item_fields("", "", "", "", true));
            out.push_str("</div>");
            out.push_str(
                "<button type=\"button\" class=\"secondary-button\" data-column-add>カラムを追加</button>",
            );
            out
        }
        PageBlock::CategoryList { category_ids, .. } => {
            let mut out = String::from("<div class=\"pb-catlist-items\" data-catlist-items>");
            for id in category_ids {
                out.push_str(&catlist_item_fields(*id, categories, false));
            }
            out.push_str(&catlist_item_fields(0, categories, true));
            out.push_str("</div>");
            out.push_str(
                "<button type=\"button\" class=\"secondary-button\" data-catlist-add>カテゴリを追加</button>",
            );
            out
        }
        PageBlock::ProductGrid {
            source,
            count,
            product_ids,
            ..
        } => {
            let sel = |want: &str| if source == want { " selected" } else { "" };
            let csel = |want: i64| if *count == want { " selected" } else { "" };
            let mut out = format!(
                "<label class=\"pb-editor-field\">表示する商品<select data-field=\"source\">\
                 <option value=\"newest\"{}>新着</option>\
                 <option value=\"ranking\"{}>人気</option>\
                 <option value=\"manual\"{}>手動で選ぶ</option></select></label>\
                 <label class=\"pb-editor-field\">表示件数（自動のとき）<select data-field=\"count\">\
                 <option value=\"4\"{}>4件</option><option value=\"8\"{}>8件</option>\
                 <option value=\"12\"{}>12件</option></select></label>",
                sel("newest"),
                sel("ranking"),
                sel("manual"),
                csel(4),
                csel(8),
                csel(12),
            );
            out.push_str("<div class=\"pb-grid-items\" data-grid-items>");
            for id in product_ids {
                out.push_str(&grid_item_fields(*id, products, false));
            }
            out.push_str(&grid_item_fields(0, products, true));
            out.push_str("</div>");
            out.push_str(
                "<button type=\"button\" class=\"secondary-button\" data-grid-add>商品を追加</button>",
            );
            out
        }
        PageBlock::LatestPosts { count, .. } => {
            let csel = |want: i64| if *count == want { " selected" } else { "" };
            format!(
                "<label class=\"pb-editor-field\">表示件数<select data-field=\"count\">\
                 <option value=\"2\"{}>2件</option><option value=\"3\"{}>3件</option>\
                 <option value=\"4\"{}>4件</option></select></label>",
                csel(2),
                csel(3),
                csel(4),
            )
        }
        PageBlock::Newsletter { heading, note, .. } => {
            let mut out = text_field("heading", "見出し", heading, "メールマガジン登録");
            out.push_str(&text_field("note", "補足文", note, ""));
            out
        }
        PageBlock::RecentReviews { count, .. } => {
            let csel = |want: i64| if *count == want { " selected" } else { "" };
            format!(
                "<label class=\"pb-editor-field\">表示件数<select data-field=\"count\">\
                 <option value=\"3\"{}>3件</option><option value=\"4\"{}>4件</option>\
                 <option value=\"6\"{}>6件</option></select></label>",
                csel(3),
                csel(4),
                csel(6),
            )
        }
        PageBlock::Group { children, .. } => {
            // The group's only field is its child list:
            // one nested fieldset per child (the same
            // component, one level down) plus the
            // add-child button the script's child picker
            // hangs off. The template group's list is
            // empty — children are cloned from the shared
            // type templates, never from a stored group.
            let mut out = String::from("<div class=\"pb-children\" data-pb-children>");
            for child in children {
                out.push_str(&fieldset(child, products, categories, false));
            }
            out.push_str("</div>");
            out.push_str(
                "<button type=\"button\" class=\"secondary-button pb-add-child\" data-pb-add-child>＋ 子ブロックを追加</button>",
            );
            out
        }
    }
}

/// One manual grid pick's editor row; the `template`
/// row is the script's clone source, as with the
/// category list's rows.
pub fn grid_item_fields(product_id: i64, products: &[ProductOption], template: bool) -> String {
    let options: Vec<(i64, &str)> = products.iter().map(|p| (p.id, p.name.as_str())).collect();
    let mut out = String::new();
    out.push_str(&format!(
        "<div class=\"pb-grid-item-edit\" data-grid-item{}>",
        if template {
            " data-grid-template hidden"
        } else {
            ""
        }
    ));
    out.push_str(&picker_field("product_id", "商品", &options, product_id));
    out.push_str(
        "<button type=\"button\" class=\"secondary-button\" data-grid-remove>この商品を削除</button></div>",
    );
    out
}

/// One slide's editor row. The `template` row is the
/// script's clone source for adding a slide: hidden, and
/// skipped by serialising.
pub fn slide_item_fields(image_path: &str, caption: &str, template: bool) -> String {
    format!(
        "<div class=\"pb-slide-item-edit\" data-slide-item{}>\
         <label class=\"pb-editor-field\">画像パス（アップロード済み画像）<input type=\"text\" data-slide-image \
         value=\"{}\" placeholder=\"/static/images/uploads/…\"></label>\
         <label class=\"pb-editor-field\">キャプション<input type=\"text\" data-slide-caption \
         value=\"{}\"></label>\
         <button type=\"button\" class=\"secondary-button\" data-slide-remove>この画像を削除</button>\
         </div>",
        if template {
            " data-slide-template hidden"
        } else {
            ""
        },
        e(image_path),
        e(caption)
    )
}

/// One column's editor row; the `template` row is the
/// script's clone source, as with slides.
pub fn column_item_fields(
    title: &str,
    text: &str,
    image_path: &str,
    link_url: &str,
    template: bool,
) -> String {
    format!(
        "<div class=\"pb-column-item-edit\" data-column-item{}>\
         <label class=\"pb-editor-field\">見出し<input type=\"text\" data-column-title \
         value=\"{}\"></label>\
         <label class=\"pb-editor-field\">本文（Markdown）<textarea data-column-text \
         rows=\"3\">{}</textarea></label>\
         <label class=\"pb-editor-field\">画像パス（任意）<input type=\"text\" data-column-image \
         value=\"{}\" placeholder=\"/static/images/uploads/…\"></label>\
         <label class=\"pb-editor-field\">リンク先（任意）<input type=\"text\" data-column-link \
         value=\"{}\"></label>\
         <button type=\"button\" class=\"secondary-button\" data-column-remove>このカラムを削除</button>\
         </div>",
        if template {
            " data-column-template hidden"
        } else {
            ""
        },
        e(title),
        e(text),
        e(image_path),
        e(link_url)
    )
}

/// One category pick's editor row: the searchable
/// combobox, as on the single-category block, plus a
/// remove button. The `template` row is the script's
/// clone source, as with slides.
pub fn catlist_item_fields(
    category_id: i64,
    categories: &[ProductCategory],
    template: bool,
) -> String {
    let options: Vec<(i64, &str)> = categories.iter().map(|c| (c.id, c.name.as_str())).collect();
    let mut out = String::new();
    out.push_str(&format!(
        "<div class=\"pb-catlist-item-edit\" data-catlist-item{}>",
        if template {
            " data-catlist-template hidden"
        } else {
            ""
        }
    ));
    out.push_str(&picker_field(
        "category_id",
        "カテゴリ",
        &options,
        category_id,
    ));
    out.push_str(
        "<button type=\"button\" class=\"secondary-button\" data-catlist-remove>このカテゴリを削除</button></div>",
    );
    out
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fieldset_renders_a_compact_row_with_hint() {
        let json = "[{\"type\":\"hero\",\"headline\":\"春のセール\",\"subtext\":\"\",\
                     \"image_path\":\"\",\"cta_label\":\"\",\"cta_url\":\"\"}]";
        let data = build(json, &[], &[]);
        // The rail row: the open button, the hint carrying
        // the block's own words, and the drill-in actions.
        assert!(data.editor_html.contains("data-pb-open"));
        assert!(data.editor_html.contains("data-pb-hint"));
        assert!(data.editor_html.contains("春のセール"));
        assert!(data.editor_html.contains("上に移動"));
        assert!(data.editor_html.contains("data-pb-duplicate"));
        // The add-block templates carry the same row shape.
        assert!(data.templates_html.contains("data-pb-open"));
        // Every fieldset carries the visibility select and
        // the design group.
        assert!(data.editor_html.contains("data-pb-visibility"));
        assert!(data.editor_html.contains("data-design=\"bg\""));
        assert!(data.editor_html.contains("デザイン"));
    }

    #[test]
    fn new_types_render_their_editor_fields() {
        let json = "[{\"type\":\"slideshow\",\"slides\":[{\"image_path\":\"/static/images/uploads/a.png\",\"caption\":\"一枚目\"}]},\
                     {\"type\":\"featured_product\",\"product_id\":7,\"description\":\"手書き\"},\
                     {\"type\":\"columns\",\"items\":[{\"title\":\"列1\",\"text\":\"本文\",\"image_path\":\"\",\"link_url\":\"\"}]},\
                     {\"type\":\"category_list\",\"category_ids\":[3]}]";
        let data = build(json, &[], &[]);
        assert!(data.editor_html.contains("data-slide-item"));
        assert!(data.editor_html.contains("一枚目"));
        assert!(data.editor_html.contains("data-slide-add"));
        assert!(data.editor_html.contains("data-column-item"));
        assert!(data.editor_html.contains("列1"));
        assert!(data.editor_html.contains("data-catlist-item"));
        assert!(data.templates_html.contains("data-slide-template"));
    }

    #[test]
    fn hint_uses_each_types_own_words() {
        let blocks = stored_blocks(
            "[{\"type\":\"faq\",\"items\":[{\"question\":\"q1\",\"answer\":\"a1\"},\
              {\"question\":\"q2\",\"answer\":\"a2\"}]},\
             {\"type\":\"spacer\",\"style\":\"divider\"},\
             {\"type\":\"product\",\"product_id\":7},\
             {\"type\":\"html\",\"html\":\"<p>お知らせ <b>本文</b></p>\"},\
             {\"type\":\"rich_text\",\"body\":\"## 見出し\\n本文はヒントに出ない\"}]",
        );
        assert_eq!(blocks.len(), 5);
        assert_eq!(hint(&blocks[0], &[], &[]), "2件の質問");
        assert_eq!(hint(&blocks[1], &[], &[]), "区切り線");
        assert_eq!(hint(&blocks[2], &[], &[]), "ID: 7");
        assert_eq!(hint(&blocks[3], &[], &[]), "お知らせ 本文");
        assert_eq!(hint(&blocks[4], &[], &[]), "見出し");
    }

    #[test]
    fn html_fieldset_renders_the_code_editing_hooks() {
        let json = "[{\"type\":\"html\",\"html\":\"<p>hi</p>\"}]";
        let data = build(json, &[], &[]);
        // The wide-editing toggle, the code field with
        // its cap, the gutter and the count — on the
        // block's own fieldset and on the add-block
        // template the script clones, so a block added
        // in the browser arrives fully wired.
        assert!(data.editor_html.contains("data-pb-code-toggle"));
        assert!(data.editor_html.contains("data-code-field"));
        assert!(data.editor_html.contains("data-code-max=\"20000\""));
        assert!(data.editor_html.contains("data-code-gutter"));
        assert!(data.editor_html.contains("data-code-count"));
        assert!(data.templates_html.contains("data-pb-code-toggle"));
        assert!(data.templates_html.contains("data-code-gutter"));
    }

    #[test]
    fn only_the_html_block_carries_code_hooks() {
        let json = "[{\"type\":\"rich_text\",\"body\":\"本文\"},\
                     {\"type\":\"hero\",\"headline\":\"見出し\",\"subtext\":\"\",\
                      \"image_path\":\"\",\"cta_label\":\"\",\"cta_url\":\"\"}]";
        let data = build(json, &[], &[]);
        // Other types' fields stay plain textareas: the
        // code hooks live only in the HTML block's own
        // fieldset, never in a neighbour's.
        assert!(!data.editor_html.contains("data-pb-code-toggle"));
        assert!(!data.editor_html.contains("data-code-field"));
    }
}

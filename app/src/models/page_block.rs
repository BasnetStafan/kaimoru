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
//! drops a block. Any block may carry a `visibility`
//! (`all` / `none` / `desktop` / `mobile`): a `none` block
//! stays in the list (and in revisions) but every public
//! render skips it — the editor's way to park a block
//! without deleting it; the device values render with a
//! stylesheet class that hides them on the other device.
//! The pre-visibility stored shape (`hidden: true`) still
//! parses, as `none` (see [`parse_blocks`]). Any block may
//! also carry a `design` object (background, padding,
//! width presets). The `html` block is the deliberate
//! exception to the sanitising discipline: its content is
//! stored and rendered exactly as written, by the owner's
//! explicit decision (CMS_SPEC §10) — every other block's
//! text is escaped or Markdown-rendered as its type says.
//!
//! One type is a container: `group` carries a `children`
//! list of the other types (never another group), capped
//! at 10 children, with a 60-block total cap counting
//! children. Only the group variant may carry a
//! `children` key — any other variant carrying one is
//! refused at parse, so a stored list can never smuggle
//! nesting past validation.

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
/// Slides in one slideshow block: at least two (a single
/// image is the image block's job), at most six.
pub const SLIDES_MIN: usize = 2;
/// See [`SLIDES_MIN`].
pub const SLIDES_MAX: usize = 6;
/// Columns in one columns block.
pub const COLUMNS_MIN: usize = 2;
/// See [`COLUMNS_MIN`].
pub const COLUMNS_MAX: usize = 4;
/// Character cap for one column's text (Markdown source).
pub const COLUMN_TEXT_MAX_CHARS: usize = 5_000;
/// Categories in one category-list block.
pub const CATEGORY_LIST_MAX: usize = 8;
/// The most products a 商品グリッド block may hold
/// (manual picks, and the automatic feeds' largest
/// count).
pub const PRODUCT_GRID_MAX: usize = 12;
/// Character cap for a featured product's manual
/// description.
pub const DESCRIPTION_MAX_CHARS: usize = 1_000;
/// Blocks inside one group block: a group is a layout
/// container, not a page of its own.
pub const MAX_GROUP_CHILDREN: usize = 10;
/// Blocks in one item counting a group's children: the
/// storage, editor and render budgets' shared ceiling
/// (the top-level list alone stays capped at
/// [`MAX_BLOCKS`]).
pub const MAX_TOTAL_BLOCKS: usize = 60;

/// The block type keys with their Japanese editor labels
/// and one-line picker descriptions, in picker order. The
/// editor's add-block picker and the block headings read
/// this one list.
pub const BLOCK_TYPES: &[(&str, &str, &str)] = &[
    (
        "hero",
        "ヒーロー",
        "大きな見出しとボタンで、ページの第一印象を作ります",
    ),
    ("rich_text", "テキスト", "Markdownで自由に文章を書きます"),
    ("image", "画像", "アップロード済み画像を1枚表示します"),
    (
        "image_text",
        "画像＋テキスト",
        "画像と文章を左右に並べて表示します",
    ),
    (
        "product",
        "商品",
        "商品カード（カートに入れるボタン付き）を表示します",
    ),
    ("category", "カテゴリ", "カテゴリの商品一覧を表示します"),
    ("cta", "CTAバナー", "ボタン付きのバナーで行動を促します"),
    ("faq", "よくある質問", "質問と回答を開閉式で表示します"),
    ("spacer", "余白・区切り", "余白や区切り線を入れます"),
    (
        "html",
        "HTML（そのまま表示）",
        "HTMLをそのまま表示します（無害化されません）",
    ),
    (
        "slideshow",
        "スライドショー",
        "複数の画像を横にスライドして見せます",
    ),
    (
        "featured_product",
        "おすすめ商品",
        "1つの商品を大きく紹介します",
    ),
    (
        "columns",
        "カラム",
        "見出しと文章の組を横に並べて表示します",
    ),
    (
        "category_list",
        "カテゴリ一覧",
        "選んだカテゴリをカードで並べて表示します",
    ),
    (
        "product_grid",
        "商品グリッド",
        "新着・人気・手動で選んだ商品をカードで並べます",
    ),
    (
        "latest_posts",
        "新着記事",
        "ブログの新しい記事をカードで並べます",
    ),
    (
        "newsletter",
        "メルマガ登録",
        "メールマガジン登録のフォームを表示します",
    ),
    (
        "recent_reviews",
        "最新レビュー",
        "新しいレビューを抜粋で並べます",
    ),
    (
        "group",
        "グループ",
        "複数のブロックを1つにまとめて、まとめてデザインや表示を切り替えます",
    ),
];

/// Where a block shows: everywhere (the default), nowhere
/// (parked, the pre-visibility `hidden: true` meaning), or
/// on one device class only. The storefront wraps
/// device-limited blocks and the block stylesheet hides
/// them past the site's responsive breakpoint; the editor
/// preview always shows them, marked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    /// Shown on every device.
    #[default]
    All,
    /// Shown nowhere (kept in the list and revisions).
    None,
    /// Shown on desktop only (PCのみ).
    Desktop,
    /// Shown on mobile only (モバイルのみ).
    Mobile,
}

impl Visibility {
    /// The serialisation rule: the default writes no key
    /// at all, so a stored list keeps the exact shape it
    /// had before the field existed.
    fn is_all(value: &Visibility) -> bool {
        *value == Visibility::All
    }

    /// The editor's Japanese label for the rail badge;
    /// empty for the default (no badge).
    pub fn badge_label(self) -> &'static str {
        match self {
            Visibility::All => "",
            Visibility::None => "非表示",
            Visibility::Desktop => "PCのみ",
            Visibility::Mobile => "モバイルのみ",
        }
    }

    /// The storefront wrapper class hiding the block on
    /// the other device class; `None` when the block is
    /// not device-limited (or not rendered at all).
    pub fn wrapper_class(self) -> Option<&'static str> {
        match self {
            Visibility::Desktop => Some("pb-vis-desktop"),
            Visibility::Mobile => Some("pb-vis-mobile"),
            Visibility::All | Visibility::None => None,
        }
    }
}

/// A block's background preset: the site's own section
/// backgrounds, never an arbitrary colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockBackground {
    /// No background (the page's own).
    #[default]
    None,
    /// The muted tint section background.
    Muted,
    /// The accent tint section background.
    Accent,
    /// The solid accent scheme: accent background with
    /// paper text and inverted buttons (the stylesheet
    /// carries the scheme's descendant rules).
    AccentSolid,
}

/// One padding step of a block's design: a fixed scale in
/// the block stylesheet, never an arbitrary length.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadStep {
    /// No added padding.
    #[default]
    None,
    /// The small step.
    Small,
    /// The medium step.
    Medium,
    /// The large step.
    Large,
}

/// A block's width preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockWidth {
    /// Inside the content container (the default).
    #[default]
    Contained,
    /// Breaking out to the full viewport width.
    Full,
}

/// A block's text alignment preset. The default keeps
/// whatever alignment the block type itself bakes in
/// (heroes centre, rich text starts); a chosen alignment
/// overrides it for the whole section.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockAlign {
    /// The block type's own alignment (the default).
    #[default]
    Default,
    /// Left-aligned text.
    Left,
    /// Centred text.
    Center,
    /// Right-aligned text.
    Right,
}

impl BlockAlign {
    /// Whether this is the default alignment (the
    /// serialisation skip predicate for the design field).
    fn is_default(align: &BlockAlign) -> bool {
        matches!(align, BlockAlign::Default)
    }
}

/// A block's optional design presets (background,
/// vertical padding, width, alignment). All-default is
/// the stored shape of every pre-design block: the whole
/// object is omitted from the serialisation then, so
/// untouched blocks stay byte-identical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDesign {
    /// Background preset (a colour scheme: background,
    /// text and buttons move together in the stylesheet).
    #[serde(default)]
    pub bg: BlockBackground,
    /// Padding above the block.
    #[serde(default)]
    pub pad_top: PadStep,
    /// Padding below the block.
    #[serde(default)]
    pub pad_bottom: PadStep,
    /// Width preset.
    #[serde(default)]
    pub width: BlockWidth,
    /// Text alignment preset. Skipped at the default when
    /// serialising: designs stored before alignment
    /// existed carry no `align` key, and re-storing one
    /// must stay byte-identical until an alignment is
    /// actually chosen.
    #[serde(default, skip_serializing_if = "BlockAlign::is_default")]
    pub align: BlockAlign,
}

impl BlockDesign {
    /// Whether every preset is at its default (the
    /// serialisation omits the object then).
    fn is_default(design: &BlockDesign) -> bool {
        *design == BlockDesign::default()
    }

    /// The wrapper classes the design maps to, in a
    /// stable order; empty when all-default.
    pub fn wrapper_classes(&self) -> Vec<&'static str> {
        let mut classes = Vec::new();
        match self.bg {
            BlockBackground::Muted => classes.push("pb-bg-muted"),
            BlockBackground::Accent => classes.push("pb-bg-accent"),
            BlockBackground::AccentSolid => classes.push("pb-bg-accent-solid"),
            BlockBackground::None => {}
        }
        match self.align {
            BlockAlign::Left => classes.push("pb-align-left"),
            BlockAlign::Center => classes.push("pb-align-center"),
            BlockAlign::Right => classes.push("pb-align-right"),
            BlockAlign::Default => {}
        }
        match self.pad_top {
            PadStep::Small => classes.push("pb-pt-s"),
            PadStep::Medium => classes.push("pb-pt-m"),
            PadStep::Large => classes.push("pb-pt-l"),
            PadStep::None => {}
        }
        match self.pad_bottom {
            PadStep::Small => classes.push("pb-pb-s"),
            PadStep::Medium => classes.push("pb-pb-m"),
            PadStep::Large => classes.push("pb-pb-l"),
            PadStep::None => {}
        }
        if self.width == BlockWidth::Full {
            classes.push("pb-full");
        }
        classes
    }
}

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

/// One slide of a [`PageBlock::Slideshow`]: an uploaded
/// image with an optional caption.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlideItem {
    /// Uploaded image path (`/static/images/uploads/…`).
    pub image_path: String,
    /// Caption under the image.
    #[serde(default)]
    pub caption: String,
}

/// One column of a [`PageBlock::Columns`]: a headline, a
/// Markdown text, an optional uploaded image and an
/// optional link over the whole column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnItem {
    /// The column's headline.
    #[serde(default)]
    pub title: String,
    /// Markdown source.
    #[serde(default)]
    pub text: String,
    /// Uploaded image path; empty shows no image.
    #[serde(default)]
    pub image_path: String,
    /// Link destination for the column; empty unlinked.
    #[serde(default)]
    pub link_url: String,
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
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// Free text in Markdown — the body discipline,
    /// block-sized. Embed shortcodes work here as they do
    /// in a landing body.
    RichText {
        /// Markdown source.
        #[serde(default)]
        body: String,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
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
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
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
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// One product showcase — the blog embed's card,
    /// rendered by the same expansion, so purchasability,
    /// stock states and CSRF behaviour are identical.
    Product {
        /// The product's ID.
        product_id: i64,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// One category showcase — the blog embed's grid,
    /// same expansion as [`PageBlock::Product`].
    Category {
        /// The (product) category's ID.
        category_id: i64,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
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
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// Question/answer pairs, an accordion on the
    /// storefront.
    Faq {
        /// The pairs, in display order.
        #[serde(default)]
        items: Vec<FaqItem>,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// Vertical room, or a rule: `space` or `divider`.
    Spacer {
        /// `space` (room only) or `divider` (a rule).
        #[serde(default)]
        style: String,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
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
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// A slideshow of uploaded images: a CSS scroll-snap
    /// carousel, no script, no autoplay.
    Slideshow {
        /// The slides, in display order (2–6).
        #[serde(default)]
        slides: Vec<SlideItem>,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// One product, presented large — the product embed's
    /// purchasability rules at feature size, expanded by
    /// the same batch machinery.
    FeaturedProduct {
        /// The product's ID.
        product_id: i64,
        /// A manual description, shown when the product
        /// carries none of its own (and overriding it when
        /// both exist is NOT done: the catalogue's own
        /// description wins — see the render).
        #[serde(default)]
        description: String,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// A row of text columns (2–4) — the multicolumn
    /// shape without nested blocks.
    Columns {
        /// The columns, in display order.
        #[serde(default)]
        items: Vec<ColumnItem>,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// A grid of category cards for the picked categories
    /// (1–8); a missing or non-public category renders
    /// nothing, like the category embed.
    CategoryList {
        /// The (product) categories' IDs, in display order.
        #[serde(default)]
        category_ids: Vec<i64>,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// A product grid fed by the catalogue: the newest
    /// public products, the best sellers, or a hand-picked
    /// list — rendered as the catalogue's own cards through
    /// the expansion pipeline (CMS_SPEC §10).
    ProductGrid {
        /// The feed: `newest`, `ranking` or `manual`;
        /// anything else normalises to `newest`.
        #[serde(default)]
        source: String,
        /// How many products an automatic feed shows:
        /// 4, 8 or 12 (anything else normalises to 8).
        /// Manual mode ignores it — the list is the count.
        #[serde(default)]
        count: i64,
        /// The hand-picked products' IDs, in display
        /// order (manual mode only; kept, unused, in the
        /// automatic modes so switching loses nothing).
        #[serde(default)]
        product_ids: Vec<i64>,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// The newest published blog posts as cards
    /// (CMS_SPEC §10); renders nothing while no post is
    /// live.
    LatestPosts {
        /// How many posts: 2, 3 or 4 (anything else
        /// normalises to 3).
        #[serde(default)]
        count: i64,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// The mail-magazine signup form (CMS_SPEC §10). The
    /// form posts to the newsletter endpoint, which
    /// records consent through the member subscription
    /// service — the block itself stores only copy.
    Newsletter {
        /// The form's heading; empty renders the default
        /// 「メールマガジン登録」.
        #[serde(default)]
        heading: String,
        /// The note under the heading; empty renders none.
        #[serde(default)]
        note: String,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// The newest publicly displayable reviews across the
    /// catalogue (CMS_SPEC §10): product name, stars, an
    /// excerpt and a link to the product. All stored
    /// reviews are post-delivery by construction (the
    /// write path enforces it); the read filters to
    /// unhidden reviews of public products.
    RecentReviews {
        /// How many reviews: 3, 4 or 6 (anything else
        /// normalises to 3).
        #[serde(default)]
        count: i64,
        /// Where the block shows: it stays in the stored
        /// list, the editor and revisions whatever the
        /// value; `none` is skipped by every public render
        /// and by excerpt derivation.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The block's design presets; omitted from the
        /// serialisation when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
    },
    /// A container: child blocks rendered in order inside
    /// the group's own design wrapper (Shopify's
    /// section-with-blocks shape, one level deep — a
    /// child is never itself a group, enforced at parse
    /// and at validation). The group's only content is
    /// its children.
    Group {
        /// The child blocks, in render order.
        #[serde(default)]
        children: Vec<PageBlock>,
        /// Where the group shows: hiding the group hides
        /// every child with it.
        #[serde(default, skip_serializing_if = "Visibility::is_all")]
        visibility: Visibility,
        /// The group's design presets, wrapping the whole
        /// group; omitted when all-default.
        #[serde(default, skip_serializing_if = "BlockDesign::is_default")]
        design: BlockDesign,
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
            PageBlock::Slideshow { .. } => "slideshow",
            PageBlock::FeaturedProduct { .. } => "featured_product",
            PageBlock::Columns { .. } => "columns",
            PageBlock::CategoryList { .. } => "category_list",
            PageBlock::ProductGrid { .. } => "product_grid",
            PageBlock::LatestPosts { .. } => "latest_posts",
            PageBlock::Newsletter { .. } => "newsletter",
            PageBlock::RecentReviews { .. } => "recent_reviews",
            PageBlock::Group { .. } => "group",
        }
    }

    /// The block type's Japanese editor label.
    pub fn type_label(&self) -> &'static str {
        type_label(self.type_key())
    }

    /// Where the block shows.
    pub fn visibility(&self) -> Visibility {
        match self {
            PageBlock::Hero { visibility, .. }
            | PageBlock::RichText { visibility, .. }
            | PageBlock::Image { visibility, .. }
            | PageBlock::ImageText { visibility, .. }
            | PageBlock::Product { visibility, .. }
            | PageBlock::Category { visibility, .. }
            | PageBlock::Cta { visibility, .. }
            | PageBlock::Faq { visibility, .. }
            | PageBlock::Spacer { visibility, .. }
            | PageBlock::Html { visibility, .. }
            | PageBlock::Slideshow { visibility, .. }
            | PageBlock::FeaturedProduct { visibility, .. }
            | PageBlock::Columns { visibility, .. }
            | PageBlock::CategoryList { visibility, .. }
            | PageBlock::ProductGrid { visibility, .. }
            | PageBlock::LatestPosts { visibility, .. }
            | PageBlock::Newsletter { visibility, .. }
            | PageBlock::RecentReviews { visibility, .. }
            | PageBlock::Group { visibility, .. } => *visibility,
        }
    }

    /// The block's design presets.
    pub fn design(&self) -> &BlockDesign {
        match self {
            PageBlock::Hero { design, .. }
            | PageBlock::RichText { design, .. }
            | PageBlock::Image { design, .. }
            | PageBlock::ImageText { design, .. }
            | PageBlock::Product { design, .. }
            | PageBlock::Category { design, .. }
            | PageBlock::Cta { design, .. }
            | PageBlock::Faq { design, .. }
            | PageBlock::Spacer { design, .. }
            | PageBlock::Html { design, .. }
            | PageBlock::Slideshow { design, .. }
            | PageBlock::FeaturedProduct { design, .. }
            | PageBlock::Columns { design, .. }
            | PageBlock::CategoryList { design, .. }
            | PageBlock::ProductGrid { design, .. }
            | PageBlock::LatestPosts { design, .. }
            | PageBlock::Newsletter { design, .. }
            | PageBlock::RecentReviews { design, .. }
            | PageBlock::Group { design, .. } => design,
        }
    }

    /// The child blocks of a group; an empty slice for
    /// every other type (only a group carries children).
    pub fn children(&self) -> &[PageBlock] {
        match self {
            PageBlock::Group { children, .. } => children,
            _ => &[],
        }
    }

    /// Whether the block is hidden from public renders
    /// entirely (visibility `none`): it stays in the
    /// stored list, the editor and revisions, while the
    /// storefront, the blog and excerpt derivation all
    /// skip it.
    pub fn is_hidden(&self) -> bool {
        self.visibility() == Visibility::None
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
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "rich_text" => Some(PageBlock::RichText {
                body: String::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "image" => Some(PageBlock::Image {
                image_path: String::new(),
                caption: String::new(),
                alt: String::new(),
                link_url: String::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "image_text" => Some(PageBlock::ImageText {
                image_path: String::new(),
                headline: String::new(),
                body: String::new(),
                image_side: "left".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "product" => Some(PageBlock::Product {
                product_id: 0,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "category" => Some(PageBlock::Category {
                category_id: 0,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "cta" => Some(PageBlock::Cta {
                text: String::new(),
                button_label: String::new(),
                button_url: String::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "faq" => Some(PageBlock::Faq {
                items: Vec::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "spacer" => Some(PageBlock::Spacer {
                style: "space".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "html" => Some(PageBlock::Html {
                html: String::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "slideshow" => Some(PageBlock::Slideshow {
                slides: Vec::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "featured_product" => Some(PageBlock::FeaturedProduct {
                product_id: 0,
                description: String::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "columns" => Some(PageBlock::Columns {
                items: Vec::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "category_list" => Some(PageBlock::CategoryList {
                category_ids: Vec::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "product_grid" => Some(PageBlock::ProductGrid {
                source: "newest".to_string(),
                count: 8,
                product_ids: Vec::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "latest_posts" => Some(PageBlock::LatestPosts {
                count: 3,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "newsletter" => Some(PageBlock::Newsletter {
                heading: String::new(),
                note: String::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "recent_reviews" => Some(PageBlock::RecentReviews {
                count: 3,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            "group" => Some(PageBlock::Group {
                children: Vec::new(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }),
            _ => None,
        }
    }
}

/// The Japanese editor label of one block type key.
pub fn type_label(key: &str) -> &'static str {
    BLOCK_TYPES
        .iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, label, _)| *label)
        .unwrap_or("ブロック")
}

/// The one-line Japanese description of one block type
/// key, shown on the editor's add-block picker cards.
pub fn type_description(key: &str) -> &'static str {
    BLOCK_TYPES
        .iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, _, description)| *description)
        .unwrap_or("")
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
    let mut value: serde_json::Value =
        serde_json::from_str(raw).map_err(|_| "ブロックのデータ形式が不正です。".to_string())?;
    // The pre-visibility stored shape carried a `hidden`
    // boolean instead of `visibility`: migrate on read —
    // `hidden: true` with no `visibility` key means
    // `none`; the key itself is dropped either way, so
    // nothing ever writes it again and the next save
    // stores the new shape.
    if let Some(items) = value.as_array_mut() {
        for item in items {
            migrate_hidden_key(item);
        }
    }
    // `children` belongs to the group variant alone: any
    // other block carrying the key is refused here, before
    // the typed parse could silently drop it — and a
    // group inside a group is refused the same way, so
    // containers stay exactly one level deep however the
    // payload was produced (editor, paste or undo).
    if let Some(items) = value.as_array() {
        for item in items {
            check_children_shape(item)?;
        }
    }
    serde_json::from_value(value).map_err(|_| "ブロックのデータ形式が不正です。".to_string())
}

/// Migrates the pre-visibility `hidden` key on one block
/// object, recursing into a group's children (the stored
/// shape migration [`parse_blocks`] documents).
fn migrate_hidden_key(item: &mut serde_json::Value) {
    let Some(object) = item.as_object_mut() else {
        return;
    };
    let hidden = object
        .remove("hidden")
        .and_then(|flag| flag.as_bool())
        .unwrap_or(false);
    if hidden && !object.contains_key("visibility") {
        object.insert(
            "visibility".to_string(),
            serde_json::Value::String("none".to_string()),
        );
    }
    if let Some(children) = object.get_mut("children").and_then(|c| c.as_array_mut()) {
        for child in children {
            migrate_hidden_key(child);
        }
    }
}

/// Refuses a `children` key anywhere it does not belong:
/// on a non-group block, or a group among a group's
/// children. Returns the parse error message.
fn check_children_shape(item: &serde_json::Value) -> Result<(), String> {
    let Some(object) = item.as_object() else {
        return Ok(());
    };
    let is_group = object.get("type").and_then(|t| t.as_str()) == Some("group");
    let Some(children) = object.get("children") else {
        return Ok(());
    };
    if !is_group {
        return Err("ブロックのデータ形式が不正です。".to_string());
    }
    let Some(children) = children.as_array() else {
        return Err("ブロックのデータ形式が不正です。".to_string());
    };
    for child in children {
        let child_is_group = child
            .as_object()
            .and_then(|o| o.get("type"))
            .and_then(|t| t.as_str())
            == Some("group");
        if child_is_group {
            return Err("ブロックのデータ形式が不正です。".to_string());
        }
        check_children_shape(child)?;
    }
    Ok(())
}

/// The total number of blocks in a list, counting a
/// group's children (the [`MAX_TOTAL_BLOCKS`] measure).
pub fn count_blocks(blocks: &[PageBlock]) -> usize {
    blocks
        .iter()
        .map(|block| 1 + count_blocks(block.children()))
        .sum()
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
    if count_blocks(blocks) > MAX_TOTAL_BLOCKS {
        return Err(format!(
            "ブロックは合計{MAX_TOTAL_BLOCKS}件までです（グループ内のブロックも数えます）。"
        ));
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
                visibility,
                design,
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
                    visibility,
                    design,
                }
            }
            PageBlock::RichText {
                body,
                visibility,
                design,
            } => {
                check_len(&body, BLOCK_BODY_MAX_CHARS, "テキスト", &mut errors);
                check_markdown_links(&body, &mut errors);
                PageBlock::RichText {
                    body,
                    visibility,
                    design,
                }
            }
            PageBlock::Image {
                image_path,
                caption,
                alt,
                link_url,
                visibility,
                design,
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
                    visibility,
                    design,
                }
            }
            PageBlock::ImageText {
                image_path,
                headline,
                body,
                image_side,
                visibility,
                design,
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
                    visibility,
                    design,
                }
            }
            PageBlock::Product {
                product_id,
                visibility,
                design,
            } => {
                if product_id <= 0 {
                    errors.push(format!("{at}（商品）の商品を選んでください。"));
                }
                PageBlock::Product {
                    product_id,
                    visibility,
                    design,
                }
            }
            PageBlock::Category {
                category_id,
                visibility,
                design,
            } => {
                if category_id <= 0 {
                    errors.push(format!("{at}（カテゴリ）のカテゴリを選んでください。"));
                }
                PageBlock::Category {
                    category_id,
                    visibility,
                    design,
                }
            }
            PageBlock::Cta {
                text,
                button_label,
                button_url,
                visibility,
                design,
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
                    visibility,
                    design,
                }
            }
            PageBlock::Faq {
                items,
                visibility,
                design,
            } => {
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
                    visibility,
                    design,
                }
            }
            PageBlock::Spacer {
                style,
                visibility,
                design,
            } => PageBlock::Spacer {
                style: if style == "divider" {
                    "divider".to_string()
                } else {
                    "space".to_string()
                },
                visibility,
                design,
            },
            PageBlock::Html {
                html,
                visibility,
                design,
            } => {
                // The owner's explicit exception: the
                // content is not inspected — only its size
                // is capped, like every other field.
                check_len(&html, HTML_MAX_CHARS, "HTML", &mut errors);
                PageBlock::Html {
                    html,
                    visibility,
                    design,
                }
            }
            PageBlock::Slideshow {
                slides,
                visibility,
                design,
            } => {
                if !(SLIDES_MIN..=SLIDES_MAX).contains(&slides.len()) {
                    errors.push(format!(
                        "{at}（スライドショー）は{SLIDES_MIN}〜{SLIDES_MAX}枚で入力してください。"
                    ));
                }
                let mut normalised_slides = Vec::with_capacity(slides.len());
                for slide in &slides {
                    let image_path = slide.image_path.trim().to_string();
                    let caption = slide.caption.trim().to_string();
                    if image_path.is_empty() || !is_upload_path(&image_path) {
                        errors.push(format!(
                            "{at}（スライドショー）の画像は、アップロード済み画像のパスを指定してください。"
                        ));
                    }
                    check_len(&caption, SHORT_TEXT_MAX_CHARS, "キャプション", &mut errors);
                    normalised_slides.push(SlideItem {
                        image_path,
                        caption,
                    });
                }
                PageBlock::Slideshow {
                    slides: normalised_slides,
                    visibility,
                    design,
                }
            }
            PageBlock::FeaturedProduct {
                product_id,
                description,
                visibility,
                design,
            } => {
                if product_id <= 0 {
                    errors.push(format!("{at}（おすすめ商品）の商品を選んでください。"));
                }
                let description = description.trim().to_string();
                check_len(
                    &description,
                    DESCRIPTION_MAX_CHARS,
                    "おすすめ商品の説明",
                    &mut errors,
                );
                PageBlock::FeaturedProduct {
                    product_id,
                    description,
                    visibility,
                    design,
                }
            }
            PageBlock::Columns {
                items,
                visibility,
                design,
            } => {
                if !(COLUMNS_MIN..=COLUMNS_MAX).contains(&items.len()) {
                    errors.push(format!(
                        "{at}（カラム）は{COLUMNS_MIN}〜{COLUMNS_MAX}件で入力してください。"
                    ));
                }
                let mut normalised_items = Vec::with_capacity(items.len());
                for item in &items {
                    let title = item.title.trim().to_string();
                    let text = item.text.trim().to_string();
                    let image_path = item.image_path.trim().to_string();
                    let link_url = item.link_url.trim().to_string();
                    check_len(&title, HEADLINE_MAX_CHARS, "カラムの見出し", &mut errors);
                    check_len(&text, COLUMN_TEXT_MAX_CHARS, "カラムの本文", &mut errors);
                    check_markdown_links(&text, &mut errors);
                    if !image_path.is_empty() && !is_upload_path(&image_path) {
                        errors.push(format!(
                            "{at}（カラム）の画像は、アップロード済み画像のパスを指定してください。"
                        ));
                    }
                    check_url(&link_url, &mut errors);
                    normalised_items.push(ColumnItem {
                        title,
                        text,
                        image_path,
                        link_url,
                    });
                }
                PageBlock::Columns {
                    items: normalised_items,
                    visibility,
                    design,
                }
            }
            PageBlock::CategoryList {
                category_ids,
                visibility,
                design,
            } => {
                if category_ids.is_empty() || category_ids.len() > CATEGORY_LIST_MAX {
                    errors.push(format!(
                        "{at}（カテゴリ一覧）は1〜{CATEGORY_LIST_MAX}件で選んでください。"
                    ));
                }
                if category_ids.iter().any(|id| *id <= 0) {
                    errors.push(format!("{at}（カテゴリ一覧）のカテゴリを選んでください。"));
                }
                let mut seen: Vec<i64> = Vec::new();
                if category_ids.iter().any(|id| {
                    if seen.contains(id) {
                        true
                    } else {
                        seen.push(*id);
                        false
                    }
                }) {
                    errors.push(format!(
                        "{at}（カテゴリ一覧）に同じカテゴリが重複しています。"
                    ));
                }
                PageBlock::CategoryList {
                    category_ids,
                    visibility,
                    design,
                }
            }
            PageBlock::ProductGrid {
                source,
                count,
                product_ids,
                visibility,
                design,
            } => {
                let source = if source == "ranking" || source == "manual" {
                    source
                } else {
                    "newest".to_string()
                };
                let count = if count == 4 || count == 12 { count } else { 8 };
                if source == "manual" {
                    if product_ids.is_empty() || product_ids.len() > PRODUCT_GRID_MAX {
                        errors.push(format!(
                            "{at}（商品グリッド）の商品は1〜{PRODUCT_GRID_MAX}件で選んでください。"
                        ));
                    }
                    if product_ids.iter().any(|id| *id <= 0) {
                        errors.push(format!("{at}（商品グリッド）の商品を選んでください。"));
                    }
                    let mut seen: Vec<i64> = Vec::new();
                    if product_ids.iter().any(|id| {
                        if seen.contains(id) {
                            true
                        } else {
                            seen.push(*id);
                            false
                        }
                    }) {
                        errors.push(format!("{at}（商品グリッド）に同じ商品が重複しています。"));
                    }
                }
                // The automatic modes keep the stored picks
                // untouched: switching the source in the
                // editor must not silently discard them.
                PageBlock::ProductGrid {
                    source,
                    count,
                    product_ids,
                    visibility,
                    design,
                }
            }
            PageBlock::LatestPosts {
                count,
                visibility,
                design,
            } => {
                let count = if count == 2 || count == 4 { count } else { 3 };
                PageBlock::LatestPosts {
                    count,
                    visibility,
                    design,
                }
            }
            PageBlock::Newsletter {
                heading,
                note,
                visibility,
                design,
            } => {
                let heading = heading.trim().to_string();
                let note = note.trim().to_string();
                check_len(&heading, HEADLINE_MAX_CHARS, "見出し", &mut errors);
                check_len(&note, TEXT_MAX_CHARS, "補足文", &mut errors);
                PageBlock::Newsletter {
                    heading,
                    note,
                    visibility,
                    design,
                }
            }
            PageBlock::RecentReviews {
                count,
                visibility,
                design,
            } => {
                let count = if count == 4 || count == 6 { count } else { 3 };
                PageBlock::RecentReviews {
                    count,
                    visibility,
                    design,
                }
            }
            PageBlock::Group {
                children,
                visibility,
                design,
            } => {
                if children.len() > MAX_GROUP_CHILDREN {
                    errors.push(format!(
                        "{at}（グループ）にはブロックは{MAX_GROUP_CHILDREN}件までです。"
                    ));
                }
                if children
                    .iter()
                    .any(|child| matches!(child, PageBlock::Group { .. }))
                {
                    errors.push(format!("{at}（グループ）の中にグループは入れられません。"));
                }
                // The children validate through this same
                // function, so a child obeys exactly the
                // top level's rules; their failures join
                // this list as one entry (already
                // line-joined, like this function's own
                // report).
                let children = match validate_blocks(&children) {
                    Ok(normalised) => normalised,
                    Err(message) => {
                        errors.push(message);
                        children
                    }
                };
                PageBlock::Group {
                    children,
                    visibility,
                    design,
                }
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
/// A hidden block contributes nothing either: its words
/// are not public, so they stay out of excerpts and the
/// feed.
pub fn plain_text(blocks: &[PageBlock]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for block in blocks {
        if block.is_hidden() {
            continue;
        }
        match block {
            PageBlock::Hero {
                headline, subtext, ..
            } => {
                parts.push(headline.clone());
                if !subtext.is_empty() {
                    parts.push(subtext.clone());
                }
            }
            PageBlock::RichText { body, .. } => parts.push(body.clone()),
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
            PageBlock::Faq { items, .. } => {
                for item in items {
                    parts.push(item.question.clone());
                    parts.push(item.answer.clone());
                }
            }
            PageBlock::Slideshow { slides, .. } => {
                for slide in slides {
                    if !slide.caption.is_empty() {
                        parts.push(slide.caption.clone());
                    }
                }
            }
            PageBlock::FeaturedProduct { description, .. } => {
                if !description.is_empty() {
                    parts.push(description.clone());
                }
            }
            PageBlock::Columns { items, .. } => {
                for item in items {
                    if !item.title.is_empty() {
                        parts.push(item.title.clone());
                    }
                    if !item.text.is_empty() {
                        parts.push(item.text.clone());
                    }
                }
            }
            PageBlock::Newsletter { heading, note, .. } => {
                if !heading.is_empty() {
                    parts.push(heading.clone());
                }
                if !note.is_empty() {
                    parts.push(note.clone());
                }
            }
            PageBlock::Group { children, .. } => {
                let inner = plain_text(children);
                if !inner.is_empty() {
                    parts.push(inner);
                }
            }
            PageBlock::Product { .. }
            | PageBlock::Category { .. }
            | PageBlock::CategoryList { .. }
            | PageBlock::ProductGrid { .. }
            | PageBlock::LatestPosts { .. }
            | PageBlock::RecentReviews { .. }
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
    fn design_defaults_serialize_to_nothing() {
        // An all-default design omits itself, and stored
        // JSON from before alignment existed (no `align`
        // key) still parses to the default.
        let design = BlockDesign::default();
        assert!(design.wrapper_classes().is_empty());
        let parsed: BlockDesign =
            serde_json::from_str(r#"{"bg":"muted"}"#).expect("pre-alignment JSON parses");
        assert_eq!(parsed.bg, BlockBackground::Muted);
        assert_eq!(parsed.align, BlockAlign::Default);
        // A chosen alignment serialises under its own key
        // and maps to its wrapper class; the solid scheme
        // maps to its scheme class.
        let chosen = BlockDesign {
            bg: BlockBackground::AccentSolid,
            align: BlockAlign::Center,
            ..BlockDesign::default()
        };
        let json = serde_json::to_string(&chosen).expect("design serialises");
        assert!(json.contains(r#""bg":"accent_solid""#), "{json}");
        assert!(json.contains(r#""align":"center""#), "{json}");
        assert_eq!(
            chosen.wrapper_classes(),
            vec!["pb-bg-accent-solid", "pb-align-center"]
        );
        let back: BlockDesign = serde_json::from_str(&json).expect("own JSON parses");
        assert_eq!(back, chosen);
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
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::Spacer {
                style: "divider".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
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
            visibility: Visibility::All,
            design: BlockDesign::default(),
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
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }];
        assert!(validate_blocks(&bad_url).is_err());
        let bad_image = vec![PageBlock::Image {
            image_path: "https://example.com/x.png".to_string(),
            caption: String::new(),
            alt: String::new(),
            link_url: String::new(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }];
        assert!(validate_blocks(&bad_image).is_err());
        let too_many: Vec<PageBlock> = (0..=MAX_BLOCKS)
            .map(|_| PageBlock::Spacer {
                style: "space".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            })
            .collect();
        assert!(validate_blocks(&too_many).is_err());
        let no_product = vec![PageBlock::Product {
            product_id: 0,
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }];
        assert!(validate_blocks(&no_product).is_err());
    }

    #[test]
    fn html_block_is_capped_but_not_inspected() {
        let ok = vec![PageBlock::Html {
            html: "<div class=\"x\"><script>1</script></div>".to_string(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }];
        assert!(validate_blocks(&ok).is_ok());
        let big = vec![PageBlock::Html {
            html: "あ".repeat(HTML_MAX_CHARS + 1),
            visibility: Visibility::All,
            design: BlockDesign::default(),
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
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::Html {
                html: "<p>生HTML</p>".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::Product {
                product_id: 3,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
            PageBlock::RichText {
                body: "本文です".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
        ];
        let text = plain_text(&blocks);
        assert!(text.contains("見出し"));
        assert!(text.contains("本文です"));
        assert!(!text.contains("生HTML"));
    }

    #[test]
    fn hidden_shape_migrates_to_visibility_none() {
        // A stored list written before the visibility field
        // existed has no `visibility` key: it parses as
        // visible, and its canonical storage form stays
        // key-free.
        let blocks = parse_blocks(r#"[{"type":"spacer","style":"divider"}]"#).expect("parses");
        assert!(!blocks[0].is_hidden());
        assert!(!to_storage(&blocks).contains("visibility"));
        // The pre-visibility `hidden: true` shape still
        // loads and means `none`; the key is never written
        // again — storage carries `visibility` only.
        let blocks =
            parse_blocks(r#"[{"type":"spacer","style":"divider","hidden":true}]"#).expect("parses");
        assert!(blocks[0].is_hidden());
        let stored = to_storage(&blocks);
        assert!(stored.contains(r#""visibility":"none""#));
        assert!(!stored.contains("hidden"));
        assert_eq!(parse_blocks(&stored), Ok(blocks));
    }

    #[test]
    fn validate_preserves_visibility_none() {
        let blocks = vec![PageBlock::RichText {
            body: "下書きの段落".to_string(),
            visibility: Visibility::None,
            design: BlockDesign::default(),
        }];
        let out = validate_blocks(&blocks).expect("valid");
        assert!(out[0].is_hidden());
    }

    #[test]
    fn plain_text_skips_hidden_blocks() {
        let blocks = vec![
            PageBlock::Hero {
                headline: "隠れた見出し".to_string(),
                subtext: String::new(),
                image_path: String::new(),
                cta_label: String::new(),
                cta_url: String::new(),
                visibility: Visibility::None,
                design: BlockDesign::default(),
            },
            PageBlock::RichText {
                body: "見える本文".to_string(),
                visibility: Visibility::All,
                design: BlockDesign::default(),
            },
        ];
        let text = plain_text(&blocks);
        assert!(!text.contains("隠れた見出し"));
        assert!(text.contains("見える本文"));
    }
    #[test]
    fn design_and_device_visibility_round_trip() {
        // All-default design + visibility write no keys at
        // all: a pre-design stored block stays byte-stable.
        let blocks = vec![PageBlock::Spacer {
            style: "space".to_string(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }];
        let stored = to_storage(&blocks);
        assert!(!stored.contains("design"));
        assert!(!stored.contains("visibility"));
        assert_eq!(parse_blocks(&stored), Ok(blocks));
        // Non-default values round-trip exactly.
        let blocks = parse_blocks(
            r#"[{"type":"spacer","style":"space","visibility":"mobile","design":{"bg":"muted","pad_top":"large","width":"full"}}]"#,
        )
        .expect("parses");
        assert_eq!(blocks[0].visibility(), Visibility::Mobile);
        assert_eq!(blocks[0].design().bg, BlockBackground::Muted);
        assert_eq!(blocks[0].design().pad_top, PadStep::Large);
        assert_eq!(blocks[0].design().width, BlockWidth::Full);
        assert_eq!(parse_blocks(&to_storage(&blocks)), Ok(blocks));
        // Unknown enum values are refused at parse, so a
        // stored design can never name a class that does
        // not exist.
        assert!(parse_blocks(r#"[{"type":"spacer","visibility":"everywhere"}]"#).is_err());
        assert!(parse_blocks(r#"[{"type":"spacer","design":{"bg":"pink"}}]"#).is_err());
    }

    #[test]
    fn new_block_types_validate() {
        let slide = |path: &str| SlideItem {
            image_path: path.to_string(),
            caption: String::new(),
        };
        let show = |slides: Vec<SlideItem>| {
            vec![PageBlock::Slideshow {
                slides,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }]
        };
        assert!(
            validate_blocks(&show(vec![
                slide("/static/images/uploads/a.png"),
                slide("/static/images/uploads/b.png"),
            ]))
            .is_ok()
        );
        assert!(validate_blocks(&show(vec![slide("/static/images/uploads/a.png")])).is_err());
        assert!(
            validate_blocks(&show(vec![
                slide("https://example.com/a.png"),
                slide("/static/images/uploads/b.png"),
            ]))
            .is_err()
        );
        let column = |title: &str| ColumnItem {
            title: title.to_string(),
            text: "本文".to_string(),
            image_path: String::new(),
            link_url: String::new(),
        };
        let cols = |items: Vec<ColumnItem>| {
            vec![PageBlock::Columns {
                items,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }]
        };
        assert!(validate_blocks(&cols(vec![column("A"), column("B")])).is_ok());
        assert!(validate_blocks(&cols(vec![column("A")])).is_err());
        let list = |ids: Vec<i64>| {
            vec![PageBlock::CategoryList {
                category_ids: ids,
                visibility: Visibility::All,
                design: BlockDesign::default(),
            }]
        };
        assert!(validate_blocks(&list(vec![3, 4])).is_ok());
        assert!(validate_blocks(&list(vec![3, 3])).is_err());
        assert!(validate_blocks(&list(vec![])).is_err());
        let featured = vec![PageBlock::FeaturedProduct {
            product_id: 0,
            description: String::new(),
            visibility: Visibility::All,
            design: BlockDesign::default(),
        }];
        assert!(validate_blocks(&featured).is_err());
    }

    /// A small rich-text block for the group tests.
    fn leaf(body: &str) -> PageBlock {
        PageBlock::RichText {
            body: body.to_string(),
            visibility: Visibility::All,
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

    /// The save path's composition: parse, then the
    /// normalising validation (what the content services
    /// run before anything is stored).
    fn saved(json: &str) -> Result<Vec<PageBlock>, String> {
        parse_blocks(json).and_then(|blocks| validate_blocks(&blocks))
    }

    #[test]
    fn block_types_cover_the_nineteen_types() {
        assert_eq!(BLOCK_TYPES.len(), 19);
        for key in [
            "product_grid",
            "latest_posts",
            "newsletter",
            "recent_reviews",
        ] {
            assert!(PageBlock::empty(key).is_some(), "missing empty for {key}");
        }
    }

    #[test]
    fn product_grid_manual_mode_requires_picks_without_duplicates() {
        let base = r#"[{"type":"product_grid","source":"manual","product_ids":[]}]"#;
        assert!(saved(base).is_err());
        let dup = r#"[{"type":"product_grid","source":"manual","product_ids":[3,3]}]"#;
        assert!(saved(dup).is_err());
        let ok = saved(r#"[{"type":"product_grid","source":"manual","product_ids":[3,5]}]"#)
            .expect("valid manual grid");
        match &ok[0] {
            PageBlock::ProductGrid {
                source,
                product_ids,
                ..
            } => {
                assert_eq!(source, "manual");
                assert_eq!(product_ids, &vec![3, 5]);
            }
            other => panic!("expected product grid, got {other:?}"),
        }
    }

    #[test]
    fn product_grid_normalises_source_and_count_and_keeps_picks() {
        let blocks =
            saved(r#"[{"type":"product_grid","source":"weird","count":7,"product_ids":[9]}]"#)
                .expect("normalising grid");
        match &blocks[0] {
            PageBlock::ProductGrid {
                source,
                count,
                product_ids,
                ..
            } => {
                assert_eq!(source, "newest");
                assert_eq!(*count, 8);
                assert_eq!(product_ids, &vec![9]);
            }
            other => panic!("expected product grid, got {other:?}"),
        }
    }

    #[test]
    fn feed_block_counts_normalise_to_their_sets() {
        let posts = saved(r#"[{"type":"latest_posts","count":9}]"#).expect("posts");
        match &posts[0] {
            PageBlock::LatestPosts { count, .. } => assert_eq!(*count, 3),
            other => panic!("expected latest posts, got {other:?}"),
        }
        let reviews = saved(r#"[{"type":"recent_reviews","count":6}]"#).expect("reviews");
        match &reviews[0] {
            PageBlock::RecentReviews { count, .. } => assert_eq!(*count, 6),
            other => panic!("expected recent reviews, got {other:?}"),
        }
    }

    #[test]
    fn newsletter_copy_is_capped_and_feeds_plain_text() {
        let long_heading = "あ".repeat(121);
        let json = format!(r#"[{{"type":"newsletter","heading":"{long_heading}","note":""}}]"#);
        assert!(saved(&json).is_err());
        let blocks = saved(
            r#"[{"type":"newsletter","heading":"新着をお届け","note":"週に1回だけ送ります"}]"#,
        )
        .expect("newsletter");
        let text = plain_text(&blocks);
        assert!(text.contains("新着をお届け"));
        assert!(text.contains("週に1回だけ送ります"));
    }

    #[test]
    fn group_with_children_parses_and_round_trips() {
        let raw = r#"[{"type":"group","children":[
            {"type":"rich_text","body":"子1"},
            {"type":"spacer","size":"medium"}
        ]}]"#;
        let blocks = parse_blocks(raw).expect("group parses");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].children().len(), 2);
        let stored = to_storage(&blocks);
        assert!(stored.contains("\"type\":\"group\""));
        assert_eq!(parse_blocks(&stored).expect("reparse"), blocks);
        assert_eq!(count_blocks(&blocks), 3);
    }

    #[test]
    fn a_children_key_on_a_leaf_is_refused_at_parse() {
        let raw = r#"[{"type":"rich_text","body":"x","children":[]}]"#;
        assert!(parse_blocks(raw).is_err());
    }

    #[test]
    fn a_group_inside_a_group_is_refused_at_parse_and_validate() {
        let raw = r#"[{"type":"group","children":[{"type":"group","children":[]}]}]"#;
        assert!(parse_blocks(raw).is_err());
        let built = vec![group(vec![group(vec![])])];
        assert!(validate_blocks(&built).is_err());
    }

    #[test]
    fn group_child_cap_is_enforced() {
        let eleven: Vec<PageBlock> = (0..11).map(|i| leaf(&format!("子{i}"))).collect();
        assert!(validate_blocks(&[group(eleven)]).is_err());
        let ten: Vec<PageBlock> = (0..10).map(|i| leaf(&format!("子{i}"))).collect();
        assert!(validate_blocks(&[group(ten)]).is_ok());
    }

    #[test]
    fn the_total_cap_counts_children() {
        // Six groups of ten children: 6 top-level (fine)
        // but 66 blocks in total — over the 60 cap.
        let many: Vec<PageBlock> = (0..6)
            .map(|_| group((0..10).map(|i| leaf(&format!("子{i}"))).collect()))
            .collect();
        let err = validate_blocks(&many).expect_err("total cap");
        assert!(err.contains("合計"));
        // Five groups of ten: 55 in total — fine.
        let ok: Vec<PageBlock> = (0..5)
            .map(|_| group((0..10).map(|i| leaf(&format!("子{i}"))).collect()))
            .collect();
        assert!(validate_blocks(&ok).is_ok());
    }

    #[test]
    fn excerpt_text_recurses_into_groups_in_order() {
        let blocks = vec![
            leaf("前"),
            group(vec![leaf("子A"), leaf("子B")]),
            leaf("後"),
        ];
        assert_eq!(plain_text(&blocks), "前\n子A\n子B\n後");
        // A hidden child contributes nothing, like a
        // hidden top-level block.
        let mut hidden_child = leaf("隠し子");
        if let PageBlock::RichText { visibility, .. } = &mut hidden_child {
            *visibility = Visibility::None;
        }
        let blocks = vec![group(vec![leaf("見える子"), hidden_child])];
        assert_eq!(plain_text(&blocks), "見える子");
    }

    #[test]
    fn the_legacy_hidden_key_migrates_inside_groups_too() {
        let raw = r#"[{"type":"group","children":[
            {"type":"rich_text","body":"子","hidden":true}
        ]}]"#;
        let blocks = parse_blocks(raw).expect("legacy child parses");
        assert_eq!(blocks[0].children()[0].visibility(), Visibility::None);
        let stored = to_storage(&blocks);
        assert!(!stored.contains("hidden"));
    }
}

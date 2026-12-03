//! Google product feed service (MERCHANT_FEATURES_SPEC
//! section 6): renders the Merchant Center RSS document
//! for every public product, per request, from the same
//! product rows the storefront shows — so the feed's
//! price is the effective (sale-aware) price and its
//! availability is the storefront's stock state, never a
//! second copy of either rule.

use sqlx::PgPool;

use crate::error::AppError;
use crate::models::Product;
use crate::repositories::product_repository;
use crate::util::xml::escape_xml;

/// The longest description the feed carries, in
/// characters: Merchant Center accepts far more, but a
/// feed entry is a summary — the product page holds the
/// full text.
const FEED_DESCRIPTION_MAX_CHARS: usize = 1000;

/// One feed entry, shaped from a product: plain values
/// only, so the renderer is testable without a database
/// row.
struct FeedItem {
    /// Product ID (`g:id`).
    id: i64,
    /// Product name.
    title: String,
    /// Plain-text description, capped.
    description: String,
    /// Product page URL.
    link: String,
    /// Absolute image URL; `None` omits `image_link`.
    image_link: Option<String>,
    /// Effective price in yen.
    price_yen: i64,
    /// `in_stock` or `out_of_stock`.
    availability: &'static str,
    /// Product brand, or the shop name when unset.
    brand: String,
}

impl FeedItem {
    /// Shapes one product into its feed entry under the
    /// given public base URL and shop name.
    fn from_product(product: &Product, base_url: &str, shop_name: &str) -> Self {
        Self {
            id: product.id,
            title: product.name.clone(),
            description: plain_text(&product.description),
            link: format!("{base_url}/products/{}", product.id),
            image_link: if product.image_path.trim().is_empty() {
                None
            } else if product.image_path.starts_with("http") {
                Some(product.image_path.clone())
            } else {
                Some(format!("{base_url}{}", product.image_path))
            },
            price_yen: product.effective_price_yen(),
            availability: availability_label(
                product.track_stock,
                product.allow_backorder,
                product.stock,
            ),
            brand: if product.brand.trim().is_empty() {
                shop_name.to_string()
            } else {
                product.brand.clone()
            },
        }
    }
}

/// The feed's availability for one product: the
/// storefront's sold-out rule (the product card's badge
/// condition) maps to `out_of_stock`; everything else —
/// in stock, backorderable, preorder — is purchasable
/// and maps to `in_stock`.
fn availability_label(track_stock: bool, allow_backorder: bool, stock: i32) -> &'static str {
    if track_stock && !allow_backorder && stock == 0 {
        "out_of_stock"
    } else {
        "in_stock"
    }
}

/// Flattens a product description for the feed:
/// whitespace runs collapse to single spaces, and the
/// result is capped at `FEED_DESCRIPTION_MAX_CHARS`
/// characters. Descriptions are stored and displayed
/// as plain text, so nothing is stripped — a `<` in
/// the text is text, and `render_item` XML-escapes
/// every value on the way out.
fn plain_text(raw: &str) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(FEED_DESCRIPTION_MAX_CHARS).collect()
}

/// Renders one `<item>`: every value passes through the
/// shared XML escaper.
fn render_item(item: &FeedItem) -> String {
    let mut xml = String::new();
    xml.push_str("    <item>\n");
    xml.push_str(&format!("      <g:id>{}</g:id>\n", item.id));
    xml.push_str(&format!(
        "      <title>{}</title>\n",
        escape_xml(&item.title)
    ));
    xml.push_str(&format!(
        "      <description>{}</description>\n",
        escape_xml(&item.description)
    ));
    xml.push_str(&format!("      <link>{}</link>\n", escape_xml(&item.link)));
    if let Some(image) = &item.image_link {
        xml.push_str(&format!(
            "      <image_link>{}</image_link>\n",
            escape_xml(image)
        ));
    }
    xml.push_str(&format!(
        "      <g:price>{} JPY</g:price>\n",
        item.price_yen
    ));
    xml.push_str(&format!(
        "      <g:availability>{}</g:availability>\n",
        item.availability
    ));
    xml.push_str("      <g:condition>new</g:condition>\n");
    xml.push_str(&format!(
        "      <g:brand>{}</g:brand>\n",
        escape_xml(&item.brand)
    ));
    xml.push_str("    </item>\n");
    xml
}

/// Builds the whole feed document for the store's public
/// base URL.
pub async fn google_feed_xml(pool: &PgPool, base_url: &str) -> Result<String, AppError> {
    let products = product_repository::feed_products(pool).await?;
    let settings = crate::services::shop_settings_service::load(pool).await;
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<rss version=\"2.0\" xmlns:g=\"http://base.google.com/ns/1.0\">\n");
    xml.push_str("  <channel>\n");
    xml.push_str(&format!(
        "    <title>{}</title>\n",
        escape_xml(&settings.shop_name)
    ));
    xml.push_str(&format!("    <link>{}</link>\n", escape_xml(base_url)));
    xml.push_str(&format!(
        "    <description>{}</description>\n",
        escape_xml(&settings.shop_name)
    ));
    for product in &products {
        xml.push_str(&render_item(&FeedItem::from_product(
            product,
            base_url,
            &settings.shop_name,
        )));
    }
    xml.push_str("  </channel>\n</rss>\n");
    Ok(xml)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_keeps_angle_brackets_and_collapses_whitespace() {
        // Descriptions are plain text: a `<` is text, not
        // a tag opener, and must reach the feed intact.
        assert_eq!(
            plain_text("対応サイズは 10cm < 20cm です\n  次の   行"),
            "対応サイズは 10cm < 20cm です 次の 行"
        );
        assert_eq!(plain_text("<送料無料> 対象商品"), "<送料無料> 対象商品");
        assert_eq!(plain_text(""), "");
        assert_eq!(plain_text("plain"), "plain");
    }

    #[test]
    fn plain_text_caps_at_the_max() {
        let long = "a".repeat(FEED_DESCRIPTION_MAX_CHARS + 500);
        assert_eq!(
            plain_text(&long).chars().count(),
            FEED_DESCRIPTION_MAX_CHARS
        );
    }

    #[test]
    fn availability_follows_the_storefront_sold_out_rule() {
        assert_eq!(availability_label(true, false, 0), "out_of_stock");
        assert_eq!(availability_label(true, false, 3), "in_stock");
        // Backorderable and untracked stock stay purchasable.
        assert_eq!(availability_label(true, true, 0), "in_stock");
        assert_eq!(availability_label(false, false, 0), "in_stock");
    }

    #[test]
    fn render_item_escapes_every_value() {
        let item = FeedItem {
            id: 42,
            title: "A & B <Special>".to_string(),
            description: "5 > 3 & 2 < 4".to_string(),
            link: "https://example.jp/products/42".to_string(),
            image_link: None,
            price_yen: 1980,
            availability: "in_stock",
            brand: "Tom & Co".to_string(),
        };
        let xml = render_item(&item);
        assert!(
            xml.contains("<title>A &amp; B &lt;Special&gt;</title>"),
            "{xml}"
        );
        assert!(xml.contains("<description>5 &gt; 3 &amp; 2 &lt; 4</description>"));
        assert!(xml.contains("<g:brand>Tom &amp; Co</g:brand>"));
        assert!(xml.contains("<g:price>1980 JPY</g:price>"));
        // No image: the element is omitted, never empty.
        assert!(!xml.contains("image_link"));
    }
}

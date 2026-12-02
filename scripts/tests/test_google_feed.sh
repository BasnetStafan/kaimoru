#!/bin/bash
# Google product feed suite (MERCHANT_FEATURES_SPEC section 6).
# Fetches /feed/google.xml from the shared dev app and checks
# the document the way Merchant Center would: well-formed
# XML (parsed, not grepped), a known product's price and
# availability against the database, a draft product absent,
# and XML escaping on a hostile product name. Fixtures are
# removed and product 5's stock is restored at the end.
source "$(dirname "$0")/lib.sh"

db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
BASE=http://127.0.0.1:3000
FEED=/tmp/gf_feed.xml

curl -s -D /tmp/gf_headers.txt $BASE/feed/google.xml -o $FEED
grep -qi '^HTTP/1.1 200' /tmp/gf_headers.txt && grep -qi 'content-type: application/xml' /tmp/gf_headers.txt \
    && ok "GF-01 the feed answers 200 as application/xml" || ng "GF-01 response"

# Parse once; every later check reads the parsed items.
python3 - <<'PY' > /tmp/gf_items.txt
import xml.etree.ElementTree as ET
ns = {'g': 'http://base.google.com/ns/1.0'}
tree = ET.parse('/tmp/gf_feed.xml')
for item in tree.getroot().iter('item'):
    gid = item.find('g:id', ns).text
    price = item.find('g:price', ns).text
    avail = item.find('g:availability', ns).text
    title = item.find('title').text
    print(f"{gid}|{price}|{avail}|{title}")
PY
[ -s /tmp/gf_items.txt ] \
    && ok "GF-01 the feed is well-formed XML with items" || ng "GF-01 parse"

# ---------- GF-02 known product, price from the one resolver ----------
P5_PRICE=$(db "SELECT price_yen FROM products WHERE id=5")
P5_SALE=$(db "SELECT COALESCE(sale_price_yen::text,'') FROM products WHERE id=5")
if [ -z "$P5_SALE" ]; then
    grep -q "^5|${P5_PRICE} JPY|" /tmp/gf_items.txt \
        && ok "GF-02 product 5 is in the feed at its price (${P5_PRICE} JPY)" \
        || ng "GF-02 product 5 price"
else
    ok "GF-02 skipped: product 5 currently has a sale price set"
fi

# ---------- GF-03 availability follows the stock state ----------
ORIG_STOCKS=$(db "SELECT string_agg(id || ':' || stock, ',') FROM product_variants WHERE product_id=5")
TRACK=$(db "SELECT track_stock AND NOT allow_backorder FROM products WHERE id=5")
if [ "$TRACK" = "t" ]; then
    db "UPDATE product_variants SET stock=0 WHERE product_id=5" >/dev/null
    curl -s $BASE/feed/google.xml -o $FEED
    python3 - <<'PY' > /tmp/gf_avail.txt
import xml.etree.ElementTree as ET
ns = {'g': 'http://base.google.com/ns/1.0'}
for item in ET.parse('/tmp/gf_feed.xml').getroot().iter('item'):
    if item.find('g:id', ns).text == '5':
        print(item.find('g:availability', ns).text)
PY
    [ "$(cat /tmp/gf_avail.txt)" = "out_of_stock" ] \
        && ok "GF-03 zero stock renders out_of_stock" || ng "GF-03 availability ($(cat /tmp/gf_avail.txt))"
    IFS=',' read -ra PAIRS <<< "$ORIG_STOCKS"
    for pair in "${PAIRS[@]}"; do
        db "UPDATE product_variants SET stock=${pair#*:} WHERE id=${pair%%:*}" >/dev/null
    done
else
    ok "GF-03 skipped: product 5 does not track stock exclusively"
fi

# ---------- GF-04 a draft product is absent ----------
IMG=$(db "SELECT image_path FROM products WHERE id=5")
TAX=$(db "SELECT tax_class_id FROM products WHERE id=5")
DRAFT=$(db "INSERT INTO products (name, price_yen, image_path, category, status, tax_class_id) VALUES ('MFフィード下書き', 500, '$IMG', 'MF検証', 'draft', $TAX) RETURNING id")
curl -s $BASE/feed/google.xml -o $FEED
grep -q 'MFフィード下書き' $FEED \
    && ng "GF-04 a draft product leaked into the feed" \
    || ok "GF-04 draft products are absent from the feed"
db "DELETE FROM products WHERE id=$DRAFT" >/dev/null

# ---------- GF-05 escaping ----------
ESC=$(db "INSERT INTO products (name, price_yen, image_path, category, status, tax_class_id) VALUES ('MF feed & <テスト>', 700, '$IMG', 'MF検証', 'public', $TAX) RETURNING id")
curl -s $BASE/feed/google.xml -o $FEED
grep -q 'MF feed &amp; &lt;テスト&gt;' $FEED \
    && python3 -c "import xml.etree.ElementTree as ET; ET.parse('/tmp/gf_feed.xml')" \
    && ok "GF-05 a hostile name is escaped and the document still parses" \
    || ng "GF-05 escaping"
db "DELETE FROM products WHERE id=$ESC" >/dev/null

result

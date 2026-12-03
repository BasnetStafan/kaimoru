#!/bin/bash
# Regression checks for the 2026-12-02 fix pass, Workstream A:
# A1 the search price sort reads the EFFECTIVE price (the one
# on the card); A2 the units-sold aggregates exclude cancelled
# orders; A3 the latest-reviews block honours the publish
# window. Fixtures are seeded straight into the dev DB with a
# FIXPASS marker and removed again at the end.
BASE=http://127.0.0.1:3000
. "$(dirname "$0")/lib.sh"
db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }

cleanup() {
  db "DELETE FROM reviews WHERE comment LIKE 'FIXPASS%'" >/dev/null
  db "DELETE FROM order_items WHERE product_name LIKE 'FIXPASS%'" >/dev/null
  db "DELETE FROM orders WHERE email = 'fixpass@example.invalid'" >/dev/null
  db "DELETE FROM content_pages WHERE slug = 'fixpass-reviews'" >/dev/null
  db "DELETE FROM products WHERE name LIKE 'FIXPASS%'" >/dev/null
}
cleanup

echo "-- A1: price sort follows the effective (sale) price"
db "INSERT INTO products (name, price_yen, image_path, category, status, sale_price_yen) VALUES ('FIXPASS A1 SALE', 5000, '', 'グッズ', 'public', 1000)" >/dev/null
db "INSERT INTO products (name, price_yen, image_path, category, status) VALUES ('FIXPASS A1 PLAIN', 2000, '', 'グッズ', 'public')" >/dev/null
curl -s "$BASE/search?q=A1&sort=price_asc" -o /tmp/fp_a1_asc.html
curl -s "$BASE/search?q=A1&sort=price_desc" -o /tmp/fp_a1_desc.html
pos() { grep -bo "$1" "$2" | head -1 | cut -d: -f1; }
[ "$(pos 'FIXPASS A1 SALE' /tmp/fp_a1_asc.html)" -lt "$(pos 'FIXPASS A1 PLAIN' /tmp/fp_a1_asc.html)" ] \
  && ok "price_asc: the 1000-yen sale product precedes the 2000-yen one" || ng "price_asc order"
[ "$(pos 'FIXPASS A1 PLAIN' /tmp/fp_a1_desc.html)" -lt "$(pos 'FIXPASS A1 SALE' /tmp/fp_a1_desc.html)" ] \
  && ok "price_desc: the 2000-yen product precedes the 1000-yen sale one" || ng "price_desc order"

echo "-- A2: cancelled orders do not count as sold"
PC=$(db "INSERT INTO products (name, price_yen, image_path, category, status) VALUES ('FIXPASS A2 CANCELLED', 3000, '', 'グッズ', 'public') RETURNING id")
PD=$(db "INSERT INTO products (name, price_yen, image_path, category, status) VALUES ('FIXPASS A2 DELIVERED', 3000, '', 'グッズ', 'public') RETURNING id")
OC=$(db "INSERT INTO orders (email, family_name, given_name, postal_code, prefecture, city, address_line, phone, subtotal_yen, shipping_yen, cod_fee_yen, total_yen, status) VALUES ('fixpass@example.invalid', 'F', 'P', '1000000', 'Tokyo', 'Chiyoda', '1-1', '000', 15000, 0, 0, 15000, 'cancelled') RETURNING id")
OD=$(db "INSERT INTO orders (email, family_name, given_name, postal_code, prefecture, city, address_line, phone, subtotal_yen, shipping_yen, cod_fee_yen, total_yen, status) VALUES ('fixpass@example.invalid', 'F', 'P', '1000000', 'Tokyo', 'Chiyoda', '1-1', '000', 3000, 0, 0, 3000, 'delivered') RETURNING id")
db "INSERT INTO order_items (order_id, product_id, product_name, unit_price_yen, quantity, variant_label) VALUES ($OC, $PC, 'FIXPASS A2 CANCELLED', 3000, 5, '')" >/dev/null
db "INSERT INTO order_items (order_id, product_id, product_name, unit_price_yen, quantity, variant_label) VALUES ($OD, $PD, 'FIXPASS A2 DELIVERED', 3000, 1, '')" >/dev/null
curl -s "$BASE/search?q=A2&sort=rating" -o /tmp/fp_a2.html
[ "$(pos 'FIXPASS A2 DELIVERED' /tmp/fp_a2.html)" -lt "$(pos 'FIXPASS A2 CANCELLED' /tmp/fp_a2.html)" ] \
  && ok "rating sort: delivered-only product outranks the cancelled-only one" || ng "rating sort sold order"
FIRST=$(curl -s "$BASE/search/suggest?q=A2" | grep -o "FIXPASS A2 [A-Z]*" | head -1)
echo "$FIRST" | grep -q "DELIVERED" && ok "suggest: delivered product suggested first" || ng "suggest order ($FIRST)"

echo "-- A3: latest-reviews block skips out-of-window products"
PI=$(db "INSERT INTO products (name, price_yen, image_path, category, status) VALUES ('FIXPASS A3 INWINDOW', 3000, '', 'グッズ', 'public') RETURNING id")
PO=$(db "INSERT INTO products (name, price_yen, image_path, category, status, publish_ends_at) VALUES ('FIXPASS A3 OUTWINDOW', 3000, '', 'グッズ', 'public', now() - interval '1 day') RETURNING id")
db "INSERT INTO reviews (product_id, user_id, order_id, rating, comment, created_at) VALUES ($PI, 8, $OD, 5, 'FIXPASS A3 in-window review', now() - interval '1 hour')" >/dev/null
db "INSERT INTO reviews (product_id, user_id, order_id, rating, comment, created_at) VALUES ($PO, 8, $OD, 5, 'FIXPASS A3 out-window review', now())" >/dev/null
db "INSERT INTO content_pages (slug, kind, title, status, blocks) VALUES ('fixpass-reviews', 'custom', 'FIXPASS reviews', 'published', '[{\"type\":\"recent_reviews\",\"count\":6}]')" >/dev/null
curl -s "$BASE/pages/fixpass-reviews" -o /tmp/fp_a3.html
grep -q "FIXPASS A3 INWINDOW" /tmp/fp_a3.html && ok "in-window product's review renders" || ng "in-window review missing"
grep -q "FIXPASS A3 OUTWINDOW" /tmp/fp_a3.html && ng "out-of-window product leaks into the block" || ok "out-of-window product absent from the block"

echo "-- B1: the campaign segment choice is submitted and stored"
PW=$(printf "Password%s" "1234")
J=/tmp/fp_jar.txt; rm -f $J
curl -s -c $J $BASE/admin/login -o /tmp/fp_login.html
curl -s -b $J -c $J -o /dev/null -X POST $BASE/admin/login --data-urlencode "email=admin@example.com" --data-urlencode "password=$PW" --data-urlencode "csrf_token=$(csrf /tmp/fp_login.html)"
SEG=$(db "INSERT INTO customer_segments (name) VALUES ('FIXPASS SEG') RETURNING id")
curl -s -b $J $BASE/admin/mail/campaigns/new -o /tmp/fp_camp.html
curl -s -b $J -o /dev/null -X POST $BASE/admin/mail/campaigns/new --data-urlencode "csrf_token=$(csrf /tmp/fp_camp.html)" --data-urlencode "form_ticket=$(ticket /tmp/fp_camp.html)" --data-urlencode "segment_id=$SEG" --data-urlencode "name=FIXPASS B1" --data-urlencode "subject=FIXPASS B1" --data-urlencode "body_html=<p>FIXPASS</p>" --data-urlencode "body_text=FIXPASS" --data-urlencode "template_id=" --data-urlencode "scheduled_at="
GOT=$(db "SELECT COALESCE(segment_id::text,'NULL') FROM email_campaigns WHERE name='FIXPASS B1'")
[ "$GOT" = "$SEG" ] && ok "campaign draft carries segment $SEG" || ng "campaign segment stored ($GOT)"
db "DELETE FROM email_campaigns WHERE name='FIXPASS B1'" >/dev/null
db "DELETE FROM customer_segments WHERE name='FIXPASS SEG'" >/dev/null

echo "-- B2: percent / free-shipping coupons save without the disabled money field"
curl -s -b $J $BASE/admin/coupons/new -o /tmp/fp_coup.html
curl -s -b $J -o /dev/null -X POST $BASE/admin/coupons --data-urlencode "csrf_token=$(csrf /tmp/fp_coup.html)" --data-urlencode "code=FIXPASS-PCT" --data-urlencode "discount_type=percent" --data-urlencode "percent=10" --data-urlencode "scope=order" --data-urlencode "product_id=" --data-urlencode "variant_id=" --data-urlencode "max_uses_total=" --data-urlencode "max_uses_per_customer=" --data-urlencode "min_subtotal_yen=0" --data-urlencode "description=FIXPASS coupon" --data-urlencode "starts_at=" --data-urlencode "ends_at="
ROW=$(db "SELECT discount_type||'/'||discount_yen||'/'||COALESCE(percent::text,'NULL') FROM coupons WHERE code='FIXPASS-PCT'")
[ "$ROW" = "percent/0/10" ] && ok "percent coupon created, yen normalised to 0" || ng "percent coupon ($ROW)"
curl -s -b $J -o /dev/null -X POST $BASE/admin/coupons --data-urlencode "csrf_token=$(csrf /tmp/fp_coup.html)" --data-urlencode "code=FIXPASS-SHIP" --data-urlencode "discount_type=free_shipping" --data-urlencode "scope=order" --data-urlencode "product_id=" --data-urlencode "variant_id=" --data-urlencode "max_uses_total=" --data-urlencode "max_uses_per_customer=" --data-urlencode "min_subtotal_yen=0" --data-urlencode "description=FIXPASS coupon" --data-urlencode "starts_at=" --data-urlencode "ends_at="
ROW=$(db "SELECT discount_type||'/'||discount_yen||'/'||COALESCE(percent::text,'NULL') FROM coupons WHERE code='FIXPASS-SHIP'")
[ "$ROW" = "free_shipping/0/NULL" ] && ok "free-shipping coupon created, money fields normalised" || ng "free-shipping coupon ($ROW)"
db "DELETE FROM coupons WHERE code LIKE 'FIXPASS-%'" >/dev/null

echo "-- B4: editor saves may exceed 64 KB; public forms keep the cap"
PID=$(db "INSERT INTO content_pages (slug, kind, title, status, blocks) VALUES ('fixpass-big', 'custom', 'FIXPASS BIG', 'published', '[]') RETURNING id")
curl -s -b $J $BASE/admin/content/pages/$PID -o /tmp/fp_page.html
python3 -c "
import json
blocks = json.dumps([{'type': 'html', 'html': 'a' * 19897} for _ in range(3)])
open('/tmp/fp_blocks.txt', 'w').write(blocks)
open('/tmp/fp_css.txt', 'w').write('b' * 19794)
"
CODE=$(curl -s -b $J -o /dev/null -w "%{http_code}" -X POST $BASE/admin/content/pages/$PID --data-urlencode "csrf_token=$(csrf /tmp/fp_page.html)" --data-urlencode "form_ticket=$(ticket /tmp/fp_page.html)" --data-urlencode "title=FIXPASS BIG" --data-urlencode "slug=fixpass-big" --data-urlencode "kind=custom" --data-urlencode "status=published" --data-urlencode "body_md=" --data-urlencode "meta_description=" --data-urlencode "layout=standard" --data-urlencode "blocks@/tmp/fp_blocks.txt" --data-urlencode "custom_css@/tmp/fp_css.txt")
LEN=$(db "SELECT LENGTH(blocks) FROM content_pages WHERE id=$PID")
[ "$CODE" != "413" ] && [ "${LEN:-0}" -gt 50000 ] && ok "79 KB editor save stored (HTTP $CODE)" || ng "editor save (HTTP $CODE, len $LEN)"
db "DELETE FROM content_pages WHERE slug='fixpass-big'" >/dev/null
curl -s $BASE/contact -o /tmp/fp_contact.html
CODE=$(curl -s -o /dev/null -w "%{http_code}" -X POST $BASE/contact --data-urlencode "csrf_token=$(csrf /tmp/fp_contact.html)" --data-urlencode "name=F" --data-urlencode "email=f@example.invalid" --data-urlencode "subject=s" --data-urlencode "message@/tmp/fp_css.txt" --data-urlencode "message2=x")
# the oversized public post: rebuild a 70 KB message file
python3 -c "open('/tmp/fp_big.txt','w').write('x' * 70000)"
CODE=$(curl -s -o /dev/null -w "%{http_code}" -X POST $BASE/contact --data-urlencode "csrf_token=$(csrf /tmp/fp_contact.html)" --data-urlencode "name=F" --data-urlencode "email=f@example.invalid" --data-urlencode "subject=s" --data-urlencode "message@/tmp/fp_big.txt")
[ "$CODE" = "413" ] && ok "public post over 64 KB still refused with 413" || ng "public cap (HTTP $CODE)"

cleanup
result

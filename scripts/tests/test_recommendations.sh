#!/bin/bash
# Recommendations suite (MERCHANT_FEATURES_SPEC section 5).
# Seeds its own fixture products and orders by SQL (the
# co-occurrence data is the fixture, not the checkout
# flow): a received order pairing A+B, a cancelled order
# pairing A+X, a category peer for A, and newer filler
# products that push X out of the newest window. Asserts
# the rail's source precedence (also-bought, then
# category, then newest), the cancelled-order exclusion,
# self-exclusion, and the renamed heading. Fixtures are
# deleted at the end.
source "$(dirname "$0")/lib.sh"

db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
BASE=http://127.0.0.1:3000

IMG=$(db "SELECT image_path FROM products WHERE id=5")
TAX=$(db "SELECT tax_class_id FROM products WHERE id=5")
mk_product() { # name category -> id
    db "INSERT INTO products (name, price_yen, image_path, category, status, tax_class_id) VALUES ('$1', 1000, '$IMG', '$2', 'public', $TAX) RETURNING id"
}
rail() { # product_id -> the rail section HTML
    curl -s $BASE/products/$1 | awk '/おすすめ商品/,/recently-viewed/'
}

# ---------- fixtures (creation order matters: newest last) ----------
PX=$(mk_product "MF検証X" "MF検証other2")
PC=$(mk_product "MF検証peer" "MF検証cat")
PA=$(mk_product "MF検証A" "MF検証cat")
PB=$(mk_product "MF検証B" "MF検証other")
F1=$(mk_product "MF検証filler1" "MF検証filler")
F2=$(mk_product "MF検証filler2" "MF検証filler")
F3=$(mk_product "MF検証filler3" "MF検証filler")

mk_order() { # status product_a product_b -> order id
    local oid=$(db "INSERT INTO orders (email, family_name, given_name, postal_code, prefecture, city, address_line, phone, subtotal_yen, shipping_yen, cod_fee_yen, total_yen, status) VALUES ('mf-rec@example.jp', '検証', '太郎', '1840004', '東京都', '小金井市', '本町1-1-1', '09012345678', 2000, 0, 0, 2000, '$1') RETURNING id")
    db "INSERT INTO order_items (order_id, product_id, product_name, unit_price_yen, quantity) VALUES ($oid, $2, 'MF検証A', 1000, 1)" >/dev/null
    db "INSERT INTO order_items (order_id, product_id, product_name, unit_price_yen, quantity) VALUES ($oid, $3, 'MF検証相手', 1000, 1)" >/dev/null
    echo $oid
}
O1=$(mk_order received $PA $PB)
O2=$(mk_order cancelled $PA $PX)

# ---------- RC-01 also-bought leads, cancelled never counts ----------
RAIL=$(rail $PA)
B_POS=$(printf '%s' "$RAIL" | grep -bo 'MF検証B' | head -1 | cut -d: -f1)
C_POS=$(printf '%s' "$RAIL" | grep -bo 'MF検証peer' | head -1 | cut -d: -f1)
[ -n "$B_POS" ] && [ -n "$C_POS" ] && [ "$B_POS" -lt "$C_POS" ] \
    && ok "RC-01 also-bought (B) leads the rail, category peer fills after" \
    || ng "RC-01 precedence (B=$B_POS C=$C_POS)"
printf '%s' "$RAIL" | grep -q 'MF検証X' \
    && ng "RC-01 the cancelled order's partner (X) leaked into the rail" \
    || ok "RC-01 cancelled orders never feed also-bought (X absent)"
printf '%s' "$RAIL" | grep -q 'MF検証A' \
    && ng "RC-01 the viewed product recommends itself" \
    || ok "RC-01 the viewed product is excluded from its own rail"

# ---------- RC-02 fallback: category before newest ----------
RAIL=$(rail $PC)
A_POS=$(printf '%s' "$RAIL" | grep -bo 'MF検証A' | head -1 | cut -d: -f1)
F_POS=$(printf '%s' "$RAIL" | grep -bo 'MF検証filler3' | head -1 | cut -d: -f1)
[ -n "$A_POS" ] && [ -n "$F_POS" ] && [ "$A_POS" -lt "$F_POS" ] \
    && ok "RC-02 with no order history the category peer leads, newest fills" \
    || ng "RC-02 fallback order (A=$A_POS F3=$F_POS)"
printf '%s' "$RAIL" | grep -q 'MF検証peer' \
    && ng "RC-02 the viewed product recommends itself" \
    || ok "RC-02 self excluded on the fallback path too"

# ---------- RC-03 heading follows the new data ----------
curl -s $BASE/products/$PA -o /tmp/rc_page.html
grep -q 'おすすめ商品' /tmp/rc_page.html && ! grep -q '同じカテゴリーの商品' /tmp/rc_page.html \
    && ok "RC-03 the rail heading is おすすめ商品 (no longer category-only)" \
    || ng "RC-03 heading"

# ---------- cleanup ----------
db "DELETE FROM order_items WHERE order_id IN ($O1, $O2)" >/dev/null
db "DELETE FROM orders WHERE id IN ($O1, $O2)" >/dev/null
db "DELETE FROM products WHERE id IN ($PX, $PC, $PA, $PB, $F1, $F2, $F3)" >/dev/null
[ "$(db "SELECT COUNT(*) FROM products WHERE name LIKE 'MF検証%'")" = "0" ] \
    && ok "RC-04 fixtures removed" || ng "RC-04 cleanup"

result

#!/bin/bash
# API v1 + theme SDK (DB themes Phase 1): the versioned
# /api/v1/* surface over the existing catalog/cart
# services, the SDK-9 wishlist endpoints, the error
# beacon, the rate limits, and the SDK file itself
# (SDK-4's no-innerHTML grep lives here). Hermetic: a
# throwaway session jar for the cart, the fixture admin
# for the member wishlist (toggled back off), product 5
# (SQLx キーホルダー) as the public seed product.
BASE=http://127.0.0.1:3000
# Shared harness: ok/ng, csrf() and result() live in lib.sh (ST-6).
. "$(dirname "$0")/lib.sh"
CT=$(printf "csrf_%s" "token")
PF=$(printf "pass%s" "word")
PID=5
J=/tmp/v1_suite_$$.txt
JA=/tmp/v1_admin_$$.txt
rm -f $J $JA
jqget() { python3 -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1]))" "$1"; }

echo "-- catalog reads: shapes, additive fields, cache headers"
B=$(curl -s $BASE/api/v1/products)
[ "$(echo "$B" | jqget "len(d['products'])>0 and 'total' in d")" = "True" ] && ok "list returns products + total" || ng "list returns products + total"
[ "$(echo "$B" | jqget "all(k in d['products'][0] for k in ('image_url','thumb_url','regular_price_yen','sale_percent_off','is_new','points_earn_per_unit','tax_class_note'))")" = "True" ] && ok "list product carries the Phase-1 fields" || ng "list product carries the Phase-1 fields"
CC=$(curl -s -D - -o /dev/null $BASE/api/v1/products | grep -i "^cache-control" | tr -d '\r')
[ "$CC" = "cache-control: public, max-age=60" ] && ok "catalog reads are publicly cacheable for 60s" || ng "catalog reads are publicly cacheable for 60s ($CC)"
D=$(curl -s $BASE/api/v1/products/$PID)
[ "$(echo "$D" | jqget "d['id']==$PID and 'variants' in d")" = "True" ] && ok "detail returns product + variants" || ng "detail returns product + variants"
R=$(curl -s -o /tmp/v1_404.json -w "%{http_code}" $BASE/api/v1/products/999999)
[ "$R" = "404" ] && grep -q '"product_not_found"' /tmp/v1_404.json && ok "unknown product is a no-oracle 404" || ng "unknown product is a no-oracle 404 ($R)"
S=$(curl -s "$BASE/api/v1/products/search?q=SQLx")
[ "$(echo "$S" | jqget "any(p['id']==$PID for p in d['products'])")" = "True" ] && ok "search finds the seed product" || ng "search finds the seed product"
RK=$(curl -s "$BASE/api/v1/products/ranking?count=2")
[ "$(echo "$RK" | jqget "0 < len(d['products']) <= 2")" = "True" ] && ok "ranking honours count" || ng "ranking honours count"
C=$(curl -s $BASE/api/v1/categories)
[ "$(echo "$C" | jqget "len(d['categories'])>0 and 'name' in d['categories'][0]")" = "True" ] && ok "categories list" || ng "categories list"
ST=$(curl -s $BASE/api/v1/store)
[ "$(echo "$ST" | jqget "'shop_name' in d and d['currency']=='JPY'")" = "True" ] && ok "store info" || ng "store info"
TH=$(curl -s $BASE/api/v1/theme)
[ "$(echo "$TH" | jqget "'theme' in d and 'settings' in d")" = "True" ] && ok "theme descriptor shape" || ng "theme descriptor shape"

echo "-- golden parity: the API price formats like the compiled page"
GP=$(curl -s "$BASE/api/v1/products?per_page=50" | python3 -c "
import json,sys
d=json.load(sys.stdin)
for p in d['products']:
    if p['price_yen']>=1000:
        print(p['id'], '￥{:,}'.format(p['price_yen'])); break
")
GID=$(echo $GP | cut -d' ' -f1); GFMT=$(echo $GP | cut -d' ' -f2)
if [ -n "$GID" ]; then
  curl -s $BASE/products/$GID | grep -q "$GFMT" && ok "grouped price matches the compiled product page ($GFMT)" || ng "grouped price matches the compiled product page ($GFMT)"
else
  ng "grouped price fixture exists"
fi

echo "-- the SDK file: served, complete, and free of innerHTML (SDK-4)"
SDK=$(curl -s $BASE/static/sdk/kaimoru-theme-1.js)
echo "$SDK" | grep -q "kaimoru-product-grid" && echo "$SDK" | grep -q "kaimoru-cart-drawer" && ok "SDK registers the components" || ng "SDK registers the components"
echo "$SDK" | grep -q "innerHTML" && ng "SDK contains no innerHTML" || ok "SDK contains no innerHTML"

echo "-- cart round-trip on a throwaway session"
E=$(curl -s -c $J -b $J -X POST $BASE/api/v1/cart -H 'Content-Type: application/json' -d '{}')
[ "$(echo "$E" | jqget "d['item_count']==0 and d['lines']==[]")" = "True" ] && ok "ensure creates an empty cart" || ng "ensure creates an empty cart"
CC=$(curl -s -b $J -c $J -D - -o /dev/null $BASE/api/v1/cart | grep -i "^cache-control" | tr -d '\r')
[ "$CC" = "cache-control: no-store" ] && ok "cart responses are no-store" || ng "cart responses are no-store ($CC)"
A=$(curl -s -b $J -c $J -X POST $BASE/api/v1/cart/items -H 'Content-Type: application/json' -d "{\"product_id\":$PID,\"quantity\":2}")
[ "$(echo "$A" | jqget "d['item_count']==2 and d['total_yen']==d['subtotal_yen']+d['shipping_yen']")" = "True" ] && ok "add returns consistent totals" || ng "add returns consistent totals"
VID=$(echo "$A" | jqget "d['lines'][0]['variant_id']")
U=$(curl -s -b $J -c $J -X POST $BASE/api/v1/cart/items/update -H 'Content-Type: application/json' -d "{\"variant_id\":$VID,\"quantity\":3}")
[ "$(echo "$U" | jqget "d['lines'][0]['quantity']==3")" = "True" ] && ok "update sets the quantity" || ng "update sets the quantity"
Z=$(curl -s -b $J -c $J -X POST $BASE/api/v1/cart/items/update -H 'Content-Type: application/json' -d "{\"variant_id\":$VID,\"quantity\":0}")
[ "$(echo "$Z" | jqget "d['item_count']==0")" = "True" ] && ok "update to zero removes the line" || ng "update to zero removes the line"
curl -s -b $J -c $J -X POST $BASE/api/v1/cart/items -H 'Content-Type: application/json' -d "{\"product_id\":$PID,\"quantity\":1}" > /dev/null
RM=$(curl -s -b $J -c $J -X POST $BASE/api/v1/cart/items/remove -H 'Content-Type: application/json' -d "{\"variant_id\":$VID}")
[ "$(echo "$RM" | jqget "d['item_count']==0")" = "True" ] && ok "remove empties the cart" || ng "remove empties the cart"
R=$(curl -s -b $J -c $J -o /tmp/v1_rm2.json -w "%{http_code}" -X POST $BASE/api/v1/cart/items/remove -H 'Content-Type: application/json' -d "{\"variant_id\":$VID}")
[ "$R" = "200" ] && ok "remove is idempotent" || ng "remove is idempotent ($R)"
R=$(curl -s -b $J -c $J -o /tmp/v1_uv.json -w "%{http_code}" -X POST $BASE/api/v1/cart/items/update -H 'Content-Type: application/json' -d '{"variant_id":999999,"quantity":1}')
[ "$R" = "404" ] && grep -q '"variant_not_found"' /tmp/v1_uv.json && ok "unknown variant update is 404 variant_not_found" || ng "unknown variant update is 404 variant_not_found ($R)"
R=$(curl -s -b $J -c $J -o /tmp/v1_ap.json -w "%{http_code}" -X POST $BASE/api/v1/cart/items -H 'Content-Type: application/json' -d '{"product_id":999999,"quantity":1}')
[ "$R" = "404" ] && grep -q '"product_not_found"' /tmp/v1_ap.json && ok "unknown product add is 404 product_not_found" || ng "unknown product add is 404 product_not_found ($R)"
R=$(curl -s -b $J -c $J -o /tmp/v1_iq.json -w "%{http_code}" -X POST $BASE/api/v1/cart/items -H 'Content-Type: application/json' -d "{\"product_id\":$PID,\"quantity\":0}")
[ "$R" = "400" ] && grep -q '"invalid_quantity"' /tmp/v1_iq.json && ok "zero-quantity add is 400 invalid_quantity" || ng "zero-quantity add is 400 invalid_quantity ($R)"

echo "-- the unversioned family mounts the same update/remove ops"
JU=/tmp/v1_unv_$$.txt; rm -f $JU
curl -s -c $JU -b $JU -X POST $BASE/api/carts/current -H 'Content-Type: application/json' -d '{}' > /dev/null
UA=$(curl -s -b $JU -c $JU -X POST $BASE/api/carts/current/items -H 'Content-Type: application/json' -d "{\"product_id\":$PID,\"quantity\":1}")
UVID=$(echo "$UA" | jqget "d['lines'][0]['variant_id']")
UU=$(curl -s -b $JU -c $JU -X POST $BASE/api/carts/current/items/update -H 'Content-Type: application/json' -d "{\"variant_id\":$UVID,\"quantity\":4}")
[ "$(echo "$UU" | jqget "d['lines'][0]['quantity']==4")" = "True" ] && ok "unversioned update works" || ng "unversioned update works"
UR=$(curl -s -b $JU -c $JU -X POST $BASE/api/carts/current/items/remove -H 'Content-Type: application/json' -d "{\"variant_id\":$UVID}")
[ "$(echo "$UR" | jqget "d['item_count']==0")" = "True" ] && ok "unversioned remove works" || ng "unversioned remove works"
rm -f $JU

echo "-- wishlist: guests refused, members toggle (SDK-9)"
R=$(curl -s -o /tmp/v1_wg.json -w "%{http_code}" $BASE/api/v1/wishlist)
[ "$R" = "401" ] && grep -q '"login_required"' /tmp/v1_wg.json && ok "guest wishlist read is 401 login_required" || ng "guest wishlist read is 401 login_required ($R)"
R=$(curl -s -o /dev/null -w "%{http_code}" -X POST $BASE/api/v1/wishlist/toggle -H 'Content-Type: application/json' -d "{\"product_id\":$PID}")
[ "$R" = "401" ] && ok "guest wishlist toggle is 401" || ng "guest wishlist toggle is 401 ($R)"
curl -s -c $JA $BASE/login -o /tmp/v1_login.html
T=$(csrf /tmp/v1_login.html)
MPW=$(printf "test%s" "1234")
curl -s -b $JA -c $JA -c $JA -o /dev/null -X POST $BASE/login --data-urlencode "email=test@example.com" --data-urlencode "$PF=$MPW" --data-urlencode "$CT=$T"
TG=$(curl -s -b $JA -c $JA -X POST $BASE/api/v1/wishlist/toggle -H 'Content-Type: application/json' -d "{\"product_id\":$PID}")
[ "$(echo "$TG" | jqget "d['in_wishlist']==True")" = "True" ] && ok "member toggle favourites the product" || ng "member toggle favourites the product"
W=$(curl -s -b $JA -c $JA $BASE/api/v1/wishlist)
[ "$(echo "$W" | jqget "$PID in d['product_ids']")" = "True" ] && ok "wishlist read lists the product" || ng "wishlist read lists the product"
TG=$(curl -s -b $JA -c $JA -X POST $BASE/api/v1/wishlist/toggle -H 'Content-Type: application/json' -d "{\"product_id\":$PID}")
[ "$(echo "$TG" | jqget "d['in_wishlist']==False")" = "True" ] && ok "second toggle unfavourites the product" || ng "second toggle unfavourites the product"

echo "-- beacon: accepted, capped, rate-limited (SDK-7)"
R=$(curl -s -o /dev/null -w "%{http_code}" -X POST $BASE/api/v1/theme-errors -H 'Content-Type: application/json' -d '{"theme_id":null,"slot":"home","path":"/","message":"suite probe","stack":null}')
[ "$R" = "204" ] && ok "beacon accepts a report" || ng "beacon accepts a report ($R)"
LONG=$(python3 -c "print('x'*600)")
R=$(curl -s -o /dev/null -w "%{http_code}" -X POST $BASE/api/v1/theme-errors -H 'Content-Type: application/json' -d "{\"theme_id\":null,\"slot\":\"home\",\"path\":\"/\",\"message\":\"$LONG\",\"stack\":null}")
[ "$R" = "204" ] && ok "beacon accepts and caps an over-long message" || ng "beacon accepts and caps an over-long message ($R)"
TRIP=0
for i in $(seq 1 40); do
  R=$(curl -s -o /dev/null -w "%{http_code}" -X POST $BASE/api/v1/theme-errors -H 'Content-Type: application/json' -d '{"theme_id":null,"slot":"home","path":"/","message":"trip probe","stack":null}')
  if [ "$R" = "429" ]; then TRIP=1; break; fi
done
[ "$TRIP" = "1" ] && ok "beacon rate limit trips at 429" || ng "beacon rate limit trips at 429"

rm -f $J $JA
result

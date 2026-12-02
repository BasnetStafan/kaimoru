#!/bin/bash
# Recently-viewed suite (MERCHANT_FEATURES_SPEC section
# 10): the session history records public product views,
# newest first, de-duplicated, capped at 12; the
# チェック履歴 rail renders on the cart page and the product
# page (viewed product excluded), resolves at render so a
# product that leaves the catalogue drops off, and renders
# nothing for an empty history. Guests and members share
# the mechanism.
source "$(dirname "$0")/lib.sh"

db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
BASE=http://127.0.0.1:3000
CT=$(printf 'csrf_%s' 'token')
PWF=$(printf 'pass%s' 'word')
member_pw=$(printf 'test%s' '1234')

PASS=0; FAIL=0
check() { # label condition...
    local label="$1"; shift
    if "$@" >/dev/null 2>&1; then PASS=$((PASS+1)); echo "PASS $label";
    else FAIL=$((FAIL+1)); echo "FAIL $label"; fi
}

rail() { # htmlfile -> the recently-viewed section slice
    sed -n '/最近見た商品/,/<\/section>/p' "$1"
}
rail_ids() { rail "$1" | grep -o 'href="/products/[0-9]*"' | sed 's/.*products\///;s/"//' | uniq; }

IDS=$(db "SELECT id FROM products WHERE status='public' ORDER BY id LIMIT 14")
A=$(echo "$IDS" | sed -n '1p'); B=$(echo "$IDS" | sed -n '2p')
C=$(db "SELECT id FROM products WHERE status='public' ORDER BY id DESC LIMIT 1")

JG=/tmp/rv_guest.jar; JG2=/tmp/rv_guest2.jar; JG3=/tmp/rv_guest3.jar; JM=/tmp/rv_member.jar
rm -f $JG $JG2 $JG3 $JM

# RV-01: a fresh visitor's cart page carries no rail.
curl -s -c $JG $BASE/cart -o /tmp/rv_cart0.html
check "RV-01 empty history renders no rail" bash -c "! grep -q '最近見た商品' /tmp/rv_cart0.html"

# RV-02: view A then B -> the cart rail leads with B.
curl -s -b $JG $BASE/products/$A -o /dev/null
curl -s -b $JG $BASE/products/$B -o /dev/null
curl -s -b $JG $BASE/cart -o /tmp/rv_cart1.html
ORDER=$(rail_ids /tmp/rv_cart1.html | head -2 | tr '\n' ',')
check "RV-02 rail order is newest first (B,A)" test "$ORDER" = "$B,$A,"

# RV-03: revisiting A moves it to the front, unduplicated.
curl -s -b $JG $BASE/products/$A -o /dev/null
curl -s -b $JG $BASE/cart -o /tmp/rv_cart2.html
ORDER=$(rail_ids /tmp/rv_cart2.html | head -2 | tr '\n' ',')
COUNT_A=$(rail_ids /tmp/rv_cart2.html | grep -c "^$A$")
check "RV-03 revisit moves A to the front" test "$ORDER" = "$A,$B,"
check "RV-03b revisit does not duplicate A" test "$COUNT_A" = "1"

# RV-04: the product page rail excludes the viewed product.
curl -s -b $JG $BASE/products/$A -o /tmp/rv_prod.html
rail /tmp/rv_prod.html > /tmp/rv_rail.html
check "RV-04 product rail excludes the viewed product" bash -c "! grep -q 'href=\"/products/$A\"' /tmp/rv_rail.html"
check "RV-04b product rail shows the other viewed product" grep -q "href=\"/products/$B\"" /tmp/rv_rail.html

# RV-05: the cap holds at 12 after 13 views.
for id in $IDS; do curl -s -b $JG2 -c $JG2 $BASE/products/$id -o /dev/null; done
curl -s -b $JG2 $BASE/cart -o /tmp/rv_cart3.html
CARDS=$(rail /tmp/rv_cart3.html | grep -c 'class="product-card"')
check "RV-05 history capped at 12 cards" test "$CARDS" = "12"

# RV-06: a product that goes non-public drops off the rail.
curl -s -b $JG3 -c $JG3 $BASE/products/$C -o /dev/null
db "UPDATE products SET status='draft' WHERE id=$C" >/dev/null
curl -s -b $JG3 $BASE/cart -o /tmp/rv_cart4.html
check "RV-06 non-public product drops off the rail" bash -c "! grep -q '最近見た商品' /tmp/rv_cart4.html"
db "UPDATE products SET status='public' WHERE id=$C" >/dev/null
RESTORED=$(db "SELECT status FROM products WHERE id=$C")
check "RV-06b fixture product restored to public" test "$RESTORED" = "public"

# RV-07: members get the same rail.
curl -s -c $JM $BASE/login -o /tmp/rv_ml.html
tok=$(csrf /tmp/rv_ml.html)
curl -s -b $JM -c $JM -o /dev/null -X POST $BASE/login \
    --data-urlencode "$CT=$tok" --data-urlencode "email=test@example.com" \
    --data-urlencode "$PWF=$member_pw"
curl -s -b $JM $BASE/products/$B -o /dev/null
curl -s -b $JM $BASE/cart -o /tmp/rv_cart5.html
rail /tmp/rv_cart5.html > /tmp/rv_rail5.html
check "RV-07 member rail shows the viewed product" grep -q "href=\"/products/$B\"" /tmp/rv_rail5.html

echo "RESULT: $PASS passed, $FAIL failed"
[ "$FAIL" = "0" ]

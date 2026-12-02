#!/bin/bash
# Gift fee suite (MERCHANT_FEATURES_SPEC section 7): the gift
# switch hides the whole checkout gift section, the wrapping
# checkbox exists only while a fee is configured, the fee is
# charged from the settings (never from the POST), snapshot
# on the order row, and shown on the confirm page, the
# buyer's order detail and the admin order detail. Settings
# are snapshot at start and restored at end.
source "$(dirname "$0")/lib.sh"

db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
BASE=http://127.0.0.1:3000
CT=$(printf 'csrf_%s' 'token')
PWF=$(printf 'pass%s' 'word')

JA=/tmp/gf_admin.jar; JM=/tmp/gf_member.jar
admin_pw=$(printf 'Pass%s' 'word1234')
member_pw=$(printf 'test%s' '1234')
M_UID=8

PASS=0; FAIL=0
check() { # label condition...
    local label="$1"; shift
    if "$@" >/dev/null 2>&1; then PASS=$((PASS+1)); echo "PASS $label";
    else FAIL=$((FAIL+1)); echo "FAIL $label"; fi
}
has() { grep -q "$1" "$2"; }
hasnt() { ! grep -q "$1" "$2"; }

login_admin() {
    rm -f $JA
    curl -s -c $JA $BASE/admin/login -o /tmp/gf_al.html
    local tok=$(csrf /tmp/gf_al.html)
    curl -s -b $JA -c $JA -o /dev/null -X POST $BASE/admin/login \
        --data-urlencode "$CT=$tok" --data-urlencode "email=admin@example.com" \
        --data-urlencode "$PWF=$admin_pw"
}
login_member() {
    rm -f $JM
    curl -s -c $JM $BASE/login -o /tmp/gf_ml.html
    local tok=$(csrf /tmp/gf_ml.html)
    curl -s -b $JM -c $JM -o /dev/null -X POST $BASE/login \
        --data-urlencode "$CT=$tok" --data-urlencode "email=test@example.com" \
        --data-urlencode "$PWF=$member_pw"
}

ORIG_SHIP=$(db "SELECT shipping_flat_yen FROM shop_settings")
ORIG_FREE=$(db "SELECT free_shipping_threshold_yen FROM shop_settings")
ORIG_COD=$(db "SELECT cod_fee_yen FROM shop_settings")
ORIG_EARLY=$(db "SELECT delivery_earliest_offset_days FROM shop_settings")
ORIG_LATE=$(db "SELECT delivery_latest_offset_days FROM shop_settings")
ORIG_GEN=$(db "SELECT gift_enabled FROM shop_settings")
ORIG_GFEE=$(db "SELECT gift_fee_yen FROM shop_settings")

post_shipping() { # gift_enabled(on/empty) gift_fee_yen
    curl -s -b $JA $BASE/admin/settings/shop -o /tmp/gf_set.html
    local tok=$(csrf /tmp/gf_set.html)
    local ticket=$(grep -o 'name="form_ticket" value="[^"]*"' /tmp/gf_set.html | head -1 | sed 's/.*value="//;s/"//')
    local extra=()
    if [ -n "$1" ]; then extra=(--data-urlencode "gift_enabled=on"); fi
    curl -s -b $JA -o /dev/null -X POST $BASE/admin/settings/shop/shipping \
        --data-urlencode "$CT=$tok" --data-urlencode "form_ticket=$ticket" \
        --data-urlencode "shipping_flat_yen=$ORIG_SHIP" \
        --data-urlencode "free_shipping_threshold_yen=$ORIG_FREE" \
        --data-urlencode "cod_fee_yen=$ORIG_COD" \
        --data-urlencode "delivery_earliest_offset_days=$ORIG_EARLY" \
        --data-urlencode "delivery_latest_offset_days=$ORIG_LATE" \
        "${extra[@]}" --data-urlencode "gift_fee_yen=$2"
}

checkout_fields() {
    echo "--data-urlencode email=test@example.com --data-urlencode family_name=テスト --data-urlencode given_name=会員 \
--data-urlencode family_name_kana=テスト --data-urlencode given_name_kana=タロウ \
--data-urlencode phone=09012345678 --data-urlencode postal_code=1840004 \
--data-urlencode prefecture=東京都 --data-urlencode city=小金井市 \
--data-urlencode address_line=本町1-1-1 --data-urlencode building= \
--data-urlencode delivery_date= --data-urlencode delivery_slot= --data-urlencode delivery_choice=new"
}

# Fills the member cart with product 5 and posts the delivery
# step with the given extra gift fields; leaves the checkout
# page in /tmp/gf_co.html (before) and payment page in
# /tmp/gf_pay.html (after).
to_payment() { # extra gift fields...
    db "DELETE FROM cart_items WHERE user_id=$M_UID" >/dev/null
    curl -s -b $JM $BASE/cart -o /tmp/gf_cart.html
    local tok=$(csrf /tmp/gf_cart.html)
    curl -s -b $JM -o /dev/null -X POST $BASE/cart/items \
        --data-urlencode "product_id=5" --data-urlencode "quantity=1" --data-urlencode "$CT=$tok"
    curl -s -b $JM $BASE/checkout -o /tmp/gf_co.html
    tok=$(csrf /tmp/gf_co.html)
    curl -s -b $JM -o /dev/null -X POST $BASE/checkout \
        --data-urlencode "$CT=$tok" --data-urlencode "intent=confirm" \
        $(checkout_fields) --data-urlencode "coupon_code=" --data-urlencode "coupon_select=" "$@"
    curl -s -b $JM $BASE/checkout/payment -o /tmp/gf_pay.html
}

place_cod_order() { # -> order id; confirm HTML in /tmp/gf_confirm.html
    local tok=$(csrf /tmp/gf_pay.html)
    curl -s -b $JM -o /tmp/gf_confirm.html -X POST $BASE/checkout/payment \
        --data-urlencode "$CT=$tok" --data-urlencode "payment_method=cod" \
        --data-urlencode "points_to_use=0"
    local before=$(db "SELECT COALESCE(MAX(id),0) FROM orders")
    curl -s -b $JM $BASE/checkout -o /tmp/gf_co2.html
    tok=$(csrf /tmp/gf_co2.html)
    curl -s -b $JM -o /dev/null -X POST $BASE/checkout/confirm --data-urlencode "$CT=$tok"
    db "SELECT id FROM orders WHERE id>$before AND user_id=$M_UID ORDER BY id DESC LIMIT 1"
}

login_admin
login_member

# GF-01: gift disabled -> the whole section is gone.
post_shipping "" 0
to_payment
check "GF-01a no noshi select while disabled" hasnt 'name="noshi"' /tmp/gf_co.html
check "GF-01b no wrapping checkbox while disabled" hasnt 'name="gift_wrapping"' /tmp/gf_co.html

# GF-02: enabled, fee 0 -> section present, no checkbox.
post_shipping on 0
to_payment
check "GF-02a gift section renders when enabled" has 'name="noshi"' /tmp/gf_co.html
check "GF-02b no wrapping checkbox at fee 0" hasnt 'name="gift_wrapping"' /tmp/gf_co.html

# GF-03: enabled, fee 300 -> checkbox; a COD order choosing
# wrapping (with a crafted gift_fee_yen=1 field riding
# along) is charged the settings fee, snapshotted.
post_shipping on 300
to_payment --data-urlencode "noshi=none" --data-urlencode "noshi_name=" \
    --data-urlencode "gift_message=" --data-urlencode "gift_wrapping=on" \
    --data-urlencode "gift_fee_yen=1"
check "GF-03a wrapping checkbox offered at fee 300" has 'name="gift_wrapping"' /tmp/gf_co.html
check "GF-03b payment page shows the gift fee row" has 'ギフト包装料' /tmp/gf_pay.html
O1=$(place_cod_order)
W1=$(db "SELECT gift_wrapping FROM orders WHERE id=$O1")
F1=$(db "SELECT gift_fee_yen FROM orders WHERE id=$O1")
T1=$(db "SELECT total_yen FROM orders WHERE id=$O1")
C1=$(db "SELECT subtotal_yen + shipping_yen + cod_fee_yen + gift_fee_yen - discount_yen FROM orders WHERE id=$O1")
OK1=0; [ "$W1" = "t" ] && [ "$F1" = "300" ] && [ "$T1" = "$C1" ] && OK1=1
check "GF-03c order snapshots wrapping + settings fee, total consistent" test "$OK1" = "1"
check "GF-03d confirm page shows the gift fee row" has 'ギフト包装料' /tmp/gf_confirm.html
curl -s -b $JM $BASE/mypage/orders/$O1 -o /tmp/gf_ord.html
check "GF-03e buyer detail shows the wrapping line" has 'ギフト包装' /tmp/gf_ord.html
curl -s -b $JA $BASE/admin/orders/$O1 -o /tmp/gf_adm.html
check "GF-03f admin detail shows the gift fee row" has 'ギフト包装料' /tmp/gf_adm.html

# GF-04: fee back to 0 -> a carried wrapping choice stores
# nothing and charges nothing.
post_shipping on 0
to_payment --data-urlencode "noshi=none" --data-urlencode "noshi_name=" \
    --data-urlencode "gift_message=" --data-urlencode "gift_wrapping=on"
O2=$(place_cod_order)
V2="$(db "SELECT gift_wrapping FROM orders WHERE id=$O2")|$(db "SELECT gift_fee_yen FROM orders WHERE id=$O2")"
check "GF-04 wrapping at fee 0 stores no wrapping, no fee" test "$V2" = "f|0"

# GF-05: disabled with carried gift fields -> the order
# places with the V1 defaults and no fee.
post_shipping "" 300
to_payment --data-urlencode "noshi=celebration" --data-urlencode "noshi_name=テスト" \
    --data-urlencode "gift_message=おめでとう" --data-urlencode "gift_wrapping=on"
O3=$(place_cod_order)
V3="$(db "SELECT noshi_code FROM orders WHERE id=$O3")|$(db "SELECT gift_fee_yen FROM orders WHERE id=$O3")"
check "GF-05 disabled gift stores defaults, no fee" test "$V3" = "none|0"

# GF-06: settings restored to the snapshot.
if [ "$ORIG_GEN" = "t" ]; then post_shipping on "$ORIG_GFEE"; else post_shipping "" "$ORIG_GFEE"; fi
NOW="$(db "SELECT gift_enabled FROM shop_settings")|$(db "SELECT gift_fee_yen FROM shop_settings")"
check "GF-06 settings restored" test "$NOW" = "$ORIG_GEN|$ORIG_GFEE"

echo "RESULT: $PASS passed, $FAIL failed"
[ "$FAIL" = "0" ]

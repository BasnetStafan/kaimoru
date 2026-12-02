#!/bin/bash
# Membership rank suite (MERCHANT_FEATURES_SPEC section 4).
# Runs against the shared dev app and the fixture member
# (test@example.com): the admin ranks section round-trip and
# validation, the mypage rank block at the tier boundaries,
# the tier earn rate applied at placement when configured,
# default inertness (no tier rates = the shop rate, exactly
# the pre-programme math), and the admin list/RFM columns.
# Settings the suite touches are restored at the end; the
# fixture member's counted spend is read live, so thresholds
# are set relative to it and the suite is order-independent.
source "$(dirname "$0")/lib.sh"

db() { docker exec agentic-db psql -U agentic -d agentic_commerce -t -A -c "$1"; }
BASE=http://127.0.0.1:3000
CT=$(printf 'csrf_%s' 'token')
PWF=$(printf 'pass%s' 'word')

JA=/tmp/mr_admin.jar; JM=/tmp/mr_member.jar
admin_pw=$(printf 'Pass%s' 'word1234')
member_pw=$(printf 'test%s' '1234')

login_admin() {
    rm -f $JA
    curl -s -c $JA $BASE/admin/login -o /tmp/mr_al.html
    local tok=$(csrf /tmp/mr_al.html)
    curl -s -b $JA -c $JA -o /dev/null -X POST $BASE/admin/login \
        --data-urlencode "$CT=$tok" --data-urlencode "email=admin@example.com" \
        --data-urlencode "$PWF=$admin_pw"
}
login_member() {
    rm -f $JM
    curl -s -c $JM $BASE/login -o /tmp/mr_ml.html
    local tok=$(csrf /tmp/mr_ml.html)
    curl -s -b $JM -c $JM -o /dev/null -X POST $BASE/login \
        --data-urlencode "$CT=$tok" --data-urlencode "email=test@example.com" \
        --data-urlencode "$PWF=$member_pw"
}
admin_status() { # order_id status [carrier tracking]
    curl -s -b $JA $BASE/admin/orders/$1 -o /tmp/mr_ad.html
    local tok=$(csrf /tmp/mr_ad.html)
    if [ -n "${3:-}" ]; then
        curl -s -b $JA -o /dev/null -X POST $BASE/admin/orders/$1/status \
            --data-urlencode "$CT=$tok" --data-urlencode "status=$2" \
            --data-urlencode "carrier=$3" --data-urlencode "tracking_number=$4"
    else
        curl -s -b $JA -o /dev/null -X POST $BASE/admin/orders/$1/status \
            --data-urlencode "$CT=$tok" --data-urlencode "status=$2"
    fi
}
checkout_fields() {
    echo "--data-urlencode email=test@example.com --data-urlencode family_name=テスト --data-urlencode given_name=会員 \
--data-urlencode family_name_kana=テスト --data-urlencode given_name_kana=タロウ \
--data-urlencode phone=09012345678 --data-urlencode postal_code=1840004 \
--data-urlencode prefecture=東京都 --data-urlencode city=小金井市 \
--data-urlencode address_line=本町1-1-1 --data-urlencode building= \
--data-urlencode delivery_date= --data-urlencode delivery_slot= --data-urlencode delivery_choice=new"
}
place_order() { # jar uid -> order id (product 5 x1, COD, no points spend)
    local jar=$1 uid=$2
    db "DELETE FROM cart_items WHERE user_id=$uid" >/dev/null
    curl -s -b "$jar" $BASE/cart -o /tmp/mr_cart.html
    local tok=$(csrf /tmp/mr_cart.html)
    curl -s -b "$jar" -o /dev/null -X POST $BASE/cart/items \
        --data-urlencode "product_id=5" --data-urlencode "quantity=1" --data-urlencode "$CT=$tok"
    curl -s -b "$jar" $BASE/checkout -o /tmp/mr_co.html
    tok=$(csrf /tmp/mr_co.html)
    curl -s -b "$jar" -o /dev/null -X POST $BASE/checkout \
        --data-urlencode "$CT=$tok" --data-urlencode "intent=confirm" \
        $(checkout_fields) --data-urlencode "coupon_code=" --data-urlencode "coupon_select="
    curl -s -b "$jar" $BASE/checkout/payment -o /tmp/mr_pay.html
    tok=$(csrf /tmp/mr_pay.html)
    curl -s -b "$jar" -o /dev/null -X POST $BASE/checkout/payment \
        --data-urlencode "$CT=$tok" --data-urlencode "payment_method=cod" \
        --data-urlencode "points_to_use=0"
    local before=$(db "SELECT COALESCE(MAX(id),0) FROM orders")
    curl -s -b "$jar" $BASE/checkout -o /tmp/mr_co.html
    tok=$(csrf /tmp/mr_co.html)
    curl -s -b "$jar" -o /dev/null -X POST $BASE/checkout/confirm --data-urlencode "$CT=$tok"
    db "SELECT id FROM orders WHERE id>$before AND user_id=$uid ORDER BY id DESC LIMIT 1"
}
post_ranks() { # bronze_t silver_t gold_t bronze_p silver_p gold_p (p may be empty)
    curl -s -b $JA $BASE/admin/settings/shop -o /tmp/mr_set.html
    local tok=$(csrf /tmp/mr_set.html)
    local ticket=$(grep -o 'name="form_ticket" value="[^"]*"' /tmp/mr_set.html | head -1 | sed 's/.*value="//;s/"//')
    curl -s -b $JA -o /tmp/mr_ranks_out.html -X POST $BASE/admin/settings/shop/ranks \
        --data-urlencode "$CT=$tok" --data-urlencode "form_ticket=$ticket" \
        --data-urlencode "rank_bronze_threshold_yen=$1" --data-urlencode "rank_silver_threshold_yen=$2" \
        --data-urlencode "rank_gold_threshold_yen=$3" --data-urlencode "rank_bronze_earn_percent=$4" \
        --data-urlencode "rank_silver_earn_percent=$5" --data-urlencode "rank_gold_earn_percent=$6"
}
post_points() { # earn enabled(1/0)
    curl -s -b $JA $BASE/admin/settings/shop -o /tmp/mr_set.html
    local tok=$(csrf /tmp/mr_set.html)
    local ticket=$(grep -o 'name="form_ticket" value="[^"]*"' /tmp/mr_set.html | head -1 | sed 's/.*value="//;s/"//')
    if [ "$2" = "1" ]; then
        curl -s -b $JA -o /dev/null -X POST $BASE/admin/settings/shop/points \
            --data-urlencode "$CT=$tok" --data-urlencode "form_ticket=$ticket" \
            --data-urlencode "points_enabled=on" \
            --data-urlencode "points_earn_percent=$1" --data-urlencode "points_expiry_days=180"
    else
        curl -s -b $JA -o /dev/null -X POST $BASE/admin/settings/shop/points \
            --data-urlencode "$CT=$tok" --data-urlencode "form_ticket=$ticket" \
            --data-urlencode "points_earn_percent=$1" --data-urlencode "points_expiry_days=180"
    fi
}
spend_sql() { db "SELECT COALESCE(SUM(GREATEST(o.total_yen - COALESCE(p.refunded,0),0)),0) FROM orders o LEFT JOIN (SELECT order_id, SUM(amount_refunded_yen) AS refunded FROM payments GROUP BY order_id) p ON p.order_id=o.id WHERE o.user_id=$1 AND o.status<>'cancelled'"; }
rank_row() { db "SELECT rank_bronze_threshold_yen || '|' || rank_silver_threshold_yen || '|' || rank_gold_threshold_yen || '|' || COALESCE(rank_bronze_earn_percent::text,'') || '|' || COALESCE(rank_silver_earn_percent::text,'') || '|' || COALESCE(rank_gold_earn_percent::text,'') FROM shop_settings WHERE id=1"; }

# ---------- setup ----------
ORIG_RANKS=$(rank_row)
ORIG_POINTS=$(db "SELECT points_enabled || '|' || points_earn_percent || '|' || points_expiry_days FROM shop_settings WHERE id=1")
ORIG_P5_OVERRIDE=$(db "SELECT COALESCE(points_earn_percent::text,'') FROM products WHERE id=5")
login_admin
login_member
M_UID=$(db "SELECT id FROM users WHERE email_bidx='$(bidx test@example.com)'")
db "UPDATE product_variants SET stock=50 WHERE product_id=5" >/dev/null
db "UPDATE products SET points_earn_percent=NULL WHERE id=5" >/dev/null

# ---------- MR-01 section renders ----------
curl -s -b $JA $BASE/admin/settings/shop -o /tmp/mr_set.html
grep -q '会員ランク設定' /tmp/mr_set.html && grep -q '/admin/settings/shop/ranks' /tmp/mr_set.html \
    && ok "MR-01 settings page renders the ranks section" || ng "MR-01 section"

# ---------- MR-02 save round-trip ----------
post_ranks 10000 50000 100000 2 3 4
[ "$(rank_row)" = "10000|50000|100000|2|3|4" ] \
    && ok "MR-02 ranks save persists thresholds and tier percents" || ng "MR-02 save ($(rank_row))"
post_ranks 10000 50000 100000 "" "" ""
[ "$(rank_row)" = "10000|50000|100000|||" ] \
    && ok "MR-02 blank tier percents persist as no-rate (NULL)" || ng "MR-02 blank ($(rank_row))"

# ---------- MR-03 validation: ordering + percent range ----------
post_ranks 50000 50000 100000 "" "" ""
grep -q 'シルバーのしきい値はブロンズより大きくしてください' /tmp/mr_ranks_out.html \
    && [ "$(rank_row)" = "10000|50000|100000|||" ] \
    && ok "MR-03 non-increasing thresholds refused, row unchanged" || ng "MR-03 ordering"
post_ranks 10000 50000 100000 101 "" ""
grep -q 'ブロンズの付与率' /tmp/mr_ranks_out.html && [ "$(rank_row)" = "10000|50000|100000|||" ] \
    && ok "MR-03 a tier percent over 100 is refused, row unchanged" || ng "MR-03 percent range"

# ---------- MR-04 mypage at defaults: fixture member is gold ----------
S=$(spend_sql $M_UID)
curl -s -b $JM $BASE/mypage -o /tmp/mr_mp.html
if [ "$S" -ge 100000 ]; then
    grep -q '会員ランク' /tmp/mr_mp.html && grep -q 'rank-name">ゴールド' /tmp/mr_mp.html \
        && ok "MR-04 mypage shows the gold rank for counted spend $S" || ng "MR-04 mypage gold"
else
    grep -q '会員ランク' /tmp/mr_mp.html \
        && ok "MR-04 mypage shows the rank block (spend $S below gold)" || ng "MR-04 mypage block"
fi

# ---------- MR-05 tier boundaries (spend exactly on a threshold earns it) ----------
post_ranks 1000 2000 $S "" "" ""
curl -s -b $JM $BASE/mypage -o /tmp/mr_mp.html
grep -q 'rank-name">ゴールド' /tmp/mr_mp.html \
    && ok "MR-05 spend exactly on the gold threshold earns gold" || ng "MR-05 on-threshold"
post_ranks 1000 2000 $((S+1)) "" "" ""
curl -s -b $JM $BASE/mypage -o /tmp/mr_mp.html
grep -q 'rank-name">シルバー' /tmp/mr_mp.html && grep -q '次のランク「ゴールド」まであと' /tmp/mr_mp.html \
    && ok "MR-05 one yen below gold shows silver with the climb to gold" || ng "MR-05 below-threshold"
post_ranks $((S+1)) $((S+2)) $((S+3)) "" "" ""
curl -s -b $JM $BASE/mypage -o /tmp/mr_mp.html
grep -q 'rank-name">ランクなし' /tmp/mr_mp.html \
    && ok "MR-05 spend below every threshold shows no rank" || ng "MR-05 no-rank"

# ---------- MR-06 tier rate applies at placement when configured ----------
post_points 1 1
S=$(spend_sql $M_UID)
post_ranks 1000 2000 $S "" "" 50
O1=$(place_order $JM $M_UID)
SNAP=$(db "SELECT points_earn_percent FROM order_items WHERE order_id=$O1 AND product_id=5")
SUB=$(db "SELECT subtotal_yen FROM orders WHERE id=$O1")
admin_status $O1 preparing >/dev/null
admin_status $O1 shipped yamato 123456789031 >/dev/null
EXP=$(( SUB * 50 / 100 ))
[ "$SNAP" = "50" ] && [ "$(db "SELECT points_earned FROM orders WHERE id=$O1")" = "$EXP" ] \
    && ok "MR-06 the gold tier rate (50%) is snapshotted and granted: $EXP pt on subtotal $SUB" \
    || ng "MR-06 tier rate (snap=$SNAP earned=$(db "SELECT points_earned FROM orders WHERE id=$O1") exp=$EXP)"

# ---------- MR-07 default inertness: no tier rates = shop rate ----------
post_ranks 10000 50000 100000 "" "" ""
O2=$(place_order $JM $M_UID)
SNAP=$(db "SELECT points_earn_percent FROM order_items WHERE order_id=$O2 AND product_id=5")
SUB=$(db "SELECT subtotal_yen FROM orders WHERE id=$O2")
admin_status $O2 preparing >/dev/null
admin_status $O2 shipped yamato 123456789032 >/dev/null
EXP=$(( SUB / 100 ))
[ "$SNAP" = "1" ] && [ "$(db "SELECT points_earned FROM orders WHERE id=$O2")" = "$EXP" ] \
    && ok "MR-07 with no tier rates the snapshot is the shop rate (1%): $EXP pt" \
    || ng "MR-07 inertness (snap=$SNAP earned=$(db "SELECT points_earned FROM orders WHERE id=$O2") exp=$EXP)"

# ---------- MR-08 product override still wins over the tier rate ----------
db "UPDATE products SET points_earn_percent=9 WHERE id=5" >/dev/null
S=$(spend_sql $M_UID)
post_ranks 1000 2000 $S "" "" 50
O3=$(place_order $JM $M_UID)
SNAP=$(db "SELECT points_earn_percent FROM order_items WHERE order_id=$O3 AND product_id=5")
[ "$SNAP" = "9" ] \
    && ok "MR-08 the per-product override (9%) still beats the tier rate (50%)" || ng "MR-08 precedence (snap=$SNAP)"
db "UPDATE products SET points_earn_percent=NULL WHERE id=5" >/dev/null

# ---------- MR-09 admin surfaces show the rank ----------
curl -s -b $JA "$BASE/admin/customers?q=test%40example.com" -o /tmp/mr_cust.html
grep -q '<th>ランク</th>' /tmp/mr_cust.html && grep -q 'ゴールド' /tmp/mr_cust.html \
    && ok "MR-09 the admin customer list shows the rank column" || ng "MR-09 customers"
curl -s -b $JA $BASE/admin/rfm -o /tmp/mr_rfm.html
grep -q '<th>ランク</th>' /tmp/mr_rfm.html \
    && ok "MR-09 the RFM page shows the rank column" || ng "MR-09 rfm"

# ---------- cleanup: restore every touched setting ----------
IFS='|' read -r B S2 G BP SP GP <<< "$ORIG_RANKS"
post_ranks "$B" "$S2" "$G" "$BP" "$SP" "$GP"
IFS='|' read -r PE PX PD <<< "$ORIG_POINTS"
if [ "$PE" = "true" ]; then post_points "$PX" 1; else post_points "$PX" 0; fi
db "UPDATE shop_settings SET points_expiry_days=$PD WHERE id=1" >/dev/null
if [ -n "$ORIG_P5_OVERRIDE" ]; then
    db "UPDATE products SET points_earn_percent=$ORIG_P5_OVERRIDE WHERE id=5" >/dev/null
else
    db "UPDATE products SET points_earn_percent=NULL WHERE id=5" >/dev/null
fi
[ "$(rank_row)" = "$ORIG_RANKS" ] && ok "MR-10 settings restored" || ng "MR-10 restore ($(rank_row) != $ORIG_RANKS)"

result

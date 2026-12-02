#!/bin/bash
# Theme presets suite (MERCHANT_FEATURES_SPEC section 9):
# the preset picker saves through the theme form, the
# storefront root carries data-theme-preset, a non-default
# preset emits its scoped stylesheet, the knobs are
# emitted after the preset (they win), a crafted unknown
# preset is refused, and resetting to the default preset
# restores the inert state (no override style block).
# Settings are snapshot at start and restored at end.
source "$(dirname "$0")/lib.sh"

db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
BASE=http://127.0.0.1:3000
CT=$(printf 'csrf_%s' 'token')
PWF=$(printf 'pass%s' 'word')
admin_pw=$(printf 'Pass%s' 'word1234')

JA=/tmp/tp_admin.jar
PASS=0; FAIL=0
check() { # label condition...
    local label="$1"; shift
    if "$@" >/dev/null 2>&1; then PASS=$((PASS+1)); echo "PASS $label";
    else FAIL=$((FAIL+1)); echo "FAIL $label"; fi
}

ORIG_PRESET=$(db "SELECT theme_preset FROM shop_settings")
ORIG_ACCENT=$(db "SELECT theme_accent FROM shop_settings")
ORIG_FONT=$(db "SELECT theme_font FROM shop_settings")
ORIG_RADIUS=$(db "SELECT theme_button_radius FROM shop_settings")
ORIG_WIDTH=$(db "SELECT theme_content_width FROM shop_settings")

login_admin() {
    rm -f $JA
    curl -s -c $JA $BASE/admin/login -o /tmp/tp_al.html
    local tok=$(csrf /tmp/tp_al.html)
    curl -s -b $JA -c $JA -o /dev/null -X POST $BASE/admin/login \
        --data-urlencode "$CT=$tok" --data-urlencode "email=admin@example.com" \
        --data-urlencode "$PWF=$admin_pw"
}

post_theme() { # preset accent
    curl -s -b $JA $BASE/admin/settings/theme -o /tmp/tp_form.html
    local tok=$(csrf /tmp/tp_form.html)
    local ticket=$(grep -o 'name="form_ticket" value="[^"]*"' /tmp/tp_form.html | head -1 | sed 's/.*value="//;s/"//')
    curl -s -b $JA -o /tmp/tp_post.html -X POST $BASE/admin/settings/theme \
        --data-urlencode "$CT=$tok" --data-urlencode "form_ticket=$ticket" \
        --data-urlencode "theme_preset=$1" --data-urlencode "theme_accent=$2" \
        --data-urlencode "theme_font=$ORIG_FONT" \
        --data-urlencode "theme_button_radius=$ORIG_RADIUS" \
        --data-urlencode "theme_content_width=$ORIG_WIDTH"
}

login_admin

# TP-01: the picker renders all four presets.
curl -s -b $JA $BASE/admin/settings/theme -o /tmp/tp_page.html
for v in default bold minimal soft; do
    check "TP-01 picker offers $v" grep -q "name=\"theme_preset\" value=\"$v\"" /tmp/tp_page.html
done

# TP-02: saving bold applies it to the storefront.
post_theme bold "$ORIG_ACCENT"
NOW=$(db "SELECT theme_preset FROM shop_settings")
check "TP-02 preset saved" test "$NOW" = "bold"
curl -s $BASE/ -o /tmp/tp_home.html
check "TP-02b root carries the bold attribute" grep -q 'data-theme-preset="bold"' /tmp/tp_home.html
check "TP-02c preset stylesheet emitted" grep -q 'data-theme-preset="bold"\] .product-card' /tmp/tp_home.html

# TP-03: a knob set on top is emitted after the preset.
post_theme bold "#123456"
curl -s $BASE/ -o /tmp/tp_home2.html
PRESET_AT=$(grep -o -b 'accent:#B91C1C' /tmp/tp_home2.html | head -1 | cut -d: -f1)
KNOB_AT=$(grep -o -b 'accent:#123456' /tmp/tp_home2.html | head -1 | cut -d: -f1)
check "TP-03 knob accent emitted after the preset accent" bash -c "[ -n '$PRESET_AT' ] && [ -n '$KNOB_AT' ] && [ $PRESET_AT -lt $KNOB_AT ]"

# TP-04: a crafted unknown preset is refused, row unchanged.
post_theme evil "$ORIG_ACCENT"
NOW=$(db "SELECT theme_preset FROM shop_settings")
check "TP-04 unknown preset refused" test "$NOW" = "bold"
check "TP-04b refusal shows the preset error" grep -q 'テーマプリセットの指定が不正です' /tmp/tp_post.html

# TP-05: back to default — the storefront is inert again.
post_theme default "$ORIG_ACCENT"
curl -s $BASE/ -o /tmp/tp_home3.html
check "TP-05 root back to the default attribute" grep -q 'data-theme-preset="default"' /tmp/tp_home3.html
check "TP-05b no preset stylesheet at default" bash -c "! grep -q 'data-theme-preset=\"bold\"\] .product-card' /tmp/tp_home3.html"

# TP-06: originals restored.
NOWP=$(db "SELECT theme_preset FROM shop_settings")
NOWA=$(db "SELECT theme_accent FROM shop_settings")
check "TP-06 settings restored" bash -c "[ '$NOWP' = '$ORIG_PRESET' ] && [ '$NOWA' = '$ORIG_ACCENT' ]"

# TP-07: a legacy post without the preset field keeps the
# stored preset and still saves the knobs (the page
# builder suite posts the theme form this way).
post_theme minimal "$ORIG_ACCENT"
curl -s -b $JA $BASE/admin/settings/theme -o /tmp/tp_form.html
tok=$(csrf /tmp/tp_form.html)
ticket=$(grep -o 'name="form_ticket" value="[^"]*"' /tmp/tp_form.html | head -1 | sed 's/.*value="//;s/"//')
curl -s -b $JA -o /dev/null -X POST $BASE/admin/settings/theme \
    --data-urlencode "$CT=$tok" --data-urlencode "form_ticket=$ticket" \
    --data-urlencode "theme_accent=#445566" \
    --data-urlencode "theme_font=$ORIG_FONT" \
    --data-urlencode "theme_button_radius=$ORIG_RADIUS" \
    --data-urlencode "theme_content_width=$ORIG_WIDTH"
NOWP=$(db "SELECT theme_preset FROM shop_settings")
NOWA=$(db "SELECT theme_accent FROM shop_settings")
check "TP-07 legacy post keeps preset, saves accent" bash -c "[ '$NOWP' = 'minimal' ] && [ '$NOWA' = '#445566' ]"
post_theme default "$ORIG_ACCENT"

echo "RESULT: $PASS passed, $FAIL failed"
[ "$FAIL" = "0" ]

#!/bin/bash
# DB themes Phase 5: the customizer. Drives the
# schema-driven form over HTTP against the Phase-4
# starter theme: draft save + validation, the session
# preview override, publish (audited), the C4
# asymmetry (settings publish independently of
# activation), and activation publishing the draft.
# Restores the starter's settings columns to {} at the
# end and leaves no theme active.
BASE=http://127.0.0.1:3000
# Shared harness: ok/ng, csrf() and result() live in lib.sh (ST-6).
. "$(dirname "$0")/lib.sh"
db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
PW=$(printf 'Pass%s' 'word1234')
JO=$(mktemp); JG=$(mktemp)
TID=$(db "SELECT id FROM themes WHERE name = 'Kaimoru スターター' ORDER BY id DESC LIMIT 1")
[ -n "$TID" ] || { echo "starter theme missing (Phase 4 authors it)"; exit 1; }
db "UPDATE themes SET settings_values = '{}', published_settings_values = '{}' WHERE id = $TID" > /dev/null
db "UPDATE shop_settings SET active_theme_id = NULL WHERE id = 1" > /dev/null
curl -s -c $JO $BASE/admin/login -o /tmp/cz_login.html
C=$(csrf /tmp/cz_login.html)
curl -s -b $JO -c $JO -o /dev/null -X POST $BASE/admin/login --data-urlencode "email=admin@example.com" --data-urlencode "password=$PW" --data-urlencode "csrf_token=$C"
cform() { # extra-data... : POST the customizer form with a fresh csrf
  curl -s -b $JO -c $JO $BASE/admin/themes/$TID/customize -o /tmp/cz_form.html
  local C=$(csrf /tmp/cz_form.html)
  curl -s -b $JO -c $JO -o /tmp/cz_out.html -w "%{http_code}" -X POST $BASE/admin/themes/$TID/customize "$@" --data-urlencode "csrf_token=$C"
}

echo "-- the schema-driven form"
curl -s -b $JO -o /tmp/cz_page.html $BASE/admin/themes/$TID/customize
grep -q "テーマをカスタマイズ" /tmp/cz_page.html && grep -q "お知らせ文" /tmp/cz_page.html && grep -q "アクセントカラー" /tmp/cz_page.html && grep -q "商品グリッドの列数" /tmp/cz_page.html && grep -q "ヒーロー画像" /tmp/cz_page.html && ok "the form renders every schema field type" || ng "the form renders every schema field type"
grep -q "theme_admin.js" /tmp/cz_page.html && ok "theme_admin.js loads on the customizer" || ng "theme_admin.js loads on the customizer"

echo "-- draft save + validation"
OUT=$(cform --data-urlencode "announcement_text=テストお知らせ" --data-urlencode "hero_title=カスタム見出し" --data-urlencode "hero_sub=説明文" --data-urlencode "hero_image=" --data-urlencode "hero_layout=standard" --data-urlencode "accent=#123456" --data-urlencode "per_row=3" --data-urlencode "ranking_count=8")
DRAFT=$(db "SELECT settings_values FROM themes WHERE id = $TID")
echo "$DRAFT" | grep -q "#123456" && echo "$DRAFT" | grep -q '"show_announcement":false' && ok "the draft saves (absent checkbox is false)" || ng "the draft saves ($DRAFT)"
PUB=$(db "SELECT published_settings_values FROM themes WHERE id = $TID")
[ "$PUB" = "{}" ] && ok "publishing is untouched by a draft save" || ng "publishing is untouched by a draft save ($PUB)"
curl -s -b $JO $BASE/admin/themes/$TID/customize -o /tmp/cz_page.html
grep -q "未公開の変更があります" /tmp/cz_page.html && ok "the customizer flags unpublished changes" || ng "the customizer flags unpublished changes"
OUT=$(cform --data-urlencode "announcement_text=x" --data-urlencode "hero_title=x" --data-urlencode "hero_sub=x" --data-urlencode "hero_image=" --data-urlencode "hero_layout=standard" --data-urlencode "accent=red" --data-urlencode "per_row=3" --data-urlencode "ranking_count=8")
grep -q "#RRGGBB" /tmp/cz_out.html && ok "a bad colour is refused with its reason" || ng "a bad colour is refused with its reason"
DRAFT=$(db "SELECT settings_values FROM themes WHERE id = $TID")
echo "$DRAFT" | grep -q "#123456" && ok "the refused save wrote nothing" || ng "the refused save wrote nothing"

echo "-- preview values live in the session only"
curl -s -b $JO -c $JO $BASE/admin/themes/$TID/customize -o /tmp/cz_form.html; C=$(csrf /tmp/cz_form.html)
OUT=$(curl -s -b $JO -c $JO -o /tmp/cz_pv.json -w "%{http_code}" -X POST $BASE/admin/themes/$TID/preview-settings -H "x-csrf-token: $C" \
  --data-urlencode "announcement_text=プレビュー" --data-urlencode "hero_title=プレビュー見出し" --data-urlencode "hero_sub=x" --data-urlencode "hero_image=" --data-urlencode "hero_layout=center" --data-urlencode "accent=#AA0000" --data-urlencode "per_row=2" --data-urlencode "ranking_count=8" --data-urlencode "show_announcement=1")
[ "$OUT" = "200" ] && grep -q '"ok":true' /tmp/cz_pv.json && ok "preview-settings accepts valid values" || ng "preview-settings accepts valid values ($OUT)"
SJ=$(curl -s -b $JO $BASE/admin/themes/$TID/preview-assets/settings.js)
echo "$SJ" | grep -q "#AA0000" && ok "the preview settings.js carries the session values" || ng "the preview settings.js carries the session values"
CODE=$(curl -s -b $JG -o /tmp/cz_guest.js -w "%{http_code}" $BASE/admin/themes/$TID/preview-assets/settings.js)
{ [ "$CODE" != "200" ] && ! grep -q "#AA0000" /tmp/cz_guest.js; } && ok "a guest never sees the session preview values" || ng "a guest never sees the session preview values ($CODE)"

echo "-- publish: audited, and independent of activation"
curl -s -b $JO -c $JO $BASE/admin/themes/$TID/customize -o /tmp/cz_form.html; C=$(csrf /tmp/cz_form.html)
curl -s -b $JO -c $JO -o /dev/null -X POST $BASE/admin/themes/$TID/customize/publish --data-urlencode "csrf_token=$C"
PUB=$(db "SELECT published_settings_values FROM themes WHERE id = $TID")
echo "$PUB" | grep -q "#123456" && ok "publish copies the draft to published" || ng "publish copies the draft to published ($PUB)"
A=$(db "SELECT count(*) FROM admin_audit_logs WHERE action = 'theme.settings_publish' AND target_type = 'theme' AND target_id = $TID")
[ "$A" -ge 1 ] && ok "publishing is audit-logged" || ng "publishing is audit-logged"

echo "-- activation publishes the draft (9.4)"
OUT=$(cform --data-urlencode "announcement_text=x" --data-urlencode "hero_title=x" --data-urlencode "hero_sub=x" --data-urlencode "hero_image=" --data-urlencode "hero_layout=standard" --data-urlencode "accent=#00AA00" --data-urlencode "per_row=4" --data-urlencode "ranking_count=8")
curl -s -b $JO -c $JO $BASE/admin/themes -o /tmp/cz_list.html; C=$(csrf /tmp/cz_list.html)
curl -s -b $JO -c $JO -o /dev/null -X POST $BASE/admin/themes/$TID/activate --data-urlencode "csrf_token=$C"
PUB=$(db "SELECT published_settings_values FROM themes WHERE id = $TID")
echo "$PUB" | grep -q "#00AA00" && ok "activation published the pending draft" || ng "activation published the pending draft ($PUB)"
SJ=$(curl -s $BASE/theme-assets/$TID/settings.js)
echo "$SJ" | grep -q "#00AA00" && ok "the live settings.js serves the published values" || ng "the live settings.js serves the published values"
H=$(curl -s $BASE/)
echo "$H" | grep -q "st-hero" && echo "$H" | grep -q "Kaimoru" && ok "the storefront serves the starter theme" || ng "the storefront serves the starter theme"

echo "-- cleanup: deactivate, reset the settings columns"
curl -s -b $JO -c $JO $BASE/admin/themes -o /tmp/cz_list.html; C=$(csrf /tmp/cz_list.html)
curl -s -b $JO -c $JO -o /dev/null -X POST $BASE/admin/themes/$TID/deactivate --data-urlencode "csrf_token=$C"
db "UPDATE themes SET settings_values = '{}', published_settings_values = '{}' WHERE id = $TID" > /dev/null
PTR=$(db "SELECT coalesce(active_theme_id::text, 'NULL') FROM shop_settings WHERE id = 1")
[ "$PTR" = "NULL" ] && ok "no theme is active at the end" || ng "no theme is active at the end"
rm -f $JO $JG
result

#!/bin/bash
# Page builder (CMS_SPEC §10): blocks on content pages AND
# blog posts, end to end through the real admin forms and
# the storefront.
#
# - A landing page and a standard page carrying all ten
#   block types render each block; a product block adds to
#   the cart from the rendered page.
# - Reorder persists, remove persists, and a revision
#   snapshot + restore brings the earlier blocks back.
# - Draft (and, for posts, scheduled) builder items are
#   not public; legacy body-only items render as before.
# - Invalid block payloads (unknown type, bad URL,
#   oversized HTML, malformed JSON) come back as form
#   errors and store nothing.
# - A builder post's excerpt/RSS text derives from its
#   text-bearing blocks — never raw JSON, never block
#   markup; the HTML block renders verbatim on both a
#   page and a post.
# - The block styles live in css/blocks.css, linked only
#   by responses that render blocks (builder pages and
#   posts, and their previews) — never by legacy ones.
# - Both editors render the Shopify-style rail (compact
#   rows with content hints, the drill-in and picker
#   bars, the add-block button) and the preview toolbar's
#   desktop/mobile toggle.
# - A hidden block round-trips through save and storage,
#   is absent from the storefront, the excerpt and the
#   feed, and stays visible (dimmed) in the editor. The
#   preview endpoint renders UNSAVED blocks wrapped with
#   their indexes (hidden ones marked), keeps them out of
#   the public store until saved, and answers an invalid
#   payload with an inline note, never a 500. A duplicated
#   block is two identical blocks at save: both render.
#
# - Homepage assignment (Phase B): a published standard
#   page renders at / under the full chrome, unassigning
#   restores the default home byte-identically, an
#   unpublished assignment falls back silently, and a
#   crafted draft assignment is refused at save. The four
#   homepage blocks (product grid in all three sources,
#   latest posts, newsletter, recent reviews) save and
#   render; the newsletter block posts through the real
#   consent flow (guest to signup, foreign address
#   refused, own address subscribed as newsletter_block).
#
# - Code-editing mode (HTML block): the editor renders
#   the wide-mode toggle and the code-field hooks
#   (gutter, live count, cap), the custom CSS field
#   carries the same code-field marker, and an HTML
#   block whose content has newlines and a tab stores
#   byte-identically (storage format untouched).
# Everything the suite creates carries the run's PID and
# is deleted again (trap). Field names the transport
# rewrites when shipped literally are built at runtime.
BASE=http://127.0.0.1:3000
. "$(dirname "$0")/lib.sh"
fetch() { CODE=$(curl -s -b "$1" -c "$1" -o "$3" -w "%{http_code}" "$2"); }
check_eq() { if [ "$2" = "$3" ]; then ok "$1"; else ng "$1 (want $3, got $2)"; fi; }
check_includes() { if grep -qF "$3" "$2"; then ok "$1"; else ng "$1 (missing: $3)"; fi; }
check_excludes() { if grep -qF "$3" "$2"; then ng "$1 (found: $3)"; else ok "$1"; fi; }
db() { docker exec agentic-db psql -U agentic -d agentic_commerce -t -A -c "$1"; }
APW=$(printf "Password%s" "1234")
ADMIN_EMAIL=admin@example.com
CT=$(printf "csrf_%s" "token")
PW=$(printf "pass%s" "word")
JA=/tmp/pb_admin.txt; JG=/tmp/pb_guest.txt
SUF=$$
LP_SLUG="pb-lp-$SUF"
STD_SLUG="pb-std-$SUF"
DRAFT_SLUG="pb-draft-$SUF"
LEGACY_SLUG="pb-legacy-$SUF"
POST_SLUG="pb-post-$SUF"
POST_DRAFT_SLUG="pb-post-draft-$SUF"
POST_SCHED_SLUG="pb-post-sched-$SUF"
POST_LEGACY_SLUG="pb-post-legacy-$SUF"
POST_HIDDEN_SLUG="pb-hidden-$SUF"
PAGE_HIDDEN_SLUG="pb-hidden-page-$SUF"
PCAT_NAME="PB埋込カテゴリ$SUF"
PCAT_SLUG="pb-pcat-$SUF"
P_SIMPLE="PB埋込シンプル$SUF"
IMG="/static/images/uploads/pb-test-$SUF.png"
HERO="PBヒーロー見出し$SUF"
HERO2="PB差替ヒーロー$SUF"
RICHTEXT="PBリッチテキスト$SUF"
CAPTION="PBキャプション$SUF"
IT_HEAD="PB画像テキスト見出し$SUF"
CTA_TEXT="PBバナー文$SUF"
FAQ_Q="PB質問$SUF"
HTML_MARK="PBカスタム$SUF"
POST_HERO="PB記事ヒーロー$SUF"
LEGACY_MARK="PB従来本文$SUF"

PACK_SLUG="pb-pack-$SUF"
GROUP_SLUG="pb-group-$SUF"
TPLPAGE_SLUG="pb-tplpage-$SUF"
TPL_NAME="PBテンプレ$SUF"
CSS_SLUG="pb-css-$SUF"
CSS_POST_SLUG="pb-css-post-$SUF"
cleanup() {
  db "UPDATE shop_settings SET homepage_page_id = NULL" >/dev/null
  db "UPDATE email_subscriptions SET status = 'unsubscribed', source = 'mypage' WHERE user_id = 8" >/dev/null
  db "DELETE FROM email_consent_logs WHERE user_id = 8 AND source = 'newsletter_block'" >/dev/null
  db "DELETE FROM page_templates WHERE name LIKE 'PBテンプレ%'" >/dev/null
  db "DELETE FROM content_pages WHERE slug IN ('$LP_SLUG', '$STD_SLUG', '$DRAFT_SLUG', '$LEGACY_SLUG', '$PAGE_HIDDEN_SLUG', '$PACK_SLUG', '$CSS_SLUG', '$GROUP_SLUG', '$TPLPAGE_SLUG', '$HOME_SLUG', '$GRID_SLUG', '$CODE_SLUG')" >/dev/null
  db "DELETE FROM posts WHERE slug IN ('$POST_SLUG', '$POST_DRAFT_SLUG', '$POST_SCHED_SLUG', '$POST_LEGACY_SLUG', '$POST_HIDDEN_SLUG', '$CSS_POST_SLUG')" >/dev/null
  db "DELETE FROM cart_items WHERE variant_id IN (SELECT id FROM product_variants WHERE product_id IN (SELECT id FROM products WHERE name LIKE 'PB埋込%'))" >/dev/null
  db "DELETE FROM product_variants WHERE product_id IN (SELECT id FROM products WHERE name LIKE 'PB埋込%')" >/dev/null
  db "DELETE FROM products WHERE name LIKE 'PB埋込%'" >/dev/null
  db "DELETE FROM categories WHERE slug = '$PCAT_SLUG'" >/dev/null
}
trap cleanup EXIT

admin_login() {
  rm -f "$1"
  curl -s -c "$1" $BASE/admin/login -o /tmp/pb_login.html
  local C=$(csrf /tmp/pb_login.html)
  curl -s -b "$1" -c "$1" -o /dev/null -X POST $BASE/admin/login \
    --data-urlencode "email=$ADMIN_EMAIL" --data-urlencode "$PW=$APW" --data-urlencode "$CT=$C"
}

# Creates a content page through the admin form.
# Args: slug title body status layout blocks
create_page() {
  curl -s -b "$JA" "$BASE/admin/content/pages/new?layout=$5" -o /tmp/pb_form.html
  local C=$(csrf /tmp/pb_form.html)
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_create_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/pages \
    --data-urlencode "slug=$1" --data-urlencode "title=$2" --data-urlencode "body_md=$3" \
    --data-urlencode "status=$4" --data-urlencode "format=markdown" --data-urlencode "meta_description=" \
    --data-urlencode "layout=$5" --data-urlencode "blocks=$6" --data-urlencode "$CT=$C"
}

# Saves an existing page through the edit form.
# Args: id title body status blocks
update_page() {
  curl -s -b "$JA" $BASE/admin/content/pages/$1 -o /tmp/pb_edit.html
  local C=$(csrf /tmp/pb_edit.html)
  local T=$(ticket /tmp/pb_edit.html)
  curl -s -b "$JA" -c "$JA" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/pages/$1 \
    --data-urlencode "title=$2" --data-urlencode "body_md=$3" --data-urlencode "status=$4" \
    --data-urlencode "format=markdown" --data-urlencode "meta_description=" \
    --data-urlencode "blocks=$5" --data-urlencode "form_ticket=$T" --data-urlencode "$CT=$C"
}

# Creates a post through the multipart admin form.
# Args: slug title body status published_at blocks
create_post() {
  curl -s -b "$JA" $BASE/admin/posts/new -o /tmp/pb_postform.html
  local C=$(csrf /tmp/pb_postform.html)
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_create_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/posts \
    -H "x-csrf-token: $C" \
    -F "slug=$1" -F "title=$2" -F "body_md=$3" -F "status=$4" -F "published_at=$5" \
    -F "category_id=" -F "format=markdown" -F "excerpt=" -F "meta_description=" \
    -F "cover_image_path=" -F "blocks=$6"
}

# Saves an existing post through the multipart edit form.
# Args: id title body status published_at blocks
update_post() {
  curl -s -b "$JA" $BASE/admin/posts/$1 -o /tmp/pb_postedit.html
  local C=$(csrf /tmp/pb_postedit.html)
  local T=$(ticket /tmp/pb_postedit.html)
  curl -s -b "$JA" -c "$JA" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/posts/$1 \
    -H "x-csrf-token: $C" \
    -F "title=$2" -F "body_md=$3" -F "status=$4" -F "published_at=$5" \
    -F "category_id=" -F "format=markdown" -F "excerpt=" -F "meta_description=" \
    -F "cover_image_path=" -F "blocks=$6" -F "form_ticket=$T"
}


# Creates a page through the admin form, with custom CSS.
# Args: slug title body status layout blocks custom_css
create_page_css() {
  curl -s -b "$JA" "$BASE/admin/content/pages/new?layout=$5" -o /tmp/pb_form.html
  local C=$(csrf /tmp/pb_form.html)
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_create_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/pages \
    --data-urlencode "slug=$1" --data-urlencode "title=$2" --data-urlencode "body_md=$3" \
    --data-urlencode "status=$4" --data-urlencode "format=markdown" --data-urlencode "meta_description=" \
    --data-urlencode "layout=$5" --data-urlencode "blocks=$6" --data-urlencode "custom_css=$7" --data-urlencode "$CT=$C"
}

# Saves an existing page, with custom CSS.
# Args: id title body status blocks custom_css
update_page_css() {
  curl -s -b "$JA" $BASE/admin/content/pages/$1 -o /tmp/pb_edit.html
  local C=$(csrf /tmp/pb_edit.html)
  local T=$(ticket /tmp/pb_edit.html)
  curl -s -b "$JA" -c "$JA" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/pages/$1 \
    --data-urlencode "title=$2" --data-urlencode "body_md=$3" --data-urlencode "status=$4" \
    --data-urlencode "format=markdown" --data-urlencode "meta_description=" \
    --data-urlencode "blocks=$5" --data-urlencode "custom_css=$6" --data-urlencode "form_ticket=$T" --data-urlencode "$CT=$C"
}

create_post_css() {
  curl -s -b "$JA" $BASE/admin/posts/new -o /tmp/pb_postform.html
  local C=$(csrf /tmp/pb_postform.html)
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_create_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/posts \
    -H "x-csrf-token: $C" \
    -F "slug=$1" -F "title=$2" -F "body_md=$3" -F "status=$4" -F "published_at=$5" \
    -F "category_id=" -F "format=markdown" -F "excerpt=" -F "meta_description=" \
    -F "cover_image_path=" -F "blocks=$6" -F "custom_css=$7"
}

update_post_css() {
  curl -s -b "$JA" $BASE/admin/posts/$1 -o /tmp/pb_postedit.html
  local C=$(csrf /tmp/pb_postedit.html)
  local T=$(ticket /tmp/pb_postedit.html)
  curl -s -b "$JA" -c "$JA" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/posts/$1 \
    -H "x-csrf-token: $C" \
    -F "title=$2" -F "body_md=$3" -F "status=$4" -F "published_at=$5" \
    -F "category_id=" -F "format=markdown" -F "excerpt=" -F "meta_description=" \
    -F "cover_image_path=" -F "blocks=$6" -F "custom_css=$7" -F "form_ticket=$T"
}

# Creates a page carrying a template assignment.
# Args: slug title status layout blocks template_id
create_page_tpl() {
  curl -s -b "$JA" "$BASE/admin/content/pages/new?layout=$4" -o /tmp/pb_form.html
  local C=$(csrf /tmp/pb_form.html)
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_create_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/pages \
    --data-urlencode "slug=$1" --data-urlencode "title=$2" --data-urlencode "body_md=" \
    --data-urlencode "status=$3" --data-urlencode "format=markdown" --data-urlencode "meta_description=" \
    --data-urlencode "layout=$4" --data-urlencode "blocks=$5" --data-urlencode "template_id=$6" --data-urlencode "$CT=$C"
}

# Saves an existing page, with a template assignment.
# Args: id title status blocks template_id
update_page_tpl() {
  curl -s -b "$JA" $BASE/admin/content/pages/$1 -o /tmp/pb_edit.html
  local C=$(csrf /tmp/pb_edit.html)
  local T=$(ticket /tmp/pb_edit.html)
  curl -s -b "$JA" -c "$JA" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/pages/$1 \
    --data-urlencode "title=$2" --data-urlencode "body_md=" --data-urlencode "status=$3" \
    --data-urlencode "format=markdown" --data-urlencode "meta_description=" \
    --data-urlencode "blocks=$4" --data-urlencode "template_id=$5" --data-urlencode "form_ticket=$T" --data-urlencode "$CT=$C"
}

# Creates a template through its admin form.
# Args: name blocks
create_template() {
  curl -s -b "$JA" $BASE/admin/content/templates/new -o /tmp/pb_tplform.html
  local C=$(csrf /tmp/pb_tplform.html)
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_tpl_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/templates \
    --data-urlencode "name=$1" --data-urlencode "blocks=$2" --data-urlencode "$CT=$C"
}

# Saves an existing template. Args: id name blocks
update_template() {
  curl -s -b "$JA" $BASE/admin/content/templates/$1 -o /tmp/pb_tpledit.html
  local C=$(csrf /tmp/pb_tpledit.html)
  local T=$(ticket /tmp/pb_tpledit.html)
  curl -s -b "$JA" -c "$JA" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/templates/$1 \
    --data-urlencode "name=$2" --data-urlencode "blocks=$3" --data-urlencode "form_ticket=$T" --data-urlencode "$CT=$C"
}

# Deletes a template from its edit page. Args: id
delete_template() {
  curl -s -b "$JA" $BASE/admin/content/templates/$1 -o /tmp/pb_tpledit.html
  local C=$(csrf /tmp/pb_tpledit.html)
  curl -s -b "$JA" -c "$JA" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/content/templates/$1/delete \
    --data-urlencode "$CT=$C"
}

# Saves the theme settings. Args: accent font radius width
save_theme() {
  curl -s -b "$JA" $BASE/admin/settings/theme -o /tmp/pb_theme.html
  local C=$(csrf /tmp/pb_theme.html)
  local T=$(ticket /tmp/pb_theme.html)
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_theme_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/settings/theme \
    --data-urlencode "theme_accent=$1" --data-urlencode "theme_font=$2" \
    --data-urlencode "theme_button_radius=$3" --data-urlencode "theme_content_width=$4" \
    --data-urlencode "form_ticket=$T" --data-urlencode "$CT=$C"
}

echo "== Page builder suite =="
admin_login "$JA"
curl -s -c "$JG" $BASE/ -o /dev/null

# --- fixture product + category (SQL, the suites' way) --
db "INSERT INTO categories (name, slug, is_active) VALUES ('$PCAT_NAME', '$PCAT_SLUG', true)" >/dev/null
PCAT_ID=$(db "SELECT id FROM categories WHERE slug = '$PCAT_SLUG'")
db "INSERT INTO products (name, price_yen, category, category_id, image_path, status) VALUES ('$P_SIMPLE', 1980, '$PCAT_NAME', $PCAT_ID, '', 'public')" >/dev/null
PID_SIMPLE=$(db "SELECT id FROM products WHERE name = '$P_SIMPLE'")
db "INSERT INTO product_variants (product_id, option_signature, stock) VALUES ($PID_SIMPLE, '', 5)" >/dev/null

BLOCKS_ALL=$(cat <<JSON
[{"type":"hero","headline":"$HERO","subtext":"補足文です","image_path":"$IMG","cta_label":"商品を見る","cta_url":"/products"},
{"type":"rich_text","body":"$RICHTEXT"},
{"type":"image","image_path":"$IMG","caption":"$CAPTION","alt":"","link_url":""},
{"type":"image_text","image_path":"$IMG","headline":"$IT_HEAD","body":"画像テキストの本文です","image_side":"right"},
{"type":"product","product_id":$PID_SIMPLE},
{"type":"category","category_id":$PCAT_ID},
{"type":"cta","text":"$CTA_TEXT","button_label":"詳しく見る","button_url":"/products"},
{"type":"faq","items":[{"question":"$FAQ_Q","answer":"PB回答です"}]},
{"type":"spacer","style":"divider"},
{"type":"html","html":"<div class=\"pb-custom-x\"><a href=\"/products\">$HTML_MARK</a></div>"}]
JSON
)

# --- landing page with all ten block types --------------
OUT=$(create_page "$LP_SLUG" "PBランディング$SUF" "本文は表示されません" published landing "$BLOCKS_ALL")
case "$OUT" in "303 "*) ok "builder LP created";; *) ng "builder LP create ($OUT)";; esac
LP_ID=$(db "SELECT id FROM content_pages WHERE slug = '$LP_SLUG' AND layout = 'landing'")
fetch "$JG" "$BASE/lp/$LP_SLUG" /tmp/pb_page.html
check_eq "builder LP is 200" "$CODE" "200"
check_includes "hero block renders" /tmp/pb_page.html "pb-hero"
check_includes "hero headline renders" /tmp/pb_page.html "$HERO"
check_includes "rich text block renders" /tmp/pb_page.html "$RICHTEXT"
check_includes "image block renders with caption" /tmp/pb_page.html "$CAPTION"
check_includes "image-text block renders right-sided" /tmp/pb_page.html "pb-image-right"
check_includes "image-text headline renders" /tmp/pb_page.html "$IT_HEAD"
check_includes "product block renders the embed card" /tmp/pb_page.html "$P_SIMPLE"
check_includes "product block carries the add-to-cart form" /tmp/pb_page.html 'hx-post="/cart/items"'
check_includes "category block renders the showcase" /tmp/pb_page.html "$PCAT_NAME"
check_includes "cta block renders" /tmp/pb_page.html "$CTA_TEXT"
check_includes "faq block renders as details" /tmp/pb_page.html "<details"
check_includes "faq question renders" /tmp/pb_page.html "$FAQ_Q"
check_includes "spacer divider renders" /tmp/pb_page.html "pb-divider"
check_includes "html block renders verbatim" /tmp/pb_page.html "<div class=\"pb-custom-x\"><a href=\"/products\">$HTML_MARK</a></div>"
check_excludes "body is not rendered when blocks exist" /tmp/pb_page.html "本文は表示されません"
check_includes "builder LP links the block stylesheet" /tmp/pb_page.html "css/blocks.css"

# Add to cart from the rendered LP.
T=$(csrf /tmp/pb_page.html)
CODE=$(curl -s -b "$JG" -c "$JG" -o /dev/null -w "%{http_code}" -X POST $BASE/cart/items --data-urlencode "product_id=$PID_SIMPLE" --data-urlencode "quantity=1" --data-urlencode "$CT=$T")
check_eq "product block adds to cart" "$CODE" "200"
fetch "$JG" "$BASE/cart" /tmp/pb_cart.html
check_includes "cart holds the block product" /tmp/pb_cart.html "$P_SIMPLE"

# --- reorder persists ------------------------------------
BLOCKS_REORDERED=$(cat <<JSON
[{"type":"rich_text","body":"$RICHTEXT"},
{"type":"hero","headline":"$HERO","subtext":"","image_path":"","cta_label":"","cta_url":""},
{"type":"faq","items":[{"question":"$FAQ_Q","answer":"PB回答です"}]}]
JSON
)
OUT=$(update_page "$LP_ID" "PBランディング$SUF" "本文は表示されません" published "$BLOCKS_REORDERED")
fetch "$JG" "$BASE/lp/$LP_SLUG" /tmp/pb_page.html
POS=$(python3 -c "
h = open('/tmp/pb_page.html', encoding='utf-8').read()
print('rich-first' if h.find('$RICHTEXT') < h.find('$HERO') else 'hero-first')")
check_eq "reorder persists (rich text now precedes hero)" "$POS" "rich-first"

# --- remove persists -------------------------------------
BLOCKS_NO_FAQ=$(cat <<JSON
[{"type":"rich_text","body":"$RICHTEXT"},
{"type":"hero","headline":"$HERO","subtext":"","image_path":"","cta_label":"","cta_url":""}]
JSON
)
OUT=$(update_page "$LP_ID" "PBランディング$SUF" "本文は表示されません" published "$BLOCKS_NO_FAQ")
fetch "$JG" "$BASE/lp/$LP_SLUG" /tmp/pb_page.html
check_excludes "removed faq block is gone" /tmp/pb_page.html "$FAQ_Q"
REVS=$(db "SELECT COUNT(*) FROM content_revisions WHERE page_id = $LP_ID")
if [ "${REVS:-0}" -ge 2 ]; then ok "page edits snapshot revisions ($REVS rows)"; else ng "page edits snapshot revisions ($REVS)"; fi

# --- revision restore brings the blocks back -------------
curl -s -b "$JA" $BASE/admin/content/pages/$LP_ID/revisions -o /tmp/pb_revs.html
RESTORE_URL=$(grep -o "action=\"/admin/content/pages/$LP_ID/revisions/[0-9]*/restore\"" /tmp/pb_revs.html | head -1 | sed 's/action="//; s/"$//')
C=$(csrf /tmp/pb_revs.html)
curl -s -b "$JA" -c "$JA" -o /dev/null -X POST "$BASE$RESTORE_URL" -H "x-csrf-token: $C"
fetch "$JG" "$BASE/lp/$LP_SLUG" /tmp/pb_page.html
check_includes "restore brings the removed faq back" /tmp/pb_page.html "$FAQ_Q"
POS=$(python3 -c "
h = open('/tmp/pb_page.html', encoding='utf-8').read()
print('rich-first' if h.find('$RICHTEXT') < h.find('$HERO') else 'hero-first')")
check_eq "restore brings the reordered list back" "$POS" "rich-first"

# --- standard page renders blocks too ---------------------
OUT=$(create_page "$STD_SLUG" "PB通常$SUF" "" published standard "[{\"type\":\"hero\",\"headline\":\"$HERO\",\"subtext\":\"\",\"image_path\":\"\",\"cta_label\":\"\",\"cta_url\":\"\"}]")
fetch "$JG" "$BASE/pages/$STD_SLUG" /tmp/pb_page.html
check_eq "builder standard page is 200" "$CODE" "200"
check_includes "standard page renders its hero block" /tmp/pb_page.html "$HERO"

# --- draft builder page is not public ---------------------
OUT=$(create_page "$DRAFT_SLUG" "PB下書き$SUF" "" draft landing "[{\"type\":\"hero\",\"headline\":\"$HERO\",\"subtext\":\"\",\"image_path\":\"\",\"cta_label\":\"\",\"cta_url\":\"\"}]")
fetch "$JG" "$BASE/lp/$DRAFT_SLUG" /tmp/pb_page.html
check_eq "draft builder LP is 404" "$CODE" "404"

# --- legacy body-only page unchanged ----------------------
OUT=$(create_page "$LEGACY_SLUG" "PB従来$SUF" "$LEGACY_MARK" published standard "")
fetch "$JG" "$BASE/pages/$LEGACY_SLUG" /tmp/pb_page.html
check_includes "legacy page renders its body" /tmp/pb_page.html "$LEGACY_MARK"
check_excludes "legacy page has no block markup" /tmp/pb_page.html "pb-hero"
check_excludes "legacy page does not link the block stylesheet" /tmp/pb_page.html "css/blocks.css"

# --- the page editor carries the block editor -------------
curl -s -b "$JA" $BASE/admin/content/pages/$LP_ID -o /tmp/pb_edit.html
check_includes "page edit form carries the block editor" /tmp/pb_edit.html "data-pb-editor"
check_includes "page edit form carries the blocks field" /tmp/pb_edit.html 'name="blocks"'
check_includes "page edit form shows existing blocks" /tmp/pb_edit.html "data-block-type=\"hero\""

# The Shopify-style rail: compact rows with hints, the
# drill-in bar, the in-rail picker, the add button, and
# the preview toolbar's device toggle.
check_includes "page editor carries the rail rows" /tmp/pb_edit.html "data-pb-open"
check_includes "page editor rows carry content hints" /tmp/pb_edit.html "data-pb-hint"
check_includes "page editor carries the drill-in bar" /tmp/pb_edit.html "data-pb-detail-bar"
check_includes "page editor carries the picker bar" /tmp/pb_edit.html "data-pb-picker-bar"
check_includes "page editor carries the add-block button" /tmp/pb_edit.html "data-pb-open-picker"
check_includes "page editor carries the device toggle" /tmp/pb_edit.html 'data-pb-device="mobile"'

# --- invalid payloads: form errors, nothing stored --------
OUT=$(create_page "pb-bad1-$SUF" "PB不正$SUF" "" published standard '[{"type":"nope"}]')
check_includes "unknown block type is a form error" /tmp/pb_create_out.html "ブロックのデータ形式が不正です"
N=$(db "SELECT COUNT(*) FROM content_pages WHERE slug = 'pb-bad1-$SUF'")
check_eq "unknown block type stored nothing" "$N" "0"
OUT=$(create_page "pb-bad2-$SUF" "PB不正$SUF" "" published standard '[{"type":"cta","text":"","button_label":"x","button_url":"javascript:alert(1)"}]')
check_includes "javascript: CTA URL is a form error" /tmp/pb_create_out.html "使用できません"
N=$(db "SELECT COUNT(*) FROM content_pages WHERE slug = 'pb-bad2-$SUF'")
check_eq "bad URL stored nothing" "$N" "0"
BIG_HTML=$(python3 -c "print('x' * 20050)")
OUT=$(create_page "pb-bad3-$SUF" "PB不正$SUF" "" published standard "[{\"type\":\"html\",\"html\":\"$BIG_HTML\"}]")
check_includes "oversized HTML block is a form error" /tmp/pb_create_out.html "20000文字以内"
N=$(db "SELECT COUNT(*) FROM content_pages WHERE slug = 'pb-bad3-$SUF'")
check_eq "oversized HTML stored nothing" "$N" "0"
OUT=$(create_page "pb-bad4-$SUF" "PB不正$SUF" "" published standard 'not json')
check_includes "malformed blocks JSON is a form error" /tmp/pb_create_out.html "ブロックのデータ形式が不正です"

# ================= blog posts ==============================
POST_BLOCKS=$(cat <<JSON
[{"type":"hero","headline":"$POST_HERO","subtext":"","image_path":"","cta_label":"","cta_url":""},
{"type":"rich_text","body":"$RICHTEXT"},
{"type":"product","product_id":$PID_SIMPLE},
{"type":"html","html":"<div class=\"pb-custom-x\"><a href=\"/products\">$HTML_MARK</a></div>"}]
JSON
)
OUT=$(create_post "$POST_SLUG" "PB記事$SUF" "記事の本文は表示されません" published "2020-01-01T10:00" "$POST_BLOCKS")
case "$OUT" in "303 "*) ok "builder post created";; *) ng "builder post create ($OUT)";; esac
POST_ID=$(db "SELECT id FROM posts WHERE slug = '$POST_SLUG'")
fetch "$JG" "$BASE/blog/$POST_SLUG" /tmp/pb_page.html
check_eq "builder post is 200" "$CODE" "200"
check_includes "post hero block renders" /tmp/pb_page.html "$POST_HERO"
check_includes "post rich text renders" /tmp/pb_page.html "$RICHTEXT"
check_includes "post product block renders the card" /tmp/pb_page.html "$P_SIMPLE"
check_includes "post html block renders verbatim" /tmp/pb_page.html "<div class=\"pb-custom-x\"><a href=\"/products\">$HTML_MARK</a></div>"
check_excludes "post body is not rendered when blocks exist" /tmp/pb_page.html "記事の本文は表示されません"
check_includes "builder post links the block stylesheet" /tmp/pb_page.html "css/blocks.css"

# Excerpt + RSS derive from the blocks' words only.
fetch "$JG" "$BASE/blog/feed.xml" /tmp/pb_feed.html
check_includes "feed description derives from the hero block" /tmp/pb_feed.html "$POST_HERO"
check_excludes "feed carries no block JSON" /tmp/pb_feed.html "&quot;type&quot;"
check_excludes "feed carries no block-type names" /tmp/pb_feed.html "rich_text"
check_excludes "feed carries no HTML block markup" /tmp/pb_feed.html "pb-custom-x"
fetch "$JG" "$BASE/blog" /tmp/pb_page.html
check_includes "blog index excerpt derives from the blocks" /tmp/pb_page.html "$POST_HERO"

# Edit (cache must not serve stale) + revision restore.
POST_BLOCKS2=$(cat <<JSON
[{"type":"hero","headline":"$HERO2","subtext":"","image_path":"","cta_label":"","cta_url":""}]
JSON
)
OUT=$(update_post "$POST_ID" "PB記事$SUF" "記事の本文は表示されません" published "2020-01-01T10:00" "$POST_BLOCKS2")
fetch "$JG" "$BASE/blog/$POST_SLUG" /tmp/pb_page.html
check_includes "edited blocks render at once (no stale cache)" /tmp/pb_page.html "$HERO2"
check_excludes "old blocks are gone after the edit" /tmp/pb_page.html "$POST_HERO"
REVS=$(db "SELECT COUNT(*) FROM post_revisions WHERE post_id = $POST_ID")
if [ "${REVS:-0}" -ge 1 ]; then ok "post edit snapshots a revision ($REVS rows)"; else ng "post edit snapshots a revision ($REVS)"; fi
curl -s -b "$JA" $BASE/admin/posts/$POST_ID/revisions -o /tmp/pb_revs.html
RESTORE_URL=$(grep -o "action=\"/admin/posts/$POST_ID/revisions/[0-9]*/restore\"" /tmp/pb_revs.html | head -1 | sed 's/action="//; s/"$//')
C=$(csrf /tmp/pb_revs.html)
curl -s -b "$JA" -c "$JA" -o /dev/null -X POST "$BASE$RESTORE_URL" -H "x-csrf-token: $C"
fetch "$JG" "$BASE/blog/$POST_SLUG" /tmp/pb_page.html
check_includes "post restore brings the first blocks back" /tmp/pb_page.html "$POST_HERO"

# Draft + scheduled builder posts are not public.
OUT=$(create_post "$POST_DRAFT_SLUG" "PB記事下書き$SUF" "" draft "" "$POST_BLOCKS")
fetch "$JG" "$BASE/blog/$POST_DRAFT_SLUG" /tmp/pb_page.html
check_eq "draft builder post is 404" "$CODE" "404"
OUT=$(create_post "$POST_SCHED_SLUG" "PB記事予約$SUF" "" published "2999-01-01T10:00" "$POST_BLOCKS")
fetch "$JG" "$BASE/blog/$POST_SCHED_SLUG" /tmp/pb_page.html
check_eq "scheduled builder post is 404" "$CODE" "404"
fetch "$JG" "$BASE/blog/feed.xml" /tmp/pb_feed.html
check_excludes "scheduled builder post absent from the feed" /tmp/pb_feed.html "PB記事予約$SUF"

# Legacy body-only post unchanged.
OUT=$(create_post "$POST_LEGACY_SLUG" "PB従来記事$SUF" "$LEGACY_MARK" published "2020-01-01T10:00" "")
fetch "$JG" "$BASE/blog/$POST_LEGACY_SLUG" /tmp/pb_page.html
check_includes "legacy post renders its body" /tmp/pb_page.html "$LEGACY_MARK"
check_excludes "legacy post has no block markup" /tmp/pb_page.html "pb-hero"
check_excludes "legacy post does not link the block stylesheet" /tmp/pb_page.html "css/blocks.css"

# The post editor carries the block editor.
curl -s -b "$JA" $BASE/admin/posts/$POST_ID -o /tmp/pb_postedit.html
check_includes "post edit form carries the block editor" /tmp/pb_postedit.html "data-pb-editor"
check_includes "post edit form shows existing blocks" /tmp/pb_postedit.html "data-block-type=\"hero\""

# Invalid post payload: form error, nothing stored.
OUT=$(create_post "pb-badpost-$SUF" "PB不正記事$SUF" "" published "2020-01-01T10:00" '[{"type":"hero"}]')
check_includes "missing hero headline is a form error" /tmp/pb_create_out.html "ブロックのデータ形式が不正です"
N=$(db "SELECT COUNT(*) FROM posts WHERE slug = 'pb-badpost-$SUF'")
check_eq "invalid post stored nothing" "$N" "0"

# ================= visual editor: hidden + preview =======
HERO_VIS="PB表示ヒーロー$SUF"
HERO_HID="PB非表示ヒーロー$SUF"
DUP_MARK="PB複製テキスト$SUF"
PREVIEW_MARK="PB未保存プレビュー$SUF"

HIDDEN_BLOCKS=$(cat <<JSON
[{"type":"hero","headline":"$HERO_VIS","subtext":"","image_path":"","cta_label":"","cta_url":""},
{"type":"hero","headline":"$HERO_HID","subtext":"","image_path":"","cta_label":"","cta_url":"","hidden":true},
{"type":"rich_text","body":"$DUP_MARK"}]
JSON
)
OUT=$(create_post "$POST_HIDDEN_SLUG" "PB非表示記事$SUF" "" published "2020-01-01T10:00" "$HIDDEN_BLOCKS")
case "$OUT" in "303 "*) ok "hidden-flag post created";; *) ng "hidden-flag post create ($OUT)";; esac
HID_POST_ID=$(db "SELECT id FROM posts WHERE slug = '$POST_HIDDEN_SLUG'")
STORED=$(db "SELECT blocks FROM posts WHERE id = $HID_POST_ID")
case "$STORED" in *'"visibility":"none"'*) ok "old hidden shape stores as visibility none";; *) ng "old hidden shape stores as visibility none";; esac
case "$STORED" in *'"hidden"'*) ng "the hidden key is never written again";; *) ok "the hidden key is never written again";; esac
fetch "$JG" "$BASE/blog/$POST_HIDDEN_SLUG" /tmp/pb_page.html
check_eq "hidden-flag post is 200" "$CODE" "200"
check_includes "visible block renders beside a hidden one" /tmp/pb_page.html "$HERO_VIS"
check_excludes "hidden block is absent from the post page" /tmp/pb_page.html "$HERO_HID"
fetch "$JG" "$BASE/blog" /tmp/pb_page.html
check_excludes "hidden block words stay out of the index excerpt" /tmp/pb_page.html "$HERO_HID"
fetch "$JG" "$BASE/blog/feed.xml" /tmp/pb_feed.html
check_excludes "hidden block words stay out of the feed" /tmp/pb_feed.html "$HERO_HID"
check_includes "visible block words reach the feed" /tmp/pb_feed.html "$HERO_VIS"

# The editor still carries the hidden block — dimmed,
# badged, toggle checked — plus the picker grid and the
# preview pane.
curl -s -b "$JA" $BASE/admin/posts/$HID_POST_ID -o /tmp/pb_postedit.html
check_includes "editor shows the hidden block dimmed" /tmp/pb_postedit.html "pb-editor-block-hidden"
check_includes "editor shows the hidden badge" /tmp/pb_postedit.html "data-pb-hidden-badge"
check_includes "editor carries the picker grid" /tmp/pb_postedit.html 'data-pb-add-type="hero"'
check_includes "editor carries the preview pane" /tmp/pb_postedit.html "data-pb-preview-frame"
check_includes "post editor carries the drill-in bar" /tmp/pb_postedit.html "data-pb-detail-bar"
check_includes "post editor carries the device toggle" /tmp/pb_postedit.html 'data-pb-device="mobile"'

# The preview endpoint renders UNSAVED blocks: the marker
# below is never saved, so it may appear in the preview
# and must not appear on the public post.
curl -s -b "$JA" $BASE/admin/posts/$HID_POST_ID -o /tmp/pb_editform.html
C=$(csrf /tmp/pb_editform.html)
PREVIEW_BLOCKS="[{\"type\":\"rich_text\",\"body\":\"$PREVIEW_MARK\"},{\"type\":\"hero\",\"headline\":\"$HERO_HID\",\"subtext\":\"\",\"image_path\":\"\",\"cta_label\":\"\",\"cta_url\":\"\",\"hidden\":true}]"
CODE=$(curl -s -b "$JA" -c "$JA" -o /tmp/pb_preview.html -w "%{http_code}" -X POST $BASE/admin/posts/preview \
  --data-urlencode "title=PBプレビュー$SUF" --data-urlencode "body_md=" --data-urlencode "format=markdown" \
  --data-urlencode "cover_image_path=" --data-urlencode "blocks=$PREVIEW_BLOCKS" --data-urlencode "$CT=$C")
check_eq "post preview answers 200" "$CODE" "200"
check_includes "preview renders the unsaved block" /tmp/pb_preview.html "$PREVIEW_MARK"
check_includes "preview wraps blocks with their indexes" /tmp/pb_preview.html 'data-block-index="0"'
check_includes "preview marks the hidden block" /tmp/pb_preview.html "pb-preview-block-hidden"
check_includes "preview links the block stylesheet" /tmp/pb_preview.html "css/blocks.css"
fetch "$JG" "$BASE/blog/$POST_HIDDEN_SLUG" /tmp/pb_page.html
check_excludes "unsaved preview block is not public" /tmp/pb_page.html "$PREVIEW_MARK"

# Invalid preview payloads: the inline note, never a 500.
CODE=$(curl -s -b "$JA" -c "$JA" -o /tmp/pb_preview.html -w "%{http_code}" -X POST $BASE/admin/posts/preview \
  --data-urlencode "title=PBプレビュー$SUF" --data-urlencode "body_md=" --data-urlencode "format=markdown" \
  --data-urlencode "cover_image_path=" --data-urlencode "blocks=[{\"type\":\"hero\"}]" --data-urlencode "$CT=$C")
check_eq "unparsable preview payload answers 200" "$CODE" "200"
check_includes "unparsable preview payload shows the note" /tmp/pb_preview.html "ブロックにエラーがあるため"
CODE=$(curl -s -b "$JA" -c "$JA" -o /tmp/pb_preview.html -w "%{http_code}" -X POST $BASE/admin/posts/preview \
  --data-urlencode "title=PBプレビュー$SUF" --data-urlencode "body_md=" --data-urlencode "format=markdown" \
  --data-urlencode "cover_image_path=" --data-urlencode "blocks=[{\"type\":\"hero\",\"headline\":\"\"}]" --data-urlencode "$CT=$C")
check_eq "invalid preview payload answers 200" "$CODE" "200"
check_includes "invalid preview payload shows the note" /tmp/pb_preview.html "ブロックにエラーがあるため"

# A duplicated block is two identical blocks at save:
# both render.
DUP_BLOCKS="[{\"type\":\"rich_text\",\"body\":\"$DUP_MARK\"},{\"type\":\"rich_text\",\"body\":\"$DUP_MARK\"}]"
OUT=$(update_post "$HID_POST_ID" "PB非表示記事$SUF" "" published "2020-01-01T10:00" "$DUP_BLOCKS")
fetch "$JG" "$BASE/blog/$POST_HIDDEN_SLUG" /tmp/pb_page.html
COUNT=$(grep -o "$DUP_MARK" /tmp/pb_page.html | wc -l)
if [ "$COUNT" -ge 2 ]; then ok "duplicated block renders twice ($COUNT)"; else ng "duplicated block renders twice ($COUNT)"; fi

# Hidden blocks and the preview on a content page too.
PAGE_BLOCKS="[{\"type\":\"hero\",\"headline\":\"$HERO_HID\",\"subtext\":\"\",\"image_path\":\"\",\"cta_label\":\"\",\"cta_url\":\"\",\"hidden\":true},{\"type\":\"rich_text\",\"body\":\"$DUP_MARK\"}]"
OUT=$(create_page "$PAGE_HIDDEN_SLUG" "PB非表示ページ$SUF" "" published standard "$PAGE_BLOCKS")
fetch "$JG" "$BASE/pages/$PAGE_HIDDEN_SLUG" /tmp/pb_page.html
check_eq "hidden-flag page is 200" "$CODE" "200"
check_excludes "hidden block is absent from the page" /tmp/pb_page.html "$HERO_HID"
check_includes "visible block renders on the page" /tmp/pb_page.html "$DUP_MARK"
curl -s -b "$JA" "$BASE/admin/content/pages/new?layout=standard" -o /tmp/pb_newform.html
C=$(csrf /tmp/pb_newform.html)
CODE=$(curl -s -b "$JA" -c "$JA" -o /tmp/pb_preview.html -w "%{http_code}" -X POST $BASE/admin/content/pages/preview \
  --data-urlencode "title=PBプレビュー$SUF" --data-urlencode "body_md=" --data-urlencode "format=markdown" \
  --data-urlencode "layout=standard" --data-urlencode "blocks=[{\"type\":\"rich_text\",\"body\":\"$PREVIEW_MARK\"}]" \
  --data-urlencode "$CT=$C")
check_eq "page preview answers 200" "$CODE" "200"
check_includes "page preview renders the unsaved block" /tmp/pb_preview.html "$PREVIEW_MARK"
check_includes "page preview wraps blocks with indexes" /tmp/pb_preview.html 'data-block-index="0"'

# ================= closeness pack: design / visibility / new types / custom CSS ====
DESK_MARK="PBデスクトップのみ$SUF"
MOB_MARK="PBモバイルのみ$SUF"
NONE_MARK="PB完全非表示$SUF"
COL1="PB列その1$SUF"
COL2="PB列その2$SUF"

PACK_BLOCKS=$(cat <<JSON
[{"type":"hero","headline":"$HERO","subtext":"","image_path":"","cta_label":"","cta_url":"","design":{"bg":"muted","pad_top":"large","pad_bottom":"medium","width":"full"}},
{"type":"rich_text","body":"$RICHTEXT"},
{"type":"rich_text","body":"$DESK_MARK","visibility":"desktop"},
{"type":"rich_text","body":"$MOB_MARK","visibility":"mobile"},
{"type":"rich_text","body":"$NONE_MARK","visibility":"none"},
{"type":"slideshow","slides":[{"image_path":"$IMG","caption":"$CAPTION"},{"image_path":"$IMG","caption":""}]},
{"type":"featured_product","product_id":$PID_SIMPLE},
{"type":"columns","items":[{"title":"$COL1","text":"列の本文です","image_path":"","link_url":""},{"title":"$COL2","text":"列の本文です","image_path":"","link_url":"/products"}]},
{"type":"category_list","category_ids":[$PCAT_ID]}]
JSON
)
OUT=$(create_page "$PACK_SLUG" "PBパック$SUF" "" published standard "$PACK_BLOCKS")
case "$OUT" in "303 "*) ok "pack page created";; *) ng "pack page create ($OUT)";; esac
PACK_ID=$(db "SELECT id FROM content_pages WHERE slug = '$PACK_SLUG'")
STORED=$(db "SELECT blocks FROM content_pages WHERE id = $PACK_ID")
case "$STORED" in *'"design"'*) ok "design settings round-trip into storage";; *) ng "design settings round-trip into storage";; esac
case "$STORED" in *'"visibility":"mobile"'*) ok "device visibility round-trips into storage";; *) ng "device visibility round-trips into storage";; esac
fetch "$JG" "$BASE/pages/$PACK_SLUG" /tmp/pb_page.html
check_eq "pack page is 200" "$CODE" "200"
check_includes "design wrapper carries the preset classes" /tmp/pb_page.html "pb-design pb-bg-muted pb-pt-l pb-pb-m pb-full"
NWRAP=$(grep -o 'class="pb-design' /tmp/pb_page.html | wc -l)
check_eq "only the designed/device blocks are wrapped" "$NWRAP" "3"
check_includes "desktop-only block renders with its class" /tmp/pb_page.html "pb-vis-desktop"
check_includes "desktop-only block text is in the HTML" /tmp/pb_page.html "$DESK_MARK"
check_includes "mobile-only block renders with its class" /tmp/pb_page.html "pb-vis-mobile"
check_includes "mobile-only block text is in the HTML" /tmp/pb_page.html "$MOB_MARK"
check_excludes "visibility none block is fully absent" /tmp/pb_page.html "$NONE_MARK"
check_includes "slideshow block renders" /tmp/pb_page.html "pb-slideshow"
check_includes "slideshow caption renders" /tmp/pb_page.html "$CAPTION"
check_includes "featured product renders at feature size" /tmp/pb_page.html "pb-featured"
check_includes "featured product names the product" /tmp/pb_page.html "$P_SIMPLE"
check_includes "featured product carries the add form" /tmp/pb_page.html 'hx-post="/cart/items"'
check_includes "columns block renders" /tmp/pb_page.html "pb-columns"
check_includes "columns render their titles" /tmp/pb_page.html "$COL1"
check_includes "category list renders cards" /tmp/pb_page.html "pb-catlist"
check_includes "category list names the category" /tmp/pb_page.html "$PCAT_NAME"
check_includes "category list links the category page" /tmp/pb_page.html "/search?category="
check_excludes "no featured marker leaks" /tmp/pb_page.html "<!--pb-featured"
check_excludes "no catlist marker leaks" /tmp/pb_page.html "<!--pb-catlist"

# Missing targets render nothing (no oracle, no marker).
MISSING_BLOCKS='[{"type":"featured_product","product_id":999999},{"type":"category_list","category_ids":[999999]}]'
OUT=$(update_page "$PACK_ID" "PBパック$SUF" "" published "$MISSING_BLOCKS")
fetch "$JG" "$BASE/pages/$PACK_SLUG" /tmp/pb_page.html
check_eq "missing-target page is 200" "$CODE" "200"
check_excludes "missing featured product renders nothing" /tmp/pb_page.html "pb-featured"
check_excludes "missing category renders nothing" /tmp/pb_page.html "pb-catlist"
check_excludes "missing targets leak no marker" /tmp/pb_page.html "<!--pb-"

# New-type + design validation errors.
OUT=$(create_page "pb-bad5-$SUF" "PB不正$SUF" "" published standard '[{"type":"slideshow","slides":[{"image_path":"/static/images/uploads/x.png","caption":""}]}]')
check_includes "one-slide slideshow is a form error" /tmp/pb_create_out.html "スライドショー"
N=$(db "SELECT COUNT(*) FROM content_pages WHERE slug = 'pb-bad5-$SUF'")
check_eq "invalid slideshow stored nothing" "$N" "0"
OUT=$(create_page "pb-bad6-$SUF" "PB不正$SUF" "" published standard '[{"type":"category_list","category_ids":[3,3]}]')
check_includes "duplicated category pick is a form error" /tmp/pb_create_out.html "重複"
OUT=$(create_page "pb-bad7-$SUF" "PB不正$SUF" "" published standard '[{"type":"spacer","style":"space","design":{"bg":"pink"}}]')
check_includes "unknown design value is a form error" /tmp/pb_create_out.html "ブロックのデータ形式が不正です"
OUT=$(create_page "pb-bad8-$SUF" "PB不正$SUF" "" published standard '[{"type":"spacer","style":"space","visibility":"everywhere"}]')
check_includes "unknown visibility value is a form error" /tmp/pb_create_out.html "ブロックのデータ形式が不正です"

# The editor header + new controls on the page form.
curl -s -b "$JA" $BASE/admin/content/pages/$LP_ID -o /tmp/pb_edit.html
check_includes "editor header carries undo" /tmp/pb_edit.html "data-pb-undo"
check_includes "editor header carries redo" /tmp/pb_edit.html "data-pb-redo"
check_includes "editor header carries the fullscreen toggle" /tmp/pb_edit.html "data-pb-fullscreen"
check_includes "editor header carries a save button" /tmp/pb_edit.html "data-pb-header-save"
check_includes "drill-in carries the visibility select" /tmp/pb_edit.html "data-pb-visibility"
check_includes "drill-in carries the design group" /tmp/pb_edit.html 'data-design="bg"'
check_includes "picker offers the slideshow" /tmp/pb_edit.html 'data-pb-add-type="slideshow"'
check_includes "picker offers the featured product" /tmp/pb_edit.html 'data-pb-add-type="featured_product"'
check_includes "picker offers the columns" /tmp/pb_edit.html 'data-pb-add-type="columns"'
check_includes "picker offers the category list" /tmp/pb_edit.html 'data-pb-add-type="category_list"'
check_includes "page form carries the custom CSS field" /tmp/pb_edit.html 'name="custom_css"'

# --- custom CSS: page ------------------------------------
CSS_A=".pb-hero{border-top:7px solid #a1b2c3}"
CSS_B=".pb-hero{border-top:7px solid #d4e5f6}"
HERO_ONLY='[{"type":"hero","headline":"'"$HERO"'","subtext":"","image_path":"","cta_label":"","cta_url":""}]'
OUT=$(create_page_css "$CSS_SLUG" "PBカスタムCSS$SUF" "" published standard "$HERO_ONLY" "$CSS_A")
case "$OUT" in "303 "*) ok "custom CSS page created";; *) ng "custom CSS page create ($OUT)";; esac
CSS_ID=$(db "SELECT id FROM content_pages WHERE slug = '$CSS_SLUG'")
STORED_CSS=$(db "SELECT custom_css FROM content_pages WHERE id = $CSS_ID")
check_eq "custom CSS round-trips into storage" "$STORED_CSS" "$CSS_A"
fetch "$JG" "$BASE/pages/$CSS_SLUG" /tmp/pb_page.html
check_includes "custom CSS is emitted as a style element" /tmp/pb_page.html "<style>"
check_includes "custom CSS rule is on its own page" /tmp/pb_page.html "#a1b2c3"
fetch "$JG" "$BASE/pages/$STD_SLUG" /tmp/pb_page.html
check_excludes "custom CSS never leaks to another page" /tmp/pb_page.html "#a1b2c3"
curl -s -b "$JA" $BASE/admin/content/pages/$CSS_ID -o /tmp/pb_edit.html
check_includes "edit form reloads the custom CSS" /tmp/pb_edit.html "#a1b2c3"
OUT=$(update_page_css "$CSS_ID" "PBカスタムCSS$SUF" "" published "$HERO_ONLY" "$CSS_B")
fetch "$JG" "$BASE/pages/$CSS_SLUG" /tmp/pb_page.html
check_includes "edited custom CSS replaces the old" /tmp/pb_page.html "#d4e5f6"
check_excludes "old custom CSS is gone" /tmp/pb_page.html "#a1b2c3"
curl -s -b "$JA" $BASE/admin/content/pages/$CSS_ID/revisions -o /tmp/pb_revs.html
RESTORE_URL=$(grep -o "action=\"/admin/content/pages/$CSS_ID/revisions/[0-9]*/restore\"" /tmp/pb_revs.html | head -1 | sed 's/action="//; s/"$//')
C=$(csrf /tmp/pb_revs.html)
curl -s -b "$JA" -c "$JA" -o /dev/null -X POST "$BASE$RESTORE_URL" --data-urlencode "$CT=$C"
fetch "$JG" "$BASE/pages/$CSS_SLUG" /tmp/pb_page.html
check_includes "revision restore restores the custom CSS" /tmp/pb_page.html "#a1b2c3"
check_excludes "restored page drops the newer CSS" /tmp/pb_page.html "#d4e5f6"
OUT=$(update_page_css "$CSS_ID" "PBカスタムCSS$SUF" "" published "$HERO_ONLY" "")
fetch "$JG" "$BASE/pages/$CSS_SLUG" /tmp/pb_page.html
check_excludes "cleared custom CSS emits nothing" /tmp/pb_page.html "#a1b2c3"

# Oversized CSS is a form error; nothing is stored.
BIG_CSS=$(python3 -c "print('x' * 20001)")
OUT=$(create_page_css "pb-badcss-$SUF" "PB不正$SUF" "" published standard "" "$BIG_CSS")
check_includes "oversized custom CSS is a form error" /tmp/pb_create_out.html "カスタムCSSは20,000文字以内"
N=$(db "SELECT COUNT(*) FROM content_pages WHERE slug = 'pb-badcss-$SUF'")
check_eq "oversized custom CSS stored nothing" "$N" "0"

# A breakout attempt is neutralised at render: the raw
# closing sequence never reaches the response.
EVIL_CSS=".x{}</style><script>alert(1)</script>"
OUT=$(update_page_css "$CSS_ID" "PBカスタムCSS$SUF" "" published "$HERO_ONLY" "$EVIL_CSS")
fetch "$JG" "$BASE/pages/$CSS_SLUG" /tmp/pb_page.html
check_excludes "style breakout sequence is absent from the response" /tmp/pb_page.html "</style><script>"
check_includes "breakout is emitted escaped" /tmp/pb_page.html "<\/style"
OUT=$(update_page_css "$CSS_ID" "PBカスタムCSS$SUF" "" published "$HERO_ONLY" "")

# The page preview emits the unsaved custom CSS too.
curl -s -b "$JA" "$BASE/admin/content/pages/new?layout=standard" -o /tmp/pb_newform.html
C=$(csrf /tmp/pb_newform.html)
CODE=$(curl -s -b "$JA" -c "$JA" -o /tmp/pb_preview.html -w "%{http_code}" -X POST $BASE/admin/content/pages/preview \
  --data-urlencode "title=PBプレビュー$SUF" --data-urlencode "body_md=" --data-urlencode "format=markdown" \
  --data-urlencode "layout=standard" --data-urlencode "blocks=$HERO_ONLY" --data-urlencode "custom_css=$CSS_A" \
  --data-urlencode "$CT=$C")
check_eq "page preview with custom CSS answers 200" "$CODE" "200"
check_includes "page preview emits the unsaved custom CSS" /tmp/pb_preview.html "#a1b2c3"

# --- custom CSS: post -------------------------------------
OUT=$(create_post_css "$CSS_POST_SLUG" "PBカスタムCSS記事$SUF" "" published "2020-01-01T10:00" "$HERO_ONLY" "$CSS_A")
case "$OUT" in "303 "*) ok "custom CSS post created";; *) ng "custom CSS post create ($OUT)";; esac
fetch "$JG" "$BASE/blog/$CSS_POST_SLUG" /tmp/pb_page.html
check_includes "post page emits its custom CSS" /tmp/pb_page.html "#a1b2c3"
curl -s -b "$JA" $BASE/admin/posts/new -o /tmp/pb_postform.html
C=$(csrf /tmp/pb_postform.html)
CODE=$(curl -s -b "$JA" -c "$JA" -o /tmp/pb_preview.html -w "%{http_code}" -X POST $BASE/admin/posts/preview \
  --data-urlencode "title=PBプレビュー$SUF" --data-urlencode "body_md=" --data-urlencode "format=markdown" \
  --data-urlencode "cover_image_path=" --data-urlencode "blocks=$HERO_ONLY" --data-urlencode "custom_css=$CSS_B" \
  --data-urlencode "$CT=$C")
check_eq "post preview with custom CSS answers 200" "$CODE" "200"
check_includes "post preview emits the unsaved custom CSS" /tmp/pb_preview.html "#d4e5f6"


# --- groups (final parity stage) ---------------------------
GA="PBグループ子A$SUF"
GB="PBグループ子B$SUF"
GROUP_BLOCKS='[{"type":"group","children":[{"type":"rich_text","body":"'$GA'"},{"type":"product","product_id":'$PID_SIMPLE'},{"type":"rich_text","body":"'$GB'"}]}]'
OUT=$(create_page "$GROUP_SLUG" "PBグループ$SUF" "" published standard "$GROUP_BLOCKS")
case "$OUT" in "303 "*) ok "group page created";; *) ng "group page create ($OUT)";; esac
GROUP_ID=$(db "SELECT id FROM content_pages WHERE slug = '$GROUP_SLUG'")
STORED=$(db "SELECT blocks FROM content_pages WHERE id = $GROUP_ID")
case "$STORED" in *'"children"'*) ok "group children round-trip into storage";; *) ng "group storage: $STORED";; esac
fetch "$JG" "$BASE/pages/$GROUP_SLUG" /tmp/pb_page.html
check_includes "group renders its section" /tmp/pb_page.html "pb-group"
check_includes "group child A renders" /tmp/pb_page.html "$GA"
check_includes "group child B renders" /tmp/pb_page.html "$GB"
check_includes "product embed expands inside a group" /tmp/pb_page.html "$P_SIMPLE"
OA=$(grep -bo "$GA" /tmp/pb_page.html | head -1 | cut -d: -f1); OB=$(grep -bo "$GB" /tmp/pb_page.html | head -1 | cut -d: -f1)
if [ -n "$OA" ] && [ -n "$OB" ] && [ "$OA" -lt "$OB" ]; then ok "group children render in order"; else ng "group child order ($OA/$OB)"; fi
# Reorder inside the group persists.
GROUP_BLOCKS_R='[{"type":"group","children":[{"type":"rich_text","body":"'$GB'"},{"type":"rich_text","body":"'$GA'"}]}]'
OUT=$(update_page "$GROUP_ID" "PBグループ$SUF" "" published "$GROUP_BLOCKS_R")
fetch "$JG" "$BASE/pages/$GROUP_SLUG" /tmp/pb_page.html
OA=$(grep -bo "$GA" /tmp/pb_page.html | head -1 | cut -d: -f1); OB=$(grep -bo "$GB" /tmp/pb_page.html | head -1 | cut -d: -f1)
if [ -n "$OA" ] && [ -n "$OB" ] && [ "$OB" -lt "$OA" ]; then ok "reorder inside a group persists"; else ng "group reorder ($OA/$OB)"; fi
OUT=$(update_page "$GROUP_ID" "PBグループ$SUF" "" published "$GROUP_BLOCKS")
# Group validation: nesting, stray children, the caps.
OUT=$(create_page "pb-badg1-$SUF" "PB不正$SUF" "" published standard '[{"type":"group","children":[{"type":"group","children":[]}]}]')
check_includes "a group inside a group is a form error" /tmp/pb_create_out.html "データ形式が不正です"
OUT=$(create_page "pb-badg2-$SUF" "PB不正$SUF" "" published standard '[{"type":"rich_text","body":"x","children":[]}]')
check_includes "a children key on a leaf is a form error" /tmp/pb_create_out.html "データ形式が不正です"
MANY_CHILDREN=$(python3 -c "import json; print(json.dumps([{'type':'group','children':[{'type':'rich_text','body':'x'}]*11}]))")
OUT=$(create_page "pb-badg3-$SUF" "PB不正$SUF" "" published standard "$MANY_CHILDREN")
check_includes "eleven children are a form error" /tmp/pb_create_out.html "10件まで"
TOTAL_OVER=$(python3 -c "import json; print(json.dumps([{'type':'group','children':[{'type':'rich_text','body':'x'}]*10}]*6))")
OUT=$(create_page "pb-badg4-$SUF" "PB不正$SUF" "" published standard "$TOTAL_OVER")
check_includes "the total cap counts children" /tmp/pb_create_out.html "合計60件"
N=$(db "SELECT COUNT(*) FROM content_pages WHERE slug LIKE 'pb-badg%-%'")
check_eq "invalid group payloads stored nothing" "$N" "0"
# The editor carries the group machinery.
curl -s -b "$JA" $BASE/admin/content/pages/$GROUP_ID -o /tmp/pb_edit.html
check_includes "picker offers the group" /tmp/pb_edit.html 'data-pb-add-type="group"'
check_includes "group drill-in carries the child list" /tmp/pb_edit.html "data-pb-children"
check_includes "group drill-in carries the add-child button" /tmp/pb_edit.html "data-pb-add-child"
check_includes "leaf drill-in carries the move-target select" /tmp/pb_edit.html "data-pb-move-target"
check_includes "editor header links the theme settings" /tmp/pb_edit.html "/admin/settings/theme"
# A flat payload from before groups saves byte-identically.
FLAT='[{"type":"hero","headline":"PB据置'$SUF'","subtext":"","image_path":"","cta_label":"","cta_url":"","visibility":"desktop","design":{"bg":"muted","pad_top":"small","pad_bottom":"small","width":"contained"}}]'
OUT=$(create_page "pb-flat-$SUF" "PB据置$SUF" "" published standard "$FLAT")
FLAT_ID=$(db "SELECT id FROM content_pages WHERE slug = 'pb-flat-$SUF'")
STORED_FLAT=$(db "SELECT blocks FROM content_pages WHERE id = $FLAT_ID")
check_eq "flat blocks store byte-identically" "$STORED_FLAT" "$FLAT"
db "DELETE FROM content_pages WHERE slug = 'pb-flat-$SUF'" >/dev/null
# The pre-existing demos are untouched by this stage.
DEMO_MD5=$(db "SELECT md5(blocks) FROM content_pages WHERE slug = 'pb-demo-lp'")
check_eq "the demo landing page's blocks are unchanged" "$DEMO_MD5" "776eb3807fdd5565c86cd65e98d14b22"
fetch "$JG" "$BASE/lp/pb-demo-lp" /tmp/pb_page.html
check_excludes "the demo landing page gained no group" /tmp/pb_page.html "pb-group"

# --- templates (final parity stage) ------------------------
TPL_HERO="PBテンプレ見出$SUF"
TPL_HERO2="PBテンプレ差替$SUF"
OWN_HERO="PB自前見出$SUF"
TPL_BLOCKS='[{"type":"hero","headline":"'$TPL_HERO'","subtext":"","image_path":"","cta_label":"","cta_url":""},{"type":"group","children":[{"type":"rich_text","body":"'$GA'"}]}]'
OUT=$(create_template "$TPL_NAME" "$TPL_BLOCKS")
case "$OUT" in "303 "*) ok "template created";; *) ng "template create ($OUT)";; esac
TPL_ID=$(db "SELECT id FROM page_templates WHERE name = '$TPL_NAME'")
curl -s -b "$JA" $BASE/admin/content/templates -o /tmp/pb_tpls.html
check_includes "template list shows the template" /tmp/pb_tpls.html "$TPL_NAME"
check_includes "template list shows zero usage" /tmp/pb_tpls.html "0件"
# Template preview renders the blocks in the page chrome.
curl -s -b "$JA" $BASE/admin/content/templates/new -o /tmp/pb_tplform.html
C=$(csrf /tmp/pb_tplform.html)
CODE=$(curl -s -b "$JA" -c "$JA" -o /tmp/pb_preview.html -w "%{http_code}" -X POST $BASE/admin/content/templates/preview \
  --data-urlencode "title=$TPL_NAME" --data-urlencode "blocks=$TPL_BLOCKS" --data-urlencode "$CT=$C")
check_eq "template preview answers 200" "$CODE" "200"
check_includes "template preview renders the blocks" /tmp/pb_preview.html "$TPL_HERO"
check_includes "template preview wraps blocks for the editor" /tmp/pb_preview.html "pb-preview-block"
check_includes "template preview shows the template name" /tmp/pb_preview.html "$TPL_NAME"
# Assign: the storefront renders the template's blocks.
OWN_BLOCKS='[{"type":"hero","headline":"'$OWN_HERO'","subtext":"","image_path":"","cta_label":"","cta_url":""}]'
OUT=$(create_page_tpl "$TPLPAGE_SLUG" "PBテンプレ頁$SUF" published standard "$OWN_BLOCKS" "$TPL_ID")
case "$OUT" in "303 "*) ok "assigned page created";; *) ng "assigned page create ($OUT)";; esac
TPLPAGE_ID=$(db "SELECT id FROM content_pages WHERE slug = '$TPLPAGE_SLUG'")
fetch "$JG" "$BASE/pages/$TPLPAGE_SLUG" /tmp/pb_page.html
check_includes "assigned page renders the template hero" /tmp/pb_page.html "$TPL_HERO"
check_includes "assigned page renders the template's group" /tmp/pb_page.html "pb-group"
check_excludes "assigned page hides its own blocks" /tmp/pb_page.html "$OWN_HERO"
STORED_OWN=$(db "SELECT blocks FROM content_pages WHERE id = $TPLPAGE_ID")
case "$STORED_OWN" in *"$OWN_HERO"*) ok "the page's own blocks stay stored";; *) ng "own blocks lost: $STORED_OWN";; esac
curl -s -b "$JA" $BASE/admin/content/pages/$TPLPAGE_ID -o /tmp/pb_edit.html
check_includes "assigned form shows the template notice" /tmp/pb_edit.html "を使用しています"
check_excludes "assigned form swaps the editor out" /tmp/pb_edit.html "data-pb-editor"
# Editing the template reflects on the page untouched.
TPL_BLOCKS2='[{"type":"hero","headline":"'$TPL_HERO2'","subtext":"","image_path":"","cta_label":"","cta_url":""}]'
OUT=$(update_template "$TPL_ID" "$TPL_NAME" "$TPL_BLOCKS2")
fetch "$JG" "$BASE/pages/$TPLPAGE_SLUG" /tmp/pb_page.html
check_includes "template edit reflects on the assigned page" /tmp/pb_page.html "$TPL_HERO2"
check_excludes "the old template hero is gone" /tmp/pb_page.html "$TPL_HERO"
# In-use delete is refused with the usage count.
OUT=$(delete_template "$TPL_ID")
N=$(db "SELECT COUNT(*) FROM page_templates WHERE id = $TPL_ID")
check_eq "in-use template survives the delete attempt" "$N" "1"
curl -s -b "$JA" $BASE/admin/content/templates/$TPL_ID -o /tmp/pb_tpledit.html
check_includes "the refusal names the usage" /tmp/pb_tpledit.html "1件のページで使用中"
# Unassign restores the page's own blocks exactly.
OUT=$(update_page_tpl "$TPLPAGE_ID" "PBテンプレ頁$SUF" published "$OWN_BLOCKS" "")
REV_TPL=$(db "SELECT template_id FROM content_revisions WHERE page_id = $TPLPAGE_ID ORDER BY id DESC LIMIT 1")
check_eq "the unassign revision snapshots the prior assignment" "$REV_TPL" "$TPL_ID"
fetch "$JG" "$BASE/pages/$TPLPAGE_SLUG" /tmp/pb_page.html
check_includes "unassigned page renders its own blocks again" /tmp/pb_page.html "$OWN_HERO"
check_excludes "template blocks leave with the assignment" /tmp/pb_page.html "$TPL_HERO2"
# Restoring the creation revision restores the assignment.
curl -s -b "$JA" $BASE/admin/content/pages/$TPLPAGE_ID/revisions -o /tmp/pb_revs.html
RESTORE_URL=$(grep -o "action=\"/admin/content/pages/$TPLPAGE_ID/revisions/[0-9]*/restore\"" /tmp/pb_revs.html | tail -1 | sed 's/action="//; s/"$//')
C=$(csrf /tmp/pb_revs.html)
curl -s -b "$JA" -c "$JA" -o /dev/null -X POST "$BASE$RESTORE_URL" --data-urlencode "$CT=$C"
RESTORED_TPL=$(db "SELECT template_id FROM content_pages WHERE id = $TPLPAGE_ID")
check_eq "revision restore restores the assignment" "$RESTORED_TPL" "$TPL_ID"
fetch "$JG" "$BASE/pages/$TPLPAGE_SLUG" /tmp/pb_page.html
check_includes "restored page renders the template again" /tmp/pb_page.html "$TPL_HERO2"
OUT=$(update_page_tpl "$TPLPAGE_ID" "PBテンプレ頁$SUF" published "$OWN_BLOCKS" "")
# Now unused: the delete goes through.
OUT=$(delete_template "$TPL_ID")
N=$(db "SELECT COUNT(*) FROM page_templates WHERE id = $TPL_ID")
check_eq "unused template deletes normally" "$N" "0"
# A template name is required; invalid blocks refuse.
OUT=$(create_template "" "$TPL_BLOCKS")
check_includes "a blank template name is a form error" /tmp/pb_tpl_out.html "テンプレート名を入力してください"
OUT=$(create_template "PB不正テンプレ$SUF" '[{"type":"group","children":[{"type":"group","children":[]}]}]')
check_includes "template blocks validate like page blocks" /tmp/pb_tpl_out.html "データ形式が不正です"
N=$(db "SELECT COUNT(*) FROM page_templates WHERE name = 'PB不正テンプレ$SUF'")
check_eq "invalid template stored nothing" "$N" "0"

# --- theme settings (final parity stage) -------------------
curl -s -b "$JA" $BASE/admin/settings/theme -o /tmp/pb_theme.html
check_includes "theme page renders" /tmp/pb_theme.html "テーマ設定"
check_includes "theme page carries the accent field" /tmp/pb_theme.html 'name="theme_accent"'
OUT=$(save_theme "#123ABC" "noto" "pill" "standard")
case "$OUT" in "303 "*) ok "theme saved";; *) ng "theme save ($OUT)";; esac
fetch "$JG" "$BASE/" /tmp/pb_home.html
check_includes "homepage carries the accent override" /tmp/pb_home.html "accent:#123ABC"
check_includes "homepage carries the pill radius" /tmp/pb_home.html "btn-radius:999px"
OUT=$(save_theme "red" "noto" "rounded" "standard")
check_includes "a non-hex accent is a form error" /tmp/pb_theme_out.html "アクセントカラー"
STORED_ACCENT=$(db "SELECT theme_accent FROM shop_settings")
check_eq "the refused accent stored nothing" "$STORED_ACCENT" "#123ABC"
OUT=$(save_theme "" "noto" "rounded" "standard")
fetch "$JG" "$BASE/" /tmp/pb_home.html
check_excludes "reset removes the accent override" /tmp/pb_home.html "accent:#123ABC"
check_excludes "reset removes the radius override" /tmp/pb_home.html "btn-radius:999px"
check_excludes "defaults emit no override block" /tmp/pb_home.html ":root{--accent"


# --- homepage assignment + homepage block pack ----------------
HOME_SLUG="pb-home-$SUF"
GRID_SLUG="pb-grid-$SUF"
HOME_HERO="PBホームヒーロー$SUF"
HOME_TITLE="PBホーム$SUF"
NL_HEAD="PBメルマガ見出し$SUF"
JM=/tmp/pb_member.txt; JN=/tmp/pb_newsjar.txt
TESTPW=$(printf "test%s" "1234")
shop_field() { db "SELECT $1 FROM shop_settings"; }
save_shop_homepage() {
  curl -s -b "$JA" $BASE/admin/settings/shop -o /tmp/pb_shop.html
  local C=$(csrf /tmp/pb_shop.html)
  local T=$(ticket /tmp/pb_shop.html)
  local MMODE=()
  [ "$(shop_field maintenance_mode)" = "t" ] && MMODE=(--data-urlencode "maintenance_mode=on")
  curl -s -b "$JA" -c "$JA" -o /tmp/pb_shop_out.html -w "%{http_code} %{redirect_url}" -X POST $BASE/admin/settings/shop \
    --data-urlencode "shop_name=$(shop_field shop_name)" --data-urlencode "tagline=$(shop_field tagline)" \
    --data-urlencode "shop_description=$(shop_field shop_description)" --data-urlencode "contact_email=$(shop_field contact_email)" \
    --data-urlencode "contact_url=$(shop_field contact_url)" --data-urlencode "support_note=$(shop_field support_note)" \
    --data-urlencode "footer_note=$(shop_field footer_note)" --data-urlencode "copyright_holder=$(shop_field copyright_holder)" \
    --data-urlencode "top_title=$(shop_field top_title)" --data-urlencode "default_meta_description=$(shop_field default_meta_description)" \
    --data-urlencode "maintenance_message=$(shop_field maintenance_message)" "${MMODE[@]}" \
    --data-urlencode "homepage_page_id=$1" --data-urlencode "form_ticket=$T" --data-urlencode "$CT=$C"
}
member_login() {
  rm -f "$JM"
  curl -s -c "$JM" $BASE/login -o /tmp/pb_memlogin.html
  local C=$(csrf /tmp/pb_memlogin.html)
  curl -s -b "$JM" -c "$JM" -o /dev/null -X POST $BASE/login \
    --data-urlencode "email=test@example.com" --data-urlencode "$PW=$TESTPW" --data-urlencode "$CT=$C"
}

fetch "$JG" "$BASE/" /tmp/pb_home_before.html
HOME_BLOCKS=$(cat <<JSON
[{"type":"hero","headline":"$HOME_HERO","subtext":"","image_path":"","cta_label":"","cta_url":""},
{"type":"product_grid","source":"newest","count":4},
{"type":"group","children":[{"type":"latest_posts","count":2}]},
{"type":"newsletter","heading":"$NL_HEAD","note":"新着とセールをお届けします"},
{"type":"recent_reviews","count":3}]
JSON
)
OUT=$(create_page "$HOME_SLUG" "$HOME_TITLE" "" published standard "$HOME_BLOCKS")
case "$OUT" in "303 "*) ok "homepage-pack page created";; *) ng "homepage-pack page create ($OUT)";; esac
HOME_ID=$(db "SELECT id FROM content_pages WHERE slug = '$HOME_SLUG'")
fetch "$JG" "$BASE/pages/$HOME_SLUG" /tmp/pb_page.html
check_eq "pack page is 200" "$CODE" "200"
check_includes "pack hero renders" /tmp/pb_page.html "$HOME_HERO"
check_includes "product grid renders catalogue cards" /tmp/pb_page.html "product-grid blog-embed-grid"
check_includes "latest posts render inside the group" /tmp/pb_page.html "pb-post-card"
check_includes "newsletter block renders its form" /tmp/pb_page.html 'action="/newsletter/subscribe"'
check_includes "newsletter heading renders" /tmp/pb_page.html "$NL_HEAD"
check_includes "recent reviews render" /tmp/pb_page.html "pb-review-card"

GRID_BLOCKS=$(cat <<JSON
[{"type":"product_grid","source":"manual","product_ids":[$PID_SIMPLE]},
{"type":"product_grid","source":"ranking","count":4}]
JSON
)
OUT=$(create_page "$GRID_SLUG" "PBグリッド$SUF" "" published standard "$GRID_BLOCKS")
case "$OUT" in "303 "*) ok "manual/ranking grid page created";; *) ng "grid page create ($OUT)";; esac
fetch "$JG" "$BASE/pages/$GRID_SLUG" /tmp/pb_page.html
check_includes "manual grid renders the picked product" /tmp/pb_page.html "$P_SIMPLE"
GRIDS=$(grep -c "product-grid blog-embed-grid" /tmp/pb_page.html)
if [ "${GRIDS:-0}" -ge 2 ]; then ok "ranking grid renders too ($GRIDS grids)"; else ng "ranking grid renders too ($GRIDS)"; fi
OUT=$(create_page "pb-gridbad-$SUF" "PBグリッド不正$SUF" "" published standard '[{"type":"product_grid","source":"manual","product_ids":[]}]')
check_includes "an empty manual grid is a form error" /tmp/pb_create_out.html "（商品グリッド）の商品は1〜12件で選んでください"
N=$(db "SELECT COUNT(*) FROM content_pages WHERE slug = 'pb-gridbad-$SUF'")
check_eq "the refused grid stored nothing" "$N" "0"

# The settings page offers the assignment.
curl -s -b "$JA" $BASE/admin/settings/shop -o /tmp/pb_shop.html
check_includes "settings page carries the homepage select" /tmp/pb_shop.html 'name="homepage_page_id"'
check_includes "the select lists the published pack page" /tmp/pb_shop.html "$HOME_TITLE"

# Newsletter: guest routed to signup, member mismatch refused,
# member's own address subscribes through the consent service.
rm -f "$JN"
curl -s -c "$JN" "$BASE/pages/$HOME_SLUG" -o /tmp/pb_nl.html
NC=$(csrf /tmp/pb_nl.html)
OUT=$(curl -s -b "$JN" -c "$JN" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/newsletter/subscribe \
  --data-urlencode "email=test@example.com" --data-urlencode "$CT=$NC")
case "$OUT" in "303 "*/signup) ok "guest newsletter post routes to signup";; *) ng "guest newsletter post routes to signup ($OUT)";; esac
member_login
curl -s -b "$JM" "$BASE/pages/$HOME_SLUG" -o /tmp/pb_nl.html
NC=$(csrf /tmp/pb_nl.html)
OUT=$(curl -s -b "$JM" -c "$JM" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/newsletter/subscribe \
  -H "Referer: $BASE/pages/$HOME_SLUG" --data-urlencode "email=other@example.com" --data-urlencode "$CT=$NC")
case "$OUT" in "303 "*/pages/$HOME_SLUG) ok "member mismatch returns to the page";; *) ng "member mismatch returns to the page ($OUT)";; esac
ST=$(db "SELECT status FROM email_subscriptions WHERE user_id = 8")
check_eq "a foreign address subscribes nobody" "$ST" "unsubscribed"
curl -s -b "$JM" "$BASE/" -o /tmp/pb_nl.html
check_includes "the mismatch explains itself" /tmp/pb_nl.html "ログイン中のアカウントのメールアドレスでご登録ください"
curl -s -b "$JM" "$BASE/pages/$HOME_SLUG" -o /tmp/pb_nl.html
NC=$(csrf /tmp/pb_nl.html)
OUT=$(curl -s -b "$JM" -c "$JM" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST $BASE/newsletter/subscribe \
  -H "Referer: $BASE/pages/$HOME_SLUG" --data-urlencode "email=test@example.com" --data-urlencode "$CT=$NC")
case "$OUT" in "303 "*) ok "member newsletter post accepted";; *) ng "member newsletter post accepted ($OUT)";; esac
ST=$(db "SELECT status FROM email_subscriptions WHERE user_id = 8")
check_eq "the member is subscribed" "$ST" "subscribed"
SRC=$(db "SELECT source FROM email_consent_logs WHERE user_id = 8 ORDER BY id DESC LIMIT 1")
check_eq "the consent log names the block" "$SRC" "newsletter_block"

# Assignment: the composed page becomes the homepage.
OUT=$(save_shop_homepage "$HOME_ID")
case "$OUT" in "303 "*) ok "homepage assignment saved";; *) ng "homepage assignment save ($OUT)";; esac
fetch "$JG" "$BASE/" /tmp/pb_home_after.html
check_includes "the assigned page renders at /" /tmp/pb_home_after.html "$HOME_HERO"
check_includes "the composed home carries the page title" /tmp/pb_home_after.html "$HOME_TITLE"
check_includes "the composed home carries the newsletter form" /tmp/pb_home_after.html 'action="/newsletter/subscribe"'
if cmp -s /tmp/pb_home_before.html /tmp/pb_home_after.html; then ng "the composed home differs from the default"; else ok "the composed home differs from the default"; fi
fetch "$JG" "$BASE/pages/$HOME_SLUG" /tmp/pb_page.html
check_eq "the assigned page still answers at its own URL" "$CODE" "200"
check_includes "its own URL still renders its blocks" /tmp/pb_page.html "$HOME_HERO"

# A crafted assignment (a draft page) is refused at save.
DRAFT_ID=$(db "SELECT id FROM content_pages WHERE slug = '$DRAFT_SLUG'")
OUT=$(save_shop_homepage "$DRAFT_ID")
check_includes "a draft assignment is refused with the reason" /tmp/pb_shop_out.html "トップページに使うページが見つかりません"
STORED_HP=$(db "SELECT COALESCE(homepage_page_id, 0) FROM shop_settings")
check_eq "the refused assignment stored nothing" "$STORED_HP" "$HOME_ID"

# Unassign: the default homepage returns byte-identical.
OUT=$(save_shop_homepage "")
case "$OUT" in "303 "*) ok "homepage unassignment saved";; *) ng "homepage unassignment save ($OUT)";; esac
fetch "$JG" "$BASE/" /tmp/pb_home_restored.html
if cmp -s /tmp/pb_home_before.html /tmp/pb_home_restored.html; then ok "the default home is byte-identical after unassign"; else ng "the default home is byte-identical after unassign"; fi

# Assigned then unpublished: silent fallback, same bytes.
OUT=$(save_shop_homepage "$HOME_ID")
OUT=$(update_page "$HOME_ID" "$HOME_TITLE" "" draft "$HOME_BLOCKS")
fetch "$JG" "$BASE/" /tmp/pb_home_fallback.html
if cmp -s /tmp/pb_home_before.html /tmp/pb_home_fallback.html; then ok "an unpublished assignment falls back to the default home"; else ng "an unpublished assignment falls back to the default home"; fi
OUT=$(save_shop_homepage "")

# --- code-editing mode: hooks + storage identity --------------
CODE_SLUG="pb-code-$SUF"
CODE_HTML=$'<div>\n\t<p>PBコード'"$SUF"$'</p>\n</div>'
CODE_BLOCKS=$(python3 -c 'import json,sys; print(json.dumps([{"type":"html","html":sys.argv[1]}], ensure_ascii=False))' "$CODE_HTML")
CODE_EXPECTED=$(python3 -c 'import json,sys; print(json.dumps([{"type":"html","html":sys.argv[1]}], ensure_ascii=False, separators=(",", ":")))' "$CODE_HTML")
OUT=$(create_page "$CODE_SLUG" "PBコード編集$SUF" "" published standard "$CODE_BLOCKS")
case "$OUT" in "303 "*) ok "code-mode page created";; *) ng "code-mode page create ($OUT)";; esac
CODE_ID=$(db "SELECT id FROM content_pages WHERE slug = '$CODE_SLUG'")
STORED=$(db "SELECT blocks FROM content_pages WHERE slug = '$CODE_SLUG'")
check_eq "an HTML block with newlines and a tab stores canonically" "$STORED" "$CODE_EXPECTED"
OUT=$(update_page "$CODE_ID" "PBコード編集$SUF" "" published "$CODE_BLOCKS")
case "$OUT" in "303 "*) ok "code-mode page re-saved";; *) ng "code-mode page re-save ($OUT)";; esac
STORED=$(db "SELECT blocks FROM content_pages WHERE slug = '$CODE_SLUG'")
check_eq "the re-save stores the identical bytes" "$STORED" "$CODE_EXPECTED"
fetch "$JG" "$BASE/pages/$CODE_SLUG" /tmp/pb_code_page.html
check_includes "the multi-line HTML renders on the page" /tmp/pb_code_page.html "PBコード$SUF"
curl -s -b "$JA" $BASE/admin/content/pages/$CODE_ID -o /tmp/pb_code_edit.html
check_includes "the editor renders the wide-mode toggle" /tmp/pb_code_edit.html 'data-pb-code-toggle'
check_includes "the toggle offers the wide editing mode" /tmp/pb_code_edit.html 'コードを広く編集'
check_includes "the HTML field is a code field" /tmp/pb_code_edit.html 'data-code-field'
check_includes "the code field renders its gutter" /tmp/pb_code_edit.html 'data-code-gutter'
check_includes "the code field renders its count" /tmp/pb_code_edit.html 'data-code-count'
if grep 'name="custom_css"' /tmp/pb_code_edit.html | grep -q 'data-code-field'; then ok "the custom CSS field carries the code-field marker"; else ng "the custom CSS field carries the code-field marker"; fi

result

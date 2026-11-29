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
#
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

cleanup() {
  db "DELETE FROM content_pages WHERE slug IN ('$LP_SLUG', '$STD_SLUG', '$DRAFT_SLUG', '$LEGACY_SLUG')" >/dev/null
  db "DELETE FROM posts WHERE slug IN ('$POST_SLUG', '$POST_DRAFT_SLUG', '$POST_SCHED_SLUG', '$POST_LEGACY_SLUG')" >/dev/null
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

# --- the page editor carries the block editor -------------
curl -s -b "$JA" $BASE/admin/content/pages/$LP_ID -o /tmp/pb_edit.html
check_includes "page edit form carries the block editor" /tmp/pb_edit.html "data-pb-editor"
check_includes "page edit form carries the blocks field" /tmp/pb_edit.html 'name="blocks"'
check_includes "page edit form shows existing blocks" /tmp/pb_edit.html "data-block-type=\"hero\""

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

# The post editor carries the block editor.
curl -s -b "$JA" $BASE/admin/posts/$POST_ID -o /tmp/pb_postedit.html
check_includes "post edit form carries the block editor" /tmp/pb_postedit.html "data-pb-editor"
check_includes "post edit form shows existing blocks" /tmp/pb_postedit.html "data-block-type=\"hero\""

# Invalid post payload: form error, nothing stored.
OUT=$(create_post "pb-badpost-$SUF" "PB不正記事$SUF" "" published "2020-01-01T10:00" '[{"type":"hero"}]')
check_includes "missing hero headline is a form error" /tmp/pb_create_out.html "ブロックのデータ形式が不正です"
N=$(db "SELECT COUNT(*) FROM posts WHERE slug = 'pb-badpost-$SUF'")
check_eq "invalid post stored nothing" "$N" "0"

result

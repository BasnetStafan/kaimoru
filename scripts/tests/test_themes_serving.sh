#!/bin/bash
# DB themes Phase 2: theme storage + serving + fallback.
# Seeds a theme by SQL (the phase has no admin UI yet),
# activates it on the settings row, and proves: per-slot
# override with the compiled fallback everywhere else,
# the §5.3 injection order, the §A.5 data block, asset
# content types + versioned caching, the no-enumeration
# 404s, fallback on a corrupted page row, and the
# delete-active -> SET NULL -> compiled default chain.
# Leaves the shop exactly as it found it: no active
# theme, no seeded rows.
BASE=http://127.0.0.1:3000
# Shared harness: ok/ng, csrf() and result() live in lib.sh (ST-6).
. "$(dirname "$0")/lib.sh"
db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
restart_app() {
  fuser -k 3000/tcp 2>/dev/null; sleep 2
  (cd "$(dirname "$0")/../.." && nohup ./run.sh > /tmp/themes_suite_restart.log 2>&1 &)
  for i in $(seq 1 30); do sleep 3; [ "$(curl -s -o /dev/null -w %{http_code} $BASE/)" = "200" ] && return 0; done
  return 1
}

echo "-- seed: one theme with only a product page, one draft theme"
docker exec -i agentic-db psql -U agentic -d agentic_commerce -q > /dev/null <<'SQL'
DELETE FROM themes WHERE name IN ('suite-seeded', 'suite-draft');
INSERT INTO themes (name, created_by, updated_by) VALUES ('suite-seeded', 1, 1);
INSERT INTO themes (name, created_by, updated_by) VALUES ('suite-draft', 1, 1);
INSERT INTO theme_files (theme_id, path, kind, body, content_hash, updated_by)
SELECT id, 'pages/product.html', 'page',
  '<!DOCTYPE html><html><head><meta charset="utf-8"><title>seeded</title></head><body><h1>SEEDED-THEME-PRODUCT</h1></body></html>',
  encode(sha256('seeded-product'::bytea), 'hex'), 1 FROM themes WHERE name = 'suite-seeded';
INSERT INTO theme_files (theme_id, path, kind, body, content_hash, updated_by)
SELECT id, 'assets/theme.css', 'css', '/* SEEDED-CSS */ body { margin: 0; }',
  encode(sha256('/* SEEDED-CSS */ body { margin: 0; }'::bytea), 'hex'), 1 FROM themes WHERE name = 'suite-seeded';
INSERT INTO theme_files (theme_id, path, kind, body, content_hash, updated_by)
SELECT id, 'assets/theme.js', 'js', 'window.__seededTheme = true;',
  encode(sha256('window.__seededTheme = true;'::bytea), 'hex'), 1 FROM themes WHERE name = 'suite-seeded';
INSERT INTO theme_files (theme_id, path, kind, body, content_hash, updated_by)
SELECT id, 'assets/draft.css', 'css', '/* DRAFT-CSS */',
  encode(sha256('/* DRAFT-CSS */'::bytea), 'hex'), 1 FROM themes WHERE name = 'suite-draft';
SQL
TID=$(db "SELECT id FROM themes WHERE name = 'suite-seeded'")
DID=$(db "SELECT id FROM themes WHERE name = 'suite-draft'")
[ -n "$TID" ] && [ -n "$DID" ] && ok "themes seeded ($TID, $DID)" || ng "themes seeded"
db "UPDATE shop_settings SET active_theme_id = $TID WHERE id = 1" > /dev/null
restart_app && ok "app restarted with the theme active" || ng "app restarted with the theme active"

echo "-- per-slot override + compiled fallback"
P=$(curl -s $BASE/products/5)
echo "$P" | grep -q "SEEDED-THEME-PRODUCT" && ok "product page is themed" || ng "product page is themed"
H=$(curl -s $BASE/)
echo "$H" | grep -q "SEEDED-THEME-PRODUCT" && ng "home stays compiled" || ok "home stays compiled"
C=$(curl -s $BASE/cart)
echo "$C" | grep -q "SEEDED-THEME-PRODUCT" && ng "cart stays compiled" || ok "cart stays compiled"
S=$(curl -s "$BASE/search?q=SQLx")
echo "$S" | grep -q "SEEDED-THEME-PRODUCT" && ng "search stays compiled" || ok "search stays compiled"

echo "-- injection: order, versioning, the data block"
HASH8=$(db "SELECT substring(content_hash from 1 for 8) FROM theme_files WHERE theme_id = $TID AND path = 'assets/theme.css'")
echo "$P" | grep -q "/theme-assets/$TID/assets/theme.css?v=$HASH8" && ok "css link carries the content hash" || ng "css link carries the content hash"
echo "$P" | grep -q "/theme-assets/$TID/settings.js" && ok "settings.js tag injected" || ng "settings.js tag injected"
echo "$P" | grep -q 'data-kaimoru-page-data' && ok "page data block embedded" || ng "page data block embedded"
echo "$P" | grep -q '"slot":"product"' && ok "data block names the product slot" || ng "data block names the product slot"
echo "$P" | grep -q '"name":"SQLx' && ok "data block carries the product DTO" || ng "data block carries the product DTO"
ORDER=$(echo "$P" | python3 -c "
import sys
html = sys.stdin.read()
a = html.find('data-kaimoru-page-data'); b = html.find('/static/sdk/kaimoru-theme-1.js'); c = html.find('assets/theme.js')
print('ok' if -1 < a < b < c else 'bad')")
[ "$ORDER" = "ok" ] && ok "body order: data block -> SDK -> theme js" || ng "body order: data block -> SDK -> theme js"
CC=$(curl -s -D - -o /dev/null $BASE/products/5 | grep -i "^cache-control" | tr -d '\r')
[ "$CC" = "cache-control: no-cache" ] && ok "themed page is no-cache" || ng "themed page is no-cache ($CC)"

echo "-- assets: types, caching, no enumeration"
R=$(curl -s -o /tmp/th_css.out -w "%{http_code} %{content_type}" $BASE/theme-assets/$TID/assets/theme.css)
[ "$R" = "200 text/css" ] && grep -q "SEEDED-CSS" /tmp/th_css.out && ok "css asset serves as text/css" || ng "css asset serves as text/css ($R)"
CC=$(curl -s -D - -o /dev/null "$BASE/theme-assets/$TID/assets/theme.css?v=$HASH8" | grep -i "^cache-control" | tr -d '\r')
[ "$CC" = "cache-control: public, max-age=31536000, immutable" ] && ok "versioned asset is immutable" || ng "versioned asset is immutable ($CC)"
CC=$(curl -s -D - -o /dev/null $BASE/theme-assets/$TID/assets/theme.css | grep -i "^cache-control" | tr -d '\r')
[ "$CC" = "cache-control: public, max-age=60" ] && ok "unversioned asset is max-age=60" || ng "unversioned asset is max-age=60 ($CC)"
SJ=$(curl -s $BASE/theme-assets/$TID/settings.js)
echo "$SJ" | grep -q "^window.KAIMORU_THEME_SETTINGS = " && ok "settings.js is generated" || ng "settings.js is generated"
R=$(curl -s -o /dev/null -w "%{http_code}" $BASE/theme-assets/$TID/pages/product.html)
[ "$R" = "404" ] && ok "an HTML file is not an asset" || ng "an HTML file is not an asset ($R)"
R=$(curl -s -o /dev/null -w "%{http_code}" $BASE/theme-assets/999999/assets/theme.css)
[ "$R" = "404" ] && ok "unknown theme asset is 404" || ng "unknown theme asset is 404 ($R)"
R=$(curl -s -o /dev/null -w "%{http_code}" $BASE/theme-assets/$DID/assets/draft.css)
[ "$R" = "404" ] && ok "a draft theme's asset is 404 (no enumeration)" || ng "a draft theme's asset is 404 (no enumeration) ($R)"
T=$(curl -s $BASE/api/v1/theme)
echo "$T" | grep -q "\"id\":$TID" && ok "the descriptor names the active theme" || ng "the descriptor names the active theme"

echo "-- a themed route for a missing product keeps the compiled 404"
R=$(curl -s -o /tmp/th_404.out -w "%{http_code}" $BASE/products/999999)
[ "$R" = "404" ] && ! grep -q "SEEDED-THEME-PRODUCT" /tmp/th_404.out && ok "missing product is the compiled 404" || ng "missing product is the compiled 404 ($R)"

echo "-- corrupted page row -> compiled fallback"
GOOD=$(db "SELECT body FROM theme_files WHERE theme_id = $TID AND path = 'pages/product.html'")
db "UPDATE theme_files SET body = 'garbage, no injection points' WHERE theme_id = $TID AND path = 'pages/product.html'" > /dev/null
P=$(curl -s $BASE/products/5)
echo "$P" | grep -q "SEEDED-THEME-PRODUCT" && ng "corrupted page falls back to compiled" || ok "corrupted page falls back to compiled"
db "UPDATE theme_files SET body = '$GOOD' WHERE theme_id = $TID AND path = 'pages/product.html'" > /dev/null

echo "-- deleting the active theme returns the compiled default"
db "DELETE FROM themes WHERE id = $TID" > /dev/null
PTR=$(db "SELECT coalesce(active_theme_id::text, 'NULL') FROM shop_settings WHERE id = 1")
[ "$PTR" = "NULL" ] && ok "the pointer cleared itself (ON DELETE SET NULL)" || ng "the pointer cleared itself (ON DELETE SET NULL)"
restart_app && ok "app restarted after the delete" || ng "app restarted after the delete"
P=$(curl -s $BASE/products/5)
echo "$P" | grep -q "SEEDED-THEME-PRODUCT" && ng "compiled product page is back" || ok "compiled product page is back"

echo "-- cleanup"
db "DELETE FROM themes WHERE id = $DID" > /dev/null
db "UPDATE shop_settings SET active_theme_id = NULL WHERE id = 1" > /dev/null
LEFT=$(db "SELECT count(*) FROM themes WHERE name IN ('suite-seeded', 'suite-draft')")
[ "$LEFT" = "0" ] && ok "seeded rows removed" || ng "seeded rows removed"
result

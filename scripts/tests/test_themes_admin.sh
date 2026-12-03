#!/bin/bash
# DB themes Phase 3: admin authoring. Drives the owner
# UI over HTTP like an operator: create, edit with
# revisions, validation refusals, preview (with the
# scoped header exception), activation reflected on the
# storefront, audit rows, delete-while-active refusal,
# restore, and the non-owner refusals (guard 403 + the
# hub library hidden). Cleans up after itself.
BASE=http://127.0.0.1:3000
# Shared harness: ok/ng, csrf() and result() live in lib.sh (ST-6).
. "$(dirname "$0")/lib.sh"
db() { docker exec agentic-db psql -U agentic -d agentic_commerce -q -t -A -c "$1"; }
PW=$(printf 'Pass%s' 'word1234')
JO=$(mktemp); JS=$(mktemp)
admin_login() { # jar email password
  curl -s -c "$1" $BASE/admin/login -o /tmp/th_login.html
  local C=$(csrf /tmp/th_login.html)
  curl -s -b "$1" -c "$1" -o /dev/null -X POST $BASE/admin/login \
    --data-urlencode "email=$2" --data-urlencode "password=$3" --data-urlencode "csrf_token=$C"
}
form() { # jar url extra-data... : POST with a fresh csrf scraped from a page on the jar
  local JAR=$1 URL=$2; shift 2
  curl -s -b "$JAR" -c "$JAR" $BASE/admin/themes -o /tmp/th_form.html
  local C=$(csrf /tmp/th_form.html)
  curl -s -b "$JAR" -c "$JAR" -o /dev/null -w "%{http_code} %{redirect_url}" -X POST "$URL" "$@" --data-urlencode "csrf_token=$C"
}

echo "-- setup: owner login, leftover cleanup"
db "DELETE FROM themes WHERE name LIKE 'suite-admin%'" > /dev/null
db "DELETE FROM admin_audit_logs WHERE admin_id IN (SELECT id FROM admins WHERE email = 'suite-staff@example.com')" > /dev/null
# The audit log is append-only, so a fixture admin who
# has logged in can never be deleted; the suite
# deactivates it at the end and reactivates it here.
db "UPDATE admins SET is_active = true WHERE email = 'suite-staff@example.com'" > /dev/null
admin_login $JO admin@example.com "$PW"
OUT=$(curl -s -b $JO -c $JO -o /tmp/th_list.html -w "%{http_code}" $BASE/admin/themes)
[ "$OUT" = "200" ] && grep -q "テーマライブラリ" /tmp/th_list.html && ok "owner opens the library" || ng "owner opens the library ($OUT)"
grep -q "theme_admin.js" /tmp/th_list.html && ok "theme_admin.js loads on the themes page" || ng "theme_admin.js loads on the themes page"

echo "-- create + edit + revisions"
OUT=$(form $JO $BASE/admin/themes --data-urlencode "name=suite-admin-theme")
TID=$(db "SELECT id FROM themes WHERE name = 'suite-admin-theme' ORDER BY id DESC LIMIT 1")
case "$OUT" in *"/admin/themes/$TID"*) ok "create redirects to the editor";; *) ng "create redirects to the editor ($OUT)";; esac
OUT=$(form $JO $BASE/admin/themes/$TID/files --data-urlencode "path=pages/home.html" --data-urlencode "body=<!DOCTYPE html><html><head><title>s</title></head><body><h1>SUITE-ADMIN-HOME</h1></body></html>")
REV=$(db "SELECT count(*) FROM theme_revisions WHERE theme_id = $TID")
[ "$REV" = "1" ] && ok "the first save snapshots a revision" || ng "the first save snapshots a revision ($REV)"
OUT=$(form $JO $BASE/admin/themes/$TID/files --data-urlencode "path=pages/home.html" --data-urlencode "body=<!DOCTYPE html><html><head><title>s</title></head><body><h1>SUITE-ADMIN-HOME-V2</h1></body></html>")
REV=$(db "SELECT count(*) FROM theme_revisions WHERE theme_id = $TID")
[ "$REV" = "2" ] && ok "the second save snapshots again" || ng "the second save snapshots again ($REV)"

echo "-- validation refusals"
curl -s -b $JO -c $JO $BASE/admin/themes/$TID -o /tmp/th_ed.html; C=$(csrf /tmp/th_ed.html)
curl -s -b $JO -c $JO -X POST $BASE/admin/themes/$TID/files -o /tmp/th_bad.html \
  --data-urlencode "path=pages/checkout.html" --data-urlencode "body=<html><head></head><body></body></html>" --data-urlencode "csrf_token=$C"
grep -q "pages/(home|search|product|cart).html" /tmp/th_bad.html && ok "a checkout page file is refused with the reason" || ng "a checkout page file is refused with the reason"
N=$(db "SELECT count(*) FROM theme_files WHERE theme_id = $TID AND path = 'pages/checkout.html'")
[ "$N" = "0" ] && ok "the refused file was not stored" || ng "the refused file was not stored"

echo "-- preview: draft page + the scoped header exception"
curl -s -b $JO -D /tmp/th_pv.hdr -o /tmp/th_pv.html $BASE/admin/themes/$TID/preview/home
grep -q "SUITE-ADMIN-HOME-V2" /tmp/th_pv.html && ok "preview serves the draft page" || ng "preview serves the draft page"
grep -qi "frame-ancestors 'self'" /tmp/th_pv.hdr && ok "preview CSP allows self framing" || ng "preview CSP allows self framing"
grep -qi "^x-frame-options" /tmp/th_pv.hdr && ng "preview has no X-Frame-Options" || ok "preview has no X-Frame-Options"
curl -s -D /tmp/th_sf.hdr -o /dev/null $BASE/
grep -qi "frame-ancestors 'none'" /tmp/th_sf.hdr && grep -qi "^x-frame-options: DENY" /tmp/th_sf.hdr && ok "storefront headers are unchanged" || ng "storefront headers are unchanged"
SJ=$(curl -s -b $JO $BASE/admin/themes/$TID/preview-assets/settings.js)
[ "$SJ" = "window.KAIMORU_THEME_SETTINGS = {};" ] && ok "preview settings.js carries the draft values" || ng "preview settings.js carries the draft values ($SJ)"

echo "-- activation: storefront, audit, delete refusal"
OUT=$(form $JO $BASE/admin/themes/$TID/activate)
PTR=$(db "SELECT coalesce(active_theme_id::text, 'NULL') FROM shop_settings WHERE id = 1")
[ "$PTR" = "$TID" ] && ok "activation sets the pointer" || ng "activation sets the pointer ($PTR)"
H=$(curl -s $BASE/)
echo "$H" | grep -q "SUITE-ADMIN-HOME-V2" && ok "the storefront serves the activated theme" || ng "the storefront serves the activated theme"
A=$(db "SELECT count(*) FROM admin_audit_logs WHERE action = 'theme.activate' AND target_type = 'theme' AND target_id = $TID")
[ "$A" -ge 1 ] && ok "activation is audit-logged" || ng "activation is audit-logged"
OUT=$(form $JO $BASE/admin/themes/$TID/delete)
N=$(db "SELECT count(*) FROM themes WHERE id = $TID")
[ "$N" = "1" ] && ok "deleting the active theme is refused" || ng "deleting the active theme is refused"
OUT=$(form $JO $BASE/admin/themes/$TID/deactivate)
PTR=$(db "SELECT coalesce(active_theme_id::text, 'NULL') FROM shop_settings WHERE id = 1")
[ "$PTR" = "NULL" ] && ok "deactivation clears the pointer" || ng "deactivation clears the pointer ($PTR)"
A=$(db "SELECT count(*) FROM admin_audit_logs WHERE action = 'theme.deactivate' AND target_type = 'theme'")
[ "$A" -ge 1 ] && ok "deactivation is audit-logged" || ng "deactivation is audit-logged"

echo "-- restore: back to the first revision"
RID=$(db "SELECT id FROM theme_revisions WHERE theme_id = $TID ORDER BY id ASC LIMIT 1 OFFSET 1")
OUT=$(form $JO $BASE/admin/themes/$TID/revisions/$RID/restore)
BODY=$(db "SELECT body FROM theme_files WHERE theme_id = $TID AND path = 'pages/home.html'")
echo "$BODY" | grep -q "SUITE-ADMIN-HOME</h1>" && ok "restore brings back the first body" || ng "restore brings back the first body"
A=$(db "SELECT count(*) FROM admin_audit_logs WHERE action = 'theme.restore' AND target_type = 'theme' AND target_id = $TID")
[ "$A" -ge 1 ] && ok "restore is audit-logged" || ng "restore is audit-logged"

echo "-- non-owner: guard 403, hub without the library"
STAFF_EXISTS=$(db "SELECT count(*) FROM admins WHERE email = 'suite-staff@example.com'")
if [ "$STAFF_EXISTS" = "0" ]; then
  curl -s -b $JO -c $JO $BASE/admin/admins/new -o /tmp/th_newadmin.html; C=$(csrf /tmp/th_newadmin.html)
  curl -s -b $JO -c $JO -o /dev/null -X POST $BASE/admin/admins \
    --data-urlencode "display_name=suite staff" --data-urlencode "email=suite-staff@example.com" \
    --data-urlencode "password=$PW" --data-urlencode "password_confirm=$PW" --data-urlencode "role=staff" --data-urlencode "perm_settings=1" \
    --data-urlencode "csrf_token=$C"
fi
admin_login $JS suite-staff@example.com "$PW"
OUT=$(curl -s -b $JS -o /dev/null -w "%{http_code}" $BASE/admin/themes)
[ "$OUT" = "403" ] && ok "a staff admin is refused the library" || ng "a staff admin is refused the library ($OUT)"
OUT=$(curl -s -b $JS -o /tmp/th_hub_staff.html -w "%{http_code}" $BASE/admin/settings/theme)
[ "$OUT" = "200" ] && ok "staff with the settings area opens the hub" || ng "staff with the settings area opens the hub ($OUT)"
grep -q "テーマライブラリ（オーナーのみ）" /tmp/th_hub_staff.html && ng "the hub hides the library from staff" || ok "the hub hides the library from staff"
curl -s -b $JO -o /tmp/th_hub_owner.html $BASE/admin/settings/theme
grep -q "テーマライブラリ（オーナーのみ）" /tmp/th_hub_owner.html && grep -q "公開中のテーマ" /tmp/th_hub_owner.html && ok "the owner hub shows the live card and the library" || ng "the owner hub shows the live card and the library"
grep -q "theme_admin.js" /tmp/th_hub_owner.html && ng "theme_admin.js stays off the hub" || ok "theme_admin.js stays off the hub"

echo "-- cleanup"
OUT=$(form $JO $BASE/admin/themes/$TID/delete)
# The audit log is append-only, so a fixture admin who
# has logged in can never be deleted; deactivate it
# instead (it can never sign in again).
db "UPDATE admins SET is_active = false WHERE email = 'suite-staff@example.com'" > /dev/null
db "UPDATE shop_settings SET active_theme_id = NULL WHERE id = 1" > /dev/null
LEFT=$(db "SELECT count(*) FROM themes WHERE name LIKE 'suite-admin%'")
[ "$LEFT" = "0" ] && ok "suite themes removed" || ng "suite themes removed"
rm -f $JO $JS
result

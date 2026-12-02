# Merchant Features Spec (MakeShop-inspired programme)

Status: built under Basnet's autonomous mandate of 2026-12-02.
Everything in this programme ships behaviour-preserving by
default: existing pages, prices, points math and order totals
are unchanged until an admin explicitly configures a feature.
All of it is uncommitted until Basnet's final review.

## Ground-truth audit (read before the feature sections)

The programme brief assumed several features did not exist.
A code audit on 2026-12-02 found the opposite for four of
them; those sections below record what already ships, how it
was verified, and the deliberate decision not to rebuild it:

- Feature 1 (wishlist) already ships as "favourites"
  (migration-era Slice B): `favorites` table,
  `favorite_service`, heart toggle on cards and the product
  buybox, `/mypage/favorites`, guest routing, and the
  hermetic suite `scripts/tests/test_favorites.sh`.
- Feature 2 (back-in-stock) already ships as
  `restock_service`: a sweep (not transition hooks) is the
  single place that finds pending subscriptions whose
  variant is back in stock, claims each row, checks stock at
  send time, mails once and marks it sent. The sweep design
  is strictly safer than watching stock transitions (no
  restock path can be missed, no double send), so it is
  kept as-is.
- Feature 3 (abandoned cart) already ships as
  `cart_reminder_service`, a standalone supervised worker —
  not a step-mail scenario. See section 3 for the divergence
  decision.
- Feature 8 (sale pricing) already ships in full: the
  columns have existed since the initial schema, the window
  resolution is centralised in `EFFECTIVE_PRICE_SQL` (used
  by catalogue, cart and placement revalidation), and the
  strike-through + %OFF badge rendering is on cards, quick
  add, the product page and blog embeds. See section 8.

Features 4, 6 and 9 are new builds. Feature 5 is an upgrade
of the existing same-category related rail. Feature 7 is an
extension of the shipped gift-options V1.

Calibration (2026-12-02): a full read of MakeShop's
official site (research note kept outside the repo) was
applied to this spec after the audit. Where MakeShop's
actual offering differs from the brief's framing, the
feature sections record the provenance and the conscious
deviation; the scope itself did not change.

## 1. Wishlist (favourites) — pre-existing, verified

- 1.1 Members only. Guests activating the heart are routed
  to login; the toggle is a member surface.
- 1.2 Storage is the `favorites` table (user, product,
  unique pair). The list view at `/mypage/favorites` shows
  image, name, price, stock state, add-to-cart and remove;
  products that stop being public drop off the view.
- 1.3 No programme change. Verified by re-running
  `test_favorites.sh` (see the programme report for counts).

## 2. Back-in-stock alerts — pre-existing, verified

- 2.1 Registration happens on the product page for an
  out-of-stock product/variant; the address is stored
  PII-encrypted (`restock` model), one active subscription
  per product/variant/address.
- 2.2 The sweep runs from `background_tasks.rs`, claims
  rows before sending (a crashed worker's claim goes stale
  after 15 minutes and is reclaimed), re-checks stock at
  send time, sends exactly one mail per subscription, and
  marks the row sent. A later restock does not re-mail a
  sent subscription.
- 2.3 Registration is rate-limited per IP (10/hour).
- 2.4 No programme change. Verified through the restock
  cases in `test_upgrade_features.sh`.
- 2.5 Calibration: MakeShop's alert fires synchronously at
  the moment stock is updated to 1 or more through any
  path (edit, CSV import, cancellation return). Ours
  fires on the sweep's next pass instead. The sweep still
  covers every stock-in path (it observes state, not
  events), so this is an accepted timing difference of at
  most one sweep interval, not a coverage gap.

## 3. Abandoned-cart mail — pre-existing, divergence noted

- 3.1 The brief asked for a third step-mail scenario
  (`cart_recovery`) inside the scenario machinery. The
  shipped design is a separate worker,
  `cart_reminder_service`, registered in
  `background_tasks.rs` under a pg advisory lock. It is
  NOT refactored into the scenario system: the worker is
  proven, consent-critical mail code, and moving it would
  risk a working path for a cosmetic gain. This is a
  deliberate, disclosed divergence from the brief.
- 3.2 Qualification (as shipped): a member cart — or a
  guest cart whose checkout email belongs to a member
  whose subscription is `subscribed` — untouched for
  `cart_reminder_delay_hours` (typed config, default 24),
  every line still purchasable and in stock, and no order
  placed after the cart's last touch. A member whose
  subscription row says `unsubscribed` is never reminded:
  opt-outs are absolute.
- 3.3 Once per cart episode: the cart's fingerprint
  (variant/quantity multiset) is recorded on send; the
  same state is never reminded twice. Changing the cart
  creates a new state that can be reminded once more
  after the delay.
- 3.4 The delay and interval are typed-config knobs
  (`config.toml`), the codebase's home for worker tuning,
  rather than shop_settings; the admin step-mail list
  therefore does not carry this row. Recorded as a known
  difference from the brief, accepted for this programme.
- 3.5 Provenance (calibration): abandoned-cart mail is
  NOT core MakeShop — it belongs to their paid CRM add-on
  (MakeRepeater); core MakeShop's only step mail is
  post-delivery follow-up. This capability is modelled on
  MakeRepeater, and it is built because Basnet asked for
  the capability, not because it is platform-standard.

## 4. Membership ranks — new build

Definitions reuse RFM exactly (docs/specs/RFM_SPEC.md):
counted orders are a member's orders with status other
than `cancelled`; lifetime counted spend is the sum over
counted orders of `GREATEST(total_yen - refunds, 0)`.

- 4.1 Tier catalogue is fixed in the model (the noshi
  catalogue pattern): `none` ランクなし, `bronze` ブロンズ,
  `silver` シルバー, `gold` ゴールド. A member's tier is
  derived from lifetime counted spend at read time; no
  rank is stored.
- 4.2 Thresholds are `shop_settings` columns (migration
  57): `rank_bronze_threshold_yen` (default 10,000),
  `rank_silver_threshold_yen` (default 50,000),
  `rank_gold_threshold_yen` (default 100,000). Save-time
  validation requires 0 < bronze < silver < gold.
- 4.3 Tier earn percents are nullable `shop_settings`
  columns (`rank_bronze_earn_percent` and peers), NULL by
  default. NULL means "the shop rate", mirroring the
  `products.points_earn_percent` precedent — so at
  defaults the earn resolution is identical to today, and
  it stays identical if the admin later changes only the
  shop rate.
- 4.4 Earn resolution at placement, per line:
  product override, else the member's tier percent when
  one is configured, else the shop rate. The tier is
  computed from lifetime counted spend BEFORE the current
  order (an order never lifts its own earn rate). The
  resolved percent is snapshotted onto
  `order_items.points_earn_percent` exactly as today, so
  later tier or threshold changes never rewrite placed
  orders. Guests earn nothing, as today.
- 4.5 Display: the mypage top shows the member's current
  rank, lifetime counted spend, and progress to the next
  tier (remaining yen plus a progress bar); the top tier
  shows no progress block. The admin customers list and
  the RFM page show the rank next to the existing R/F/M
  columns, derived from the same measures.
- 4.6 Admin configuration lives on the shop settings
  page as a 会員ランク section (thresholds; tier percents
  with blank = shop rate), under the settings pages'
  existing ticket + PRG discipline.
- 4.7 Ranks display regardless of the points programme
  switch (rank is a spend fact); tier percents naturally
  have no effect while the programme is off.
- 4.8 Deviation (calibration): MakeShop's rank system is
  a monthly batch (run on the 1st) that moves members up
  AND down by order amount/count over rolling windows,
  and rank-linked prices/point rates are a paid option
  there. Ours is deliberately different: lifetime-spend
  tiers evaluated in real time, never moving down, which
  is simpler to reason about and to explain to members;
  tier rates shipping inert (NULL = shop rate) mirrors
  their option gating — the benefit exists only once an
  operator configures it.
- 4.9 As built (2026-12-02): migration 57; model
  `models/member_rank.rs` (pure tier rules, 5 unit tests);
  `member_rank_repository::lifetime_counted_spend` reuses
  the RFM aggregate verbatim; placement resolves the tier
  percent BEFORE the order insert and snapshots it per
  line under the product override. One integration lesson
  worth recording: the settings save path diffs the row
  through `changed_fields` and skips the write when
  nothing changed, so EVERY new settings column must be
  added there too — the first ranks build flashed
  "saved" while writing nothing until this was extended.
  Suite `test_member_ranks.sh` 15/15 (boundaries, tier
  rate at placement, override precedence, default
  inertness, admin surfaces, settings restore).

## 5. Recommendations — upgrade of the related rail

- 5.1 The product page's related rail is fed by a chain:
  (1) also-bought — products co-occurring in the same
  non-cancelled orders as this product, ordered by the
  number of distinct shared orders, excluding self,
  public products only; (2) same-category products (the
  existing `find_related`); (3) newest public products.
  Sources fill the rail in that order, de-duplicated,
  capped at the existing RELATED_LIMIT.
- 5.2 At most one query per source, no N+1. A failure in
  the also-bought query degrades to the category path
  with an error log, matching `related()`'s existing
  never-fatal contract.
- 5.3 The rail renders the catalogue card partial, as
  today, and renders nothing when every source is empty.
- 5.4 The `product_grid` page-builder block does NOT gain
  a recommendations source: a block on an arbitrary page
  has no context product to recommend from, so the source
  would be meaningless there. The block's existing
  `ranking` source already covers the bestseller case.
  Skipped by design, per the brief's own condition.
- 5.5 Calibration: core MakeShop has NO behavioural
  recommendation engine — its standard is recently-viewed
  lists, manually curated related-product groups and
  rankings. The also-bought rail in 5.1 exceeds their
  standard and is kept as specced. Recently-viewed
  （チェック履歴） is deliberately NOT built in this
  programme; it joins only on Basnet's explicit word.
  (Superseded the same day: Basnet added it as Feature
  10 — see section 10.)
- 5.6 As built (2026-12-02): `find_also_bought` (one
  aggregate over order_items joined to non-cancelled
  orders, distinct-order count) + the existing
  `find_related` + `find_new_arrivals`, assembled by the
  codebase's tested `merge_section` in
  `product_service::related`. The rail heading changed
  from 同じカテゴリーの商品 to おすすめ商品 — with
  cross-category items in the rail the old heading would
  have been false. Suite `test_recommendations.sh` 7/7
  (precedence, cancelled-order exclusion, self-exclusion
  on both paths, heading). The renders-nothing case is
  unreachable on a populated catalogue (the newest source
  is never empty), so it stands on the template's
  existing `!related.is_empty()` guard, unchanged.

## 6. Google product feed — new build

- 6.1 `GET /feed/google.xml`, rendered per request like
  the sitemap and the blog RSS feed. Content-Type
  `application/xml; charset=utf-8`.
- 6.2 One `<item>` per public product: `g:id`, `title`,
  `description` (the product description as plain text,
  markup stripped, capped at FEED_DESCRIPTION_MAX_CHARS),
  `link` (the product page URL on the configured public
  base URL), `image_link` when the product has an image,
  `g:price` as the effective (sale-aware) tax-included
  price formatted `1234 JPY`, `g:availability` as
  `in_stock` / `out_of_stock` from the same stock state
  the storefront shows, `g:condition` = `new`, and
  `g:brand` from the product's brand, falling back to
  the shop name.
- 6.3 All values pass through the shared
  `util::xml::escape_xml`. Draft and non-public products
  never appear.
- 6.4 Calibration: MakeShop frames this as a
  Shopping-ads setting generated from product data, not
  a merchant-managed file. A generated XML feed is the
  standard mechanism underneath such settings, so 6.1
  stands unchanged.
- 6.5 As built (2026-12-02): `feed_service` +
  `product_repository::feed_products` (one catalogue
  query), mounted with the crawler documents (no
  session, maintenance-gated, one-hour cache header like
  the sitemap). Availability is the two-value vocabulary
  the brief fixed: the card badge's sold-out condition
  (tracked, no backorder, zero stock) maps to
  out_of_stock; preorder and backorderable products are
  purchasable, hence in_stock. Suite
  `test_google_feed.sh` 6/6, including a real XML parse
  of the document and a hostile-name escaping case.

## 7. Gift options — extension of gift V1

Gift V1 (migration 20261101000021) already ships: a noshi
select at checkout （なし/御祝/御中元/御歳暮/御礼/無地のし）,
a name inscription （名入れ， 20 chars) and a gift message
(100 chars), the free-text fields PII-encrypted at rest,
and the choices shown on the confirm page, the completion
page, the buyer's order detail and the admin order
detail. This feature adds the fee and the switch.

- 7.1 The shipped noshi catalogue is kept unchanged. The
  brief's shorter list （御祝/御供/その他） is not adopted:
  the catalogue codes are stored on existing orders, and
  replacing them would orphan that history.
- 7.2 New `shop_settings` knobs (migration 58):
  `gift_enabled` (boolean) and `gift_fee_yen` (bigint,
  default 0). The brief asked for the switch to default
  OFF, but gift V1 is a shipped, always-available
  feature; defaulting the switch off would remove it
  from checkout by default, breaking this programme's
  behaviour-preserving rule. The switch therefore
  defaults to TRUE (today's behaviour), and an admin may
  turn gift options off explicitly. Disclosed divergence,
  decided by the global rule outranking the brief.
- 7.3 Wrapping: orders gain `gift_wrapping` (boolean)
  and `gift_fee_yen` (bigint, the charged snapshot).
  The checkout delivery step shows a ラッピング
  (gift wrapping) checkbox only when gift options are
  enabled AND a fee is configured (fee > 0): while the
  fee is 0 there is no chargeable choice to offer, and
  checkout stays byte-identical to today. When
  `gift_enabled` is false the whole gift section is
  hidden and placement stores the V1 defaults.
- 7.4 Fee math follows the COD-fee pattern: when the
  buyer checks wrapping, `totals.gift_fee_yen` is the
  settings fee, read server-side at placement — a
  crafted POST can choose wrapping but can never name
  the amount. The fee is a tax-included charge at the
  standard rate, entering the tax breakdown exactly as
  the COD fee does (verified against the COD path in
  code), and it is added to the order total in the
  placement transaction.
- 7.5 Display: the totals breakdown gains a ギフト包装料
  row wherever the COD fee row appears (confirm page,
  buyer order detail, admin order detail, receipt) when
  the charged fee is positive.
- 7.6 Deviation (calibration): MakeShop collects noshi
  and similar choices through configurable free-text
  checkout fields and has NO structured gift-fee
  machinery; its substantive gift feature is
  multi-address split delivery, which is out of this
  programme's scope and is not built. Our structured
  catalogue + fee design stands as the more capable
  shape.

- 7.7 As built (2026-12-02): migration 58 adds
  `gift_enabled` (default TRUE — see 7.2) and
  `gift_fee_yen` (default 0) to shop_settings, and
  `gift_wrapping` / `gift_fee_yen` snapshot columns to
  orders. The knobs ride the shipping settings form (it
  already owns the COD fee). `FeeSettings.gift_fee_yen`
  is gated by the switch in `fee_settings()`, so every
  totals consumer sees 0 while gift is off. The fee
  follows the COD pattern end to end: `cart_service::
  totals` takes the carried choice and charges the
  settings fee only for a non-empty cart, the amount
  joins the standard-rate class base in `tax_breakdown`,
  placement re-reads the settings inside its flow (a
  crafted POST can pick wrapping but never name the
  amount), and the ギフト包装料 row renders wherever the
  COD row does (delivery, payment, confirm, receipt,
  admin order detail). The wrapping checkbox is offered
  only while a fee is configured; placement stores the
  choice only then, so fee-0 checkouts stay identical.
  While the switch is off, placement ignores carried
  gift fields and stores the validated-none defaults —
  the same programme-off precedent as points. Bug found
  by the feature's own suite: `ValidGift::default()` was
  the derived default (empty noshi code) and would have
  violated the orders CHECK; it is now a manual impl
  equal to validating an untouched form, pinned by a
  unit test. Suite: scripts/tests/test_gift_fee.sh 13/13;
  unit rows UT-452 (totals) and UT-453 (the default).

## 8. Sale pricing — pre-existing, verified

- 8.1 Columns `sale_price_yen`, `sale_starts_at`,
  `sale_ends_at` have existed on `products` since the
  initial schema; the admin product form edits them with
  validation (a sale price must be at least 1 yen and
  below the regular price).
- 8.2 The effective price is one shared definition,
  `EFFECTIVE_PRICE_SQL` in `repositories/mod.rs` (plus
  the matching `Product::sale_active` model rule): the
  sale price applies when it is set, valid, and the
  current time is inside the window. Catalogue, search,
  cart and order placement revalidation all read through
  it, so a stale cart revalidates to the effective price
  through the existing PriceChanged path, and points,
  totals, feeds and the MCP catalog follow automatically.
- 8.3 Display: cards, quick add, the product page and
  blog embeds show the strike-through regular price and
  a %OFF badge while a sale is active.
- 8.4 No programme change. Verified through the sale
  cases in `test_upgrade_features.sh` and the price
  revalidation coverage in the cart/checkout suites.

## 10. Recently-viewed products — new build

Build order note: this feature is built after section 8
and BEFORE section 9 — it adds a new HTML surface, and the
theme presets' visual proofs must cover it, so presets
stay last. Provenance (calibration): recently-viewed
（チェック履歴） is a core MakeShop standard feature; it was
added to the programme on Basnet's word on 2026-12-02
(the section 5.5 exclusion is superseded for this item
only — the also-bought design there is unchanged).

- 10.1 Session-based: no database table, no migration.
  Viewed product IDs live in the visitor's session (the
  existing session mechanism), most-recent-first,
  de-duplicated, capped at 12. No personal data is stored
  server-side; guests and members behave identically.
- 10.2 A view is recorded when a public product page is
  rendered — never for admin pages, previews, or MCP.
- 10.3 The チェック履歴 rail renders with the catalogue
  card partial in two places: the product page (excluding
  the product being viewed) and the cart page. Entries
  resolve at render time, batch-loaded, public products
  only — a product that goes non-public or is deleted
  drops off silently. The rail renders nothing when the
  history is empty or resolves to nothing.
- 10.4 The rail consumes the shared design tokens, so
  the theme presets (section 9) style it without
  feature-specific work.

- 10.5 As built (2026-12-02): the audit found an existing
  client-side implementation (localStorage snapshots
  rendered by recently-viewed.js on the home and product
  pages). It could never satisfy 10.3 — snapshot names and
  prices go stale and a non-public product cannot drop
  off — so the mechanism was replaced with the session
  design above and the script retired: `recently_viewed_
  service` keeps the id list in the session (key
  `recently_viewed`, cap 12 via the pure `push_viewed`),
  the product controller records on render (the detail
  reads are public-gated in the repository, so a product
  in hand is public by construction), and the rails
  resolve through `find_cards_by_ids` — the favourites
  page's loader — into the shared `product_cards` card
  builder. Two disclosed scope notes: the home page rail
  is RETAINED as a third render location (the client
  version showed it there; removing a shipped surface is
  a deletion, and 10.3 names the two required places,
  not an exclusive list), and the visible heading stays
  the shipped 最近見た商品 copy rather than the feature's
  チェック履歴 name. Suite: scripts/tests/test_recently_
  viewed.sh 10/10; unit rows UT-454..456 (push_viewed).

## 9. Theme presets — new build (tail of the programme)

- 9.1 `shop_settings.theme_preset` (migration 59) is a
  closed enum: `default`, `bold`, `minimal`, `soft`. A
  crafted POST naming any other value is refused with a
  field error, under the theme page's existing ticket
  discipline; saving invalidates the settings cache like
  every theme save.
- 9.2 Presets live entirely in the design-token/CSS
  layer. The storefront base layout's root element
  carries `data-theme-preset="<key>"` (never on admin
  pages), and `theme_override_css()` emits the preset's
  token overrides and preset-scoped rules first, then
  the four existing knobs (accent, font, button radius,
  content width) on top: preset = base look, knobs =
  fine-tuning, knobs win on conflict.
- 9.3 The `default` preset emits nothing and adds no
  rules: with every knob at default the storefront is
  byte-identical to today (proven by before/after
  screenshot hash comparison).
- 9.4 The three designed presets:
  - `bold` ボールド: a deep, saturated accent, larger
    display type on headings, denser product cards,
    stronger borders.
  - `minimal` ミニマル: monochrome tokens (near-black
    accent), square buttons, generous whitespace, no
    card shadows.
  - `soft` ソフト: a warm-tinted surface, a pastel
    accent, large radii, soft shadows.
  Each must read as a genuinely different design in
  screenshots; a preset that collapses into another is
  dropped and disclosed, not shipped as a pretend
  difference.
- 9.5 The admin theme page shows the preset picker
  (radio cards with a one-line description each) above
  the four knobs. The page-builder surfaces (blocks.css)
  consume the same tokens and are visually verified
  under every preset. MCP and feed surfaces are unthemed
  data and are untouched.
- 9.6 Provenance (calibration): MakeShop's templates are
  FULL code template sets (a dozen creator-mode
  templates with editable HTML/CSS/JS) — not CSS
  presets. Feature 9's preset scope is Basnet's choice,
  made with that trade-off in front of him; the preset
  mechanism above is what this programme builds.

- 9.7 As built (2026-12-02): migration 59 adds
  `theme_preset` (default `default`) to shop_settings.
  The preset lives in `ThemeSettings` beside the knobs;
  `theme_preset_css()` returns a constant stylesheet per
  key — token overrides plus rules scoped to
  `[data-theme-preset="..."]`, the attribute both
  storefront layouts now carry on their root element
  (value via the closed-set `theme_preset_key()`, so a
  stored junk value reads as `default`). `override_css()`
  emits the preset first and the knob variables after
  it, so knobs win where they overlap (unit-pinned).
  The default preset emits nothing: homepage, product
  and cart screenshots at `default` are md5-identical
  to pre-feature baselines. All three designed presets
  verified visually distinct (bold: saturated red,
  2px card borders, dense grid, larger type; minimal:
  monochrome, square radii, no shadows, wide gaps;
  soft: warm paper, rose accent, pill buttons, large
  radii, soft shadows) across homepage, product page,
  cart and a blocks-built blog post, desktop and mobile;
  blocks.css consumes the same tokens (19 var() uses),
  so pb-* surfaces follow the preset. One reach note:
  the landing layout carries the attribute but, like
  the knobs before it, does not emit the override style
  block — pre-existing behaviour, unchanged. Suite:
  scripts/tests/test_theme_presets.sh 14/14 (TP-07 pins the legacy form post: a theme post carrying no preset field keeps the stored preset — found by the full-suite sweep via test_page_builder); unit rows
  UT-457..460.

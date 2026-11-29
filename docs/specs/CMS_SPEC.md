# CMS blog module — specification

Extends the existing pages CMS (`content_pages`, CMS spec
C-2) with the one content shape it does not have: dated,
authored articles. A blog post is not a page — it carries a
publication instant, an author, an excerpt, a cover image
and a category — so posts get their own tables, built on the
pages machinery's patterns: Markdown or sanitised-HTML
bodies, snapshot-before-save revisions, audited writes.

Status: APPROVED 2026-11-28 — the owner took every
recommendation in section 7 (D1 blog + scheduling + RSS,
D2 own post categories and no tags, D3 no comments, D4
optional cover image). Built the same day.

## 1. Data model (migration 20261101000049)

- `post_categories`: id, name, slug UNIQUE, created_at,
  updated_at (+ the `set_updated_at` trigger every operator
  table carries).
- `posts`: id, slug UNIQUE, title, body_md, format
  (`markdown` / `html`), excerpt, meta_description,
  cover_image_path (nullable), category_id (nullable,
  references post_categories ON DELETE SET NULL),
  author_admin_id (references admins), status (`draft` /
  `published`), published_at (nullable), created_at,
  updated_at (+ trigger).
- `post_revisions`: the content_revisions shape plus the
  excerpt column; post_id references posts ON DELETE
  CASCADE. A save snapshots the state it replaces; the
  newest 50 per post are kept.

## 2. Liveness — one definition

A post is **live** iff `status = 'published'` AND
`published_at IS NOT NULL` AND `published_at <= now()`.
The rule is defined once (the post model) and every
storefront query — index, post page, category archive,
feed, sitemap — uses the same predicate, so the surfaces
can never disagree about what is public.

Derived admin states: 下書き (draft), 予約中 (published with
a future — or missing — published_at), 公開中 (live).
Scheduling is a future published_at; there is no worker
and no third status. Publishing with an empty published_at
stamps it with the save instant.

## 3. Admin

Guarded by the content area (AREA_CONTENT), listed in the
sidebar's コンテンツ group beside the pages entries.

- `/admin/posts`: list with a state filter and pagination;
  title, category, state, published_at, updated, author and
  last editor columns.
- `/admin/posts/new`, `/admin/posts/{id}`: the editor —
  title, slug (creation only, immutable after), category
  select, excerpt, body with the pages editor's format
  choice, meta description, cover image upload (the product
  image machinery; clearable), status, published_at as a
  JST `datetime-local`.
- Preview renders the unsaved post through the storefront
  post template, admin session only, `no-store` — the pages
  preview discipline.
- Revisions list + restore, mirroring content pages: the
  restore snapshots the state it replaces, so it is itself
  undoable. Restore never touches status, category, cover
  or published_at — a snapshot holds words, not scheduling.
- Delete: any post may be deleted (posts are all
  operator-made); the form confirms natively, revisions
  cascade. Audit: post.create / post.update / post.delete /
  post.restore.
- `/admin/post-categories`: plain CRUD (name + slug).
  Deleting a category leaves its posts uncategorised via
  the foreign key's SET NULL. Audit: post_category.create /
  .update / .delete.

Validation mirrors the pages service: slug 3–60 of
lowercase ASCII / digits / hyphens (plus `category` and
`feed.xml` reserved — the blog's own subroutes), title
required (80), body 50,000, meta 160, the shared link
allowlist refused at save naming the link, HTML bodies
sanitised before storage.

## 4. Storefront

- `GET /blog`: live posts, published_at descending,
  paginated; cards show the cover image when set, the JST
  date, the category link, the title and the excerpt —
  the stored excerpt, or one derived from the body text
  (markup stripped, whitespace collapsed, truncated) when
  the excerpt is empty.
- `GET /blog/{slug}`: the post — title, date, author
  display name, category link, body rendered exactly as
  content pages render, meta description with the fallback
  chain post → excerpt → shop default. Draft, scheduled
  and unknown slugs answer the same styled 404.
- `GET /blog/category/{slug}`: the same index filtered to
  one category; an unknown category 404s.
- `GET /blog/feed.xml`: RSS 2.0 with the latest 20 live
  posts (title, absolute link, guid, RFC 822 pubDate,
  excerpt-or-derived description), mounted with the
  crawler documents — no session, no CSRF — under the
  maintenance gate.

## 5. Sitemap

`/blog`, every live post (lastmod = updated_at) and every
category page holding at least one live post join the
sitemap's entries.

## 6. Out of scope

Comments (D3), post tags (D2), a media library, a block
page builder, multi-author bylines beyond the creating
admin. The cover image reuses the product upload path —
no new image pipeline.

## 7. Decisions

- D1: blog + scheduled publishing + RSS in one build.
- D2: post categories are their own small table (a post
  about shipping is not a product category); no post tags.
- D3: no comments — moderation burden, and reviews already
  cover product-scoped voices.
- D4: optional cover image via the existing upload
  machinery.

## 8. Shoppable embeds (added 2026-11-28)

A post body may carry shortcodes that the app expands into
live catalogue cards at render time:

- `[[product:<id>]]` — one product card: image, the
  catalog card's badge chain, name, its tax-inclusive
  price line (sale strike-through, （税込）, the tax-class
  note), and a purchase control that mirrors the catalog
  card's purchasability exactly. A simple purchasable
  product gets the add-to-cart form (htmx POST to the
  existing `/cart/items`, quantity 1); a multi-variant
  product links to its detail page instead （詳細を見る） —
  an embed never chooses a combination for the customer;
  a sold-out product shows the disabled 売り切れ button.
- `[[category:<id>]]` — a showcase: the category name
  linking to the storefront category page, a grid of that
  category's public products (the same set the category
  page lists — the name-snapshot predicate — in catalog
  order, capped at 8) with the same per-product cards,
  and a 商品一覧を見る link to the full category page.

Semantics and invariants:

- Blog posts only. Standard content pages never expand
  shortcodes; landing pages — the one content-page type
  built to sell — do (see §9).
- Both body formats: the token is plain text, so it works
  in Markdown and HTML posts alike. Expansion happens on
  the rendered HTML, after Markdown rendering / the
  stored (already sanitised) HTML — authors still cannot
  write markup through a token, and the sanitizer story
  is unchanged.
- Grammar: `[[`, `product` or `category`, `:`, one or
  more ASCII digits, `]]`. Anything else (empty digits,
  letters, spaces, an overflowing number) is not a token
  and stays literal text.
- A well-formed token naming a missing, deleted or
  non-public product — or a missing/inactive category, or
  a category with no public products — renders NOTHING:
  the token disappears with no placeholder and no error,
  so a page never leaks that a draft exists.
- Duplicate embeds each render; several distinct products
  in one post each get their own working add control.
- Rendering is two-phase, which is what keeps it CSRF-
  and cache-safe. `render_body` rewrites tokens into
  inert placeholder comments BEFORE the HTML enters the
  render cache, so the cache holds no product data (a
  price or stock change never waits on a post edit) and
  no form. Per request, `expand_embeds` loads every
  referenced product and category in one batched query
  per kind (no N+1) and splices in the server-rendered
  cards. The cards' forms carry no token — like every
  storefront form, they rely on the CSRF middleware
  injecting the requesting session's token on the way
  out — so the same cached body serves every session
  correctly.
- Text surfaces never see tokens: excerpts (stored and
  derived) strip well-formed shortcodes, so cards and the
  RSS feed stay token-free; the feed describes the post,
  it does not sell from it.
- The admin preview is the real render: embeds in the
  unsaved body expand exactly as the published page will
  show them.
- A catalogue read failure degrades to the article
  without its cards (placeholders stripped, error
  logged), never to an error page.

Deliberate non-features:

- No "add the whole category to the cart" button:
  one-click bundle adds are a dark pattern, and stock
  edge cases (some lines capped, some sold out) would
  make the outcome unpredictable. Adds stay per product.
- No admin picker: the post form documents both
  shortcodes with examples; IDs come from the product
  and category lists.

## 9. Page types and landing pages (added 2026-11-28)

The owner's reshape of the CMS admin: blog posts, landing
pages and standard pages are **types of page** in one
admin area, not three features. Storage stays per type —
a post's fields (category, excerpt, cover, feed) and a
page's fields (menu placement, system kinds) barely
overlap — but the operator meets one concept: pages,
with types.

### The three types

- **ブログ記事 (blog post)** — the `posts` table of §1–5:
  dated, categorised, in the blog index and the feed.
  Edited at `/admin/posts`.
- **通常ページ (standard page)** — `content_pages` with
  `layout = 'standard'`: the system pages at their
  historic routes and custom pages under `/pages/{slug}`,
  in the full site chrome. Edited at
  `/admin/content/pages`.
- **ランディングページ (landing page)** — `content_pages`
  with `layout = 'landing'`: a campaign page at
  `/lp/{slug}` in a dedicated minimal-chrome layout.

### The hub

`/admin/content` is the pages hub: the three types with
their counts, a type tab bar (ブログ記事 /
ランディングページ / 通常ページ） that rides on each
type's list, and type-first creation — the create action
asks the type first and opens that type's editor (the
post form; the page form with the landing preset; the
page form standard). The sidebar's コンテンツ group has
one ページ entry for the hub; ブログカテゴリ and
メニュー設定 keep their own entries. Every pre-existing
list URL keeps working: the content list takes a
`layout` filter (`?layout=landing` / `?layout=standard`;
anything else lists everything, the pre-hub behaviour).

### Landing page rules

- **Data**: migration 20261101000051 adds
  `layout TEXT NOT NULL DEFAULT 'standard'` (CHECK in
  `standard` / `landing`) and
  `in_sitemap BOOLEAN NOT NULL DEFAULT TRUE` to
  `content_pages`. Existing rows become standard pages
  with unchanged sitemap behaviour.
- **Type is fixed at creation.** The editor carries the
  type as a hidden field (so create and preview know it)
  and shows it as a read-only badge; the update path
  never writes the layout column, so no save — crafted
  or honest — can move a page between the `/pages/` and
  `/lp/` namespaces. Converting a page's type is a copy:
  create a page of the new type with the same words and
  retire the old one.
- **Slugs are unique per layout** (the migration swaps
  the slug UNIQUE constraint for UNIQUE (slug, layout)):
  `/pages/{slug}` and `/lp/{slug}` are different
  namespaces, so a standard page and a landing page may
  share one slug string and each serves on its own
  route. The reserved-slug list applies to both types.
- **Storefront**: `GET /lp/{slug}` serves a published
  landing page only. Draft, unknown and standard-layout
  slugs answer the identical styled 404 (no oracle), and
  a landing slug under `/pages/` 404s the same way. The
  minimal chrome is the shop logo (home), the cart link,
  and a legal footer （特定商取引法 / プライバシーポリシー /
  利用規約 + copyright) — no category nav, no search box,
  no global menu. Meta description comes from the page's
  own field, falling back to the shop default.
- **Embeds**: landing bodies expand the §8 shortcodes
  through the blog's exact machinery — cached body,
  token marking, per-request `expand_embeds` — so a
  landing page sells with the same cards and the same
  CSRF posture as a post. Standard content pages still
  never expand: their tokens stay literal text. The
  admin preview of a landing page renders in the landing
  layout with embeds expanded, like the blog preview.
- **Sitemap**: a custom content page is listed only when
  published AND `in_sitemap` is on (system pages keep
  their fixed sitemap entries, as before). Standard pages ride
  the default (on — unchanged behaviour); a new landing
  page starts OFF and its operator opts in on the edit
  form, because campaign pages are usually ad-landing
  surfaces that should not compete with the catalogue in
  search results. Landing entries are listed under
  `/lp/{slug}`.
- **Menus**: the menu editor takes free-text label + URL
  rows and offers no page choices, so there is nothing
  to filter — a landing page can only enter a menu if an
  operator deliberately types its URL, which is their
  explicit choice, not the editor offering it.

Verification: `scripts/tests/test_landing_pages.sh`
(57 checks: hub + type-first creation, the LP's minimal
chrome, embed add-to-cart, draft/no-oracle 404s, the
shared-slug namespaces, standard pages' literal
shortcodes, the sitemap opt-in, the tab filters, the
menu editor) with the blog suite (61) and MCP suite
(26) as regressions.

## 10. Page builder (added 2026-11-29)

Approved by the owner 2026-11-29 with all recommendations,
then expanded the same day: the builder serves blog posts
as well as pages (D1), and an HTML block was added by the
owner's explicit direction (D5 reversed — see below).

- **Opt-in per item.** `content_pages` and `posts` carry a
  `blocks` column (migration 52; `TEXT NOT NULL DEFAULT
  '[]'` — the codebase stores its JSON payloads as TEXT,
  and the canonical form is the re-serialisation of the
  validated list). When the list is non-empty the blocks
  render and the body does not; when it is empty the body
  renders exactly as before this section existed.
  Revisions snapshot blocks with the words
  (`content_revisions.blocks`, `post_revisions.blocks`),
  and a restore restores them.
- **Block types (10).** `hero` (headline, subtext,
  uploaded image, CTA label+URL), `rich_text` (Markdown,
  the body pipeline), `image` (uploaded image, caption,
  alt, optional link), `image_text` (two columns, image
  side selectable, Markdown text), `product` and
  `category` (the §8 embed expansion itself — the same
  batch load, the same cards, the same add-to-cart and
  CSRF behaviour), `cta` (banner text + button), `faq`
  (question/Markdown-answer pairs, a native
  details/summary accordion), `spacer` (`space` or
  `divider`), and `html` (below).
- **The HTML block (owner's decision, D5 reversed).**
  The `html` block's content is stored and rendered
  exactly as written — NOT sanitised. That control is
  the point of the block, and the owner directed it
  knowingly: the editor field is labelled in Japanese as
  raw HTML rendered as-is, with a warning that it can
  break the page layout. The block sits behind the same
  AREA_CONTENT permission as the rest of the CMS; no new
  permission was added. Server-side validation still
  applies to it: the HTML field is size-capped (20,000
  characters) and the block counts toward the per-item
  cap. Under the site's current CSP
  (`script-src 'self'`, `img-src 'self' data:`,
  `default-src 'self'`), an HTML block's markup and
  inline styles work, but inline `<script>` and event
  handlers do not run, external images and stylesheets
  do not load, and only same-origin iframes load. The
  CSP was checked and deliberately NOT loosened.
- **Rendering.** Server-side, one template partial per
  block type under
  `resources/templates/storefront/parts/blocks/`, shared
  by the standard layout, the landing minimal chrome,
  the blog post page and both admin previews. Product
  and category blocks emit the §8 shortcode placeholders
  and expand through the blog's batched expansion — no
  per-block queries. The blog render cache keeps its
  (post id, updated_at) keying: the cached marked form
  now may be a block render, and every save bumps
  `updated_at`, so an edit can never be served stale.
- **Editor.** One shared component (server-built
  fieldsets + one partial + one admin.js module) on both
  the page form and the post form: add via a type
  picker, remove, up/down reorder, per-type fields,
  product/category pickers as the searchable combobox.
  The list round-trips as JSON in the form's hidden
  `blocks` field; the server parses and validates it
  whole — an unknown type, a missing required field or
  a bad URL is the one `blocks` form error, never a
  panic, never a silent drop.
- **Hidden blocks.** Any block may carry
  `"hidden": true` in its JSON (absent means visible;
  the canonical storage form writes no key for a visible
  block, so lists stored before the flag existed keep
  their exact shape). A hidden block stays in the stored
  list, in revisions and in the editor — where its card
  is dimmed and badged 非表示 — and is skipped by every
  public render (storefront pages, the blog, the render
  cache) and by excerpt/RSS derivation: its words are
  not public, so they never reach a text surface.
  Validation accepts the flag on every type and passes
  it through normalisation unchanged.
- **Visual editor (added 2026-11-29, the owner's
  Shopify-style direction — the flat block model above
  is unchanged).** The shared editor is a two-pane
  workspace on both forms: the block list and settings
  on the left, a live preview on the right (stacked
  below on narrow windows). The preview is fed with the
  UNSAVED form state: the editor script posts the form's
  current values (debounced) to the form's existing
  preview endpoint — the same AREA_CONTENT guard, the
  same CSRF discipline, nothing persisted — and shows
  the answer in an iframe via `srcdoc`, so the site's
  CSP is untouched (`frame-ancestors 'none'` and
  `X-Frame-Options: DENY` keep their full force on every
  real page; a srcdoc document has no response of its
  own to frame). Preview rendering wraps every block in
  an element carrying its list index and shows hidden
  blocks dimmed with a 非表示 badge; the wrappers and
  their styles exist only in preview output — the
  storefront render never emits them. Clicking a block
  on either side selects it on both (the srcdoc document
  shares the admin page's origin, so the editor script
  wires the wrappers directly). An invalid payload
  answers the preview with an inline error note, never
  a 500 and never the body in place of the blocks.
  Reorder is drag-and-drop by a handle (vanilla HTML5
  drag events, no new dependency) with the up/down
  buttons kept as the fallback; each block also carries
  a duplicate button and the hidden toggle. The add
  picker is a grid of type cards — Japanese name plus a
  one-line description per type, the HTML card carrying
  its as-is warning in its description.
- **Shopify-style rail (refinement, added 2026-11-29).**
  The editor's left pane is a rail in the theme editor's
  shape (~300–340px). Its default view is a list of
  compact rows — one per block: a drag handle, the type
  name, a one-line content hint (the block's own words —
  the hero's headline, the FAQ's pair count, the picked
  product's name), the 非表示 badge when hidden, and a
  drill-in affordance. Clicking a row (or a block in the
  preview) drills in: the rail shows that one block's
  settings — a back header with the type name, all its
  fields, then its actions (move up/down, duplicate,
  hide/show, delete). Adding goes through a ブロックを
  追加 button at the list's foot, which opens the type
  picker inside the rail and lands in the new block's
  drill-in. View switching is show/hide over the same
  server-rendered fieldsets — nothing is re-rendered, so
  an edit cannot be lost by switching views, and the
  data path (the hidden `blocks` JSON, the preview
  endpoint, validation) is unchanged. The preview pane
  carries a slim toolbar with a desktop/mobile toggle:
  mobile constrains the preview frame to a ~390px phone
  width, centred on a subtle backdrop — an editor-side
  width only; the preview content and endpoints are the
  same. Hovering a block in the preview outlines it.
- **Validation limits (server-side).** At most 30 blocks
  per item; at most 20 FAQ pairs per FAQ block; headline
  120 chars; subtext/CTA text 300; rich-text and
  image-text bodies 20,000; HTML 20,000; caption,
  question and alt 200; FAQ answer 1,000; button labels
  40. Block images must be existing upload paths
  (`/static/images/uploads/…`) — no external image URLs.
  Link and CTA URLs use the bodies' destination
  allowlist (relative paths, http(s), mailto).
- **Excerpts and RSS.** A builder post with no stored
  excerpt derives one from its blocks' plain text —
  hero words, rich-text and image-text Markdown, FAQ
  pairs, CTA and caption words, in block order, through
  the existing excerpt truncation. The HTML block
  contributes nothing (its markup is not text), and
  neither do product, category or spacer blocks. A
  builder post with no text-bearing block derives no
  excerpt: the feed and cards fall back exactly as they
  do for an empty body. Raw block JSON and block-type
  names never appear in an excerpt.

- **Block stylesheet.** The block types' styles live
  in their own static file (resources/static/css/
  blocks.css) — one shared file for every
  builder-rendered page — linked only by responses
  that render blocks: the content-page, landing-page
  and blog-post views carry the decision, set from
  whether the item renders its block list (the admin
  previews set it the same way, from the preview
  resolver), and their templates emit the link from
  the head block. Pages and posts without blocks
  never load it. There is no block JavaScript file:
  no block type needs client JS (the FAQ is native
  details/summary; product blocks ride the existing
  htmx/app.js).

- **Editor closeness pack (added 2026-11-29).** Five
  additions bring the editor close to the theme
  editor's functionality; nested blocks, reusable
  templates and global theme settings stay out of
  scope by decision.
  - **Undo/redo.** The editor keeps a history of
    whole-list snapshots (the hidden field's JSON),
    capped at 50: structural actions (add, remove,
    duplicate, reorder, visibility/design changes) push
    at once, typing pushes after ~800ms idle. Undo
    rebuilds the fieldsets from the snapshot through
    the same templates the add flow clones (comboboxes
    and repeating-item editors re-wired), then
    re-serialises — a restored state is exactly what
    the form would submit, and save still validates
    server-side, so undo can never resurrect an invalid
    list. Header buttons plus Ctrl+Z / Ctrl+Shift+Z /
    Ctrl+Y inside the workspace; scope is the block
    list only, not the form's title/slug fields.
  - **Per-block design settings.** Every block may
    carry a `design` object: `bg` (`none` | `muted` |
    `accent` — the site's own section tints), `pad_top`
    / `pad_bottom` (`none` | `small` | `medium` |
    `large` — a fixed scale), `width` (`contained` |
    `full`). All serde-defaulted and omitted when
    all-default, so an untouched block's stored JSON is
    byte-identical to before. The drill-in carries a
    デザイン group with the four selects. Rendering
    wraps the block in a `pb-design` element carrying
    the preset classes (the block stylesheet maps them;
    full width breaks the content container with the
    100vw technique); an all-default block renders bare,
    so existing pages' HTML is unchanged. Unknown enum
    values fail at parse — one form error, as with any
    invalid payload.
  - **Device-specific visibility.** The `hidden`
    boolean is a `visibility` field: `all` (default) |
    `none` | `desktop` (PCのみ) | `mobile` (モバイル
    のみ). Back-compat is mandatory: stored `hidden:
    true` parses as `none` (migrated on read in
    `parse_blocks`) and the `hidden` key is never
    written again. `none` is skipped entirely;
    `desktop`/`mobile` render wrapped with a
    `pb-vis-*` class the block stylesheet hides past
    the site's 640px breakpoint. The drill-in's 表示
    control is a four-way select; the rail badge shows
    非表示 / PCのみ / モバイルのみ. The preview marks
    blocks that mismatch the current preview device
    dimmed with a badge — preview-only marking; the
    storefront never carries it.
  - **Four more block types (14 total).** `slideshow`
    （スライドショー): 2–6 uploaded images, a CSS
    scroll-snap carousel (no JS, no autoplay), an
    optional caption per slide. `featured_product`
    （おすすめ商品）: one product at feature size —
    medium image, name, price, description (the
    product's own `description` when it carries one,
    else the block's optional manual text), and the
    product embed's exact purchasability outcomes.
    `columns` （カラム): 2–4 repeating items (title,
    Markdown text, optional image, optional link),
    edited with the FAQ pairs' repeating pattern — the
    multicolumn shape without nested blocks.
    `category_list` （カテゴリ一覧）: 1–8 picked
    categories (duplicates refused) as cards — name
    plus a representative image (the category's first
    public product's thumbnail) when one exists, else
    name-only — linking to the category page. The two
    catalogue-backed types emit index markers the
    render expands through the same batch loaders as
    the blog embeds (no N+1); missing or non-public
    targets render nothing. All four honour design
    settings and visibility.
  - **Editor header + full-screen mode.** The
    workspace gains a slim header: the item context
    (the form's heading plus its title, kept in sync
    with the title field), undo/redo, the device
    toggle (moved here from the preview toolbar — one
    instance), a 全画面 toggle and a 保存 button that
    submits the same form under the same in-flight
    disabling. Full-screen is an editor-side overlay
    class filling the viewport; exiting (button or
    Esc) loses nothing, and the rest of the form stays
    outside the workspace.
  - **Per-item custom CSS.** Both forms carry a
    カスタムCSS field (`custom_css` column on
    `content_pages` and `posts`, migration 53),
    snapshotted in both revision tables and restored
    on revision restore, exactly like blocks. It
    applies to that page/post only, is stored as
    written (trusted operator input behind
    AREA_CONTENT, like the HTML block) with one cap —
    20,000 chars, over is a form error — and one
    render-time rule: any `</style` sequence is
    neutralised (the `<\/style` escape) so the CSS
    can never break out of its `<style>` element; no
    other sanitisation. Emission is exhaustive and
    exclusive: when non-empty, exactly the standard
    page, the landing page, the blog post page and
    both admin previews emit one `<style>` element in
    the head; empty emits nothing, and no other page
    ever emits an item's CSS. The CSP is unchanged
    (`style-src 'self' 'unsafe-inline'` already permits
    the inline element and blocks external references
    from it). There is no global/site-wide CSS editor.
  - **Groups — nested blocks, one level (final parity
    stage).** A fifteenth block type, `group`
    （グループ）, is a container whose only content is
    child blocks: any of the other fourteen types,
    never another group (containers never nest). The
    children live in an optional `children` array on
    the group variant only; any other variant carrying
    a `children` key is refused at parse as the one
    blocks form error, fail-closed like every other
    shape violation. Caps: at most 10 children per
    group, at most 30 top-level blocks (unchanged),
    and at most 60 blocks in total counting children.
    Children carry their own design settings and
    visibility exactly like top-level blocks. Rendering
    recurses through the same partials and expansion
    pipeline — catalogue markers inside a group carry
    index paths (`0.0`, `1.2`) and expand through the
    same batch loaders (no N+1, no per-child queries)
    — and the group's own design wraps the whole
    group. Excerpt/RSS text derivation recurses into
    children in order; revisions and undo snapshots
    are the same whole-list JSON, so nesting snapshots
    and restores with everything else. The editor's
    rail shows a group's children as indented rows
    under it (the group row's hint is its child count);
    navigation is list → group → child with a back
    button at each level (a child's back returns to
    its group's drill-in). Drag-and-drop reorders
    within one level only; moving a leaf between
    levels is an explicit 移動先 select in its drill-in
    （トップレベル / each group). Preview wrappers
    address children by index path, and a preview
    click on a child drills the rail to that child
    through its group. Flat lists from before groups
    load and store byte-identically.
  - **Reusable templates (pages only).** A
    `page_templates` table (migration 54) holds named
    block lists edited with the same shared visual
    editor under the content hub
    (`/admin/content/templates`, AREA_CONTENT); the
    template preview renders the blocks in the
    standard page chrome under the template's name.
    Templates have no draft state of their own. The
    content-page form's テンプレート select assigns one
    (`content_pages.template_id`, nullable): while
    assigned, the storefront renders the TEMPLATE's
    blocks as a live reference — editing the template
    changes every assigned page — while the page's own
    blocks stay stored, unused, and its editor section
    is replaced by a notice with テンプレートを編集 /
    テンプレートを解除 actions (unassigning is an
    ordinary save that restores the page's own blocks
    exactly). Page revisions snapshot `template_id`
    alongside blocks and custom CSS; restore restores
    all three. Deleting a template that pages still
    use is refused with the usage count; unused
    templates delete normally. Blog posts never carry
    templates. The MCP pages resource and the sitemap
    serve body/slug data and are unaffected — only the
    rendered page resolves through a template.
  - **Theme settings.** Four knobs on the
    `shop_settings` row (migration 55), edited on
    their own テーマ設定 page under the settings area
    (AREA_SETTINGS, the shop settings pages' ticket
    discipline), and linked from the Pages hub and
    the block-editor header: `theme_accent` (a
    `#RRGGBB` colour, validated strictly, empty =
    default), `theme_font` (`noto` / `serif` /
    `rounded` — curated system font stacks only, no
    webfont downloads), `theme_button_radius`
    (`square` / `rounded` / `pill` → 0 / 10 / 999 px)
    and `theme_content_width` (`narrow` / `standard`
    / `wide` → 960 / 1200 / 1360 px). When any knob
    leaves its default, the storefront base layout
    emits ONE `<style>` element in the head overriding
    the design-token variables (`--accent` and its
    derived tints via `color-mix`, `--font-body`,
    `--btn-radius`, `--wrap`); the emitted CSS is
    built only from the validated values and the
    closed enum mappings, never from raw input. At
    defaults nothing is emitted and the storefront
    looks exactly as before. Admin pages are never
    themed. The CSP is unchanged.
  - **Editor chrome (Polaris restyle).** Only the
    block-editor workspace is restyled toward
    Shopify's editor: a light-grey stage (#f6f6f7)
    behind the preview, a white rail with hairline
    borders, compact 13px UI text inside the
    workspace, a segmented device toggle and quiet
    grey buttons in the editor header. The rest of
    the admin keeps its existing design language,
    and every editor behaviour and selector is
    unchanged.

### Homepage assignment and the homepage block pack (added 2026-11-29)

The owner's correction of the same day: templates and
blocks are not a pages-only concern — a composed page
can BE the homepage. Built as an assignment, not a new
page kind:

- **Assignment.** Migration 56 adds
  `shop_settings.homepage_page_id` (`BIGINT NULL`,
  `ON DELETE SET NULL`). The general shop-settings page
  (AREA_SETTINGS) carries a トップページに使うページ
  select listing published standard-layout pages plus
  「デフォルト（従来のトップページ）」. The save validates
  in two halves: the value's shape in the synchronous
  validator, and — before the write — that the named
  page exists, is published and is standard-layout
  (anything else is a field error and stores nothing, so
  a crafted submit naming a draft or a landing page is
  refused at the door). The field follows the page's
  signature rule: a form that does not carry it keeps
  the stored assignment.
- **Resolution at `/`.** When the assignment names a
  published standard page, `/` renders that page's
  effective blocks (template-aware, the same resolution
  as `/pages/{slug}`) inside the standard storefront
  chrome, with the page's title and meta description
  (the shop default when the page has none) and its
  per-item custom CSS. Every other state — no
  assignment, a draft, a deleted row, a landing page, a
  failed read — renders the default homepage exactly as
  before: the fallback is silent and total, because the
  top page must never break over a settings value. The
  assigned page keeps answering at its own `/pages/`
  URL. Settings reads ride the existing ~60-second
  shop-settings cache; admin saves invalidate it at
  once, and the page resolution itself is a per-request
  read, so unpublishing takes effect immediately.
- **Four homepage-grade blocks (19 types in total).**
  All four honour design settings, device visibility,
  group nesting and the editor's picker/rail/hints, and
  all catalogue data flows through the expansion
  pipeline's batch discipline (markers in the marked
  render, resolved after):
  - `product_grid` 商品グリッド — a source select:
    `newest` (newest public products), `ranking` (best
    sellers first — the catalogue's own ranking query),
    or `manual` (1–12 hand-picked products via the
    searchable combobox rows; empty or duplicated picks
    are form errors). Automatic modes take a count of
    4/8/12 and keep any stored picks untouched, so
    switching sources loses nothing. Cards are the
    catalogue's own embed cards — price, stock and
    add-to-cart identical by construction. One batch
    load serves every manual grid on the page; each
    automatic feed costs one query per (source, count).
  - `latest_posts` 新着記事 — the newest live posts
    (2/3/4), one feed read at the largest requested
    count, sliced per block; cover thumbnail, date,
    title and excerpt, linking to `/blog/{slug}`;
    renders nothing while no post is live.
  - `newsletter` メルマガ登録 — a heading, a note and
    the signup form. There is deliberately NO parallel
    subscription path: mail subscriptions are member
    consent records, so the form posts to
    `POST /newsletter/subscribe`, which records consent
    through the same subscription service as the signup
    checkbox and MyPage (source `newsletter_block`)
    when a signed-in member submits their OWN account
    address. A member submitting a different address is
    refused with an explanation (consent must come from
    the address's owner); a guest is routed to signup,
    which collects the same consent. No guest
    subscription store exists or was added.
  - `recent_reviews` 最新レビュー — the newest publicly
    displayable reviews (3/4/6): the storefront's
    visibility rule (`hidden_at IS NULL`) on public
    products, one read sliced per block; product name,
    star rating, a 120-character excerpt and the date,
    linking to the product. Every stored review is
    post-delivery by construction (the write path
    requires a delivered order), so no delivery filter
    applies at read. Renders nothing when none exist.

### Code-editing mode for the HTML block (added 2026-11-29)

The `html` block's field is a code field, and the
per-item custom CSS fields share the treatment. No
library was adopted — plain CSS/JS only, and the CSP
is untouched:

- **Code fields.** A textarea marked `data-code-field`
  (with `data-code-max` naming its server cap) renders
  in a monospace stack with a synced line-number
  gutter (display-only; the textarea's value stays the
  single source of truth and the gutter never enters
  serialization), a live character count against the
  cap (code points, matching the server's
  `chars().count()`; a warning style over the cap —
  the server still refuses oversize on save), and Tab
  handling: Tab inserts two spaces at the caret or
  indents every selected line, Shift+Tab outdents,
  intercepted ONLY inside code fields (Escape blurs
  the field first, so focus is never trapped). The
  gutter is an absolutely-positioned overlay so its
  content can never stretch the field taller than the
  textarea; the script keeps its scroll offset equal
  to the textarea's.
- **Wide mode.** The HTML block's drill-in carries a
  コードを広く編集 toggle. It switches the editor
  workspace to a single column (preview pane hidden,
  the code field ~60vh tall) for that one block;
  the same toggle （戻す） restores the two-pane
  layout. It is layout state only — serialization,
  the debounced live preview, undo history and the
  unsaved-changes guard run exactly as before — and
  it exits whenever the drill-in selection changes.
  It works for an HTML block inside a group and in
  the template editor, and composes with full-screen
  mode.
- **Custom CSS fields.** The page and post forms'
  カスタムCSS textareas carry the same code-field
  marker: monospace, Tab handling and the count
  against their 20,000-character cap. No wide mode
  there — they live outside the editor workspace.

Verification: `scripts/tests/test_page_builder.sh` with
`test_landing_pages.sh`, `test_cms_blog.sh` and
`test_mcp.sh` as regressions.

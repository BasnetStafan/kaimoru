-- Page builder (CMS_SPEC §10): content pages and blog
-- posts gain a structured block list beside the free-form
-- body. The builder is opt-in per item: an item whose
-- `blocks` is the empty list renders its body exactly as
-- before, and an item with blocks renders the blocks
-- instead of the body.
--
-- The column is TEXT holding a JSON array, not JSONB:
-- the value is only ever read and written whole (never
-- queried into), and the app's sqlx build carries no JSON
-- feature — the string is parsed and validated in Rust at
-- save time (see `app/src/models/page_block.rs`), so the
-- stored text is canonical builder JSON by construction.
-- Revisions snapshot the same column, so a restore brings
-- the blocks back with the words.
--
-- A backup was taken and restore-proven before this
-- migration was written
-- (~/backups/agentic-commerce/agentic_commerce-20261129-174307.sql).

ALTER TABLE content_pages
    ADD COLUMN blocks TEXT NOT NULL DEFAULT '[]';

ALTER TABLE content_revisions
    ADD COLUMN blocks TEXT NOT NULL DEFAULT '[]';

ALTER TABLE posts
    ADD COLUMN blocks TEXT NOT NULL DEFAULT '[]';

ALTER TABLE post_revisions
    ADD COLUMN blocks TEXT NOT NULL DEFAULT '[]';

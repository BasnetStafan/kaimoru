-- Per-item custom CSS (CMS_SPEC §10): a content page or
-- blog post may carry its own stylesheet text, emitted as
-- one <style> element in that item's head only. Trusted
-- operator input behind the content permission, like the
-- HTML block: stored as written, size-capped in the admin
-- service, and breakout-neutralised at render (see
-- `app/src/util/custom_css.rs`). Revisions snapshot the
-- column with the words, so a restore brings the CSS back.
--
-- A backup was taken and restore-proven before this
-- migration was written
-- (~/backups/agentic-commerce/agentic_commerce-20261129-200516.sql).

ALTER TABLE content_pages
    ADD COLUMN custom_css TEXT NOT NULL DEFAULT '';

ALTER TABLE content_revisions
    ADD COLUMN custom_css TEXT NOT NULL DEFAULT '';

ALTER TABLE posts
    ADD COLUMN custom_css TEXT NOT NULL DEFAULT '';

ALTER TABLE post_revisions
    ADD COLUMN custom_css TEXT NOT NULL DEFAULT '';

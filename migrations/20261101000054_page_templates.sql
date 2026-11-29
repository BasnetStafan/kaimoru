-- Reusable page templates (CMS_SPEC §10): an operator-built
-- block list that any number of content pages can reference.
-- Assignment is a LIVE reference — the storefront renders the
-- template's blocks for an assigned page, so editing the
-- template changes every assigned page at once (Shopify's
-- template semantics). The page's own blocks stay stored and
-- return when the template is unassigned. Page revisions
-- snapshot the assignment with the words, so a restore
-- brings back the template the page used then.
--
-- A backup was taken and restore-proven before this
-- migration was written
-- (~/backups/agentic-commerce/agentic_commerce-20261129-210425.sql).

CREATE TABLE page_templates (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name       TEXT NOT NULL,
    blocks     TEXT NOT NULL DEFAULT '[]',
    created_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE content_pages
    ADD COLUMN template_id BIGINT NULL REFERENCES page_templates(id);

ALTER TABLE content_revisions
    ADD COLUMN template_id BIGINT NULL;

-- Homepage assignment (CMS_SPEC §10): the shop_settings row
-- may name one content page as the storefront homepage.
-- NULL means the built-in default homepage. The reference
-- is ON DELETE SET NULL: deleting the page can never leave
-- the storefront pointing at a row that is gone (the read
-- path also falls back silently — see the home controller).
--
-- A backup was taken and restore-proven before this
-- migration was written
-- (~/backups/agentic-commerce/agentic_commerce-20261129-222541.sql).

ALTER TABLE shop_settings
    ADD COLUMN homepage_page_id BIGINT NULL
    REFERENCES content_pages(id) ON DELETE SET NULL;

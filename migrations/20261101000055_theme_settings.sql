-- Theme settings (CMS_SPEC §10): four storefront appearance
-- knobs on the single shop_settings row — accent colour,
-- font stack, button radius and content width. Empty/default
-- values mean "the built-in look": the storefront emits no
-- override at all while every knob is at its default. Values
-- are validated in the admin service (the accent is a strict
-- #RRGGBB, the rest are closed enums), so the emitted
-- override style can only ever contain validated tokens.
--
-- A backup was taken and restore-proven before this
-- migration was written
-- (~/backups/agentic-commerce/agentic_commerce-20261129-210425.sql).

ALTER TABLE shop_settings
    ADD COLUMN theme_accent TEXT NOT NULL DEFAULT '';

ALTER TABLE shop_settings
    ADD COLUMN theme_font TEXT NOT NULL DEFAULT 'noto';

ALTER TABLE shop_settings
    ADD COLUMN theme_button_radius TEXT NOT NULL DEFAULT 'rounded';

ALTER TABLE shop_settings
    ADD COLUMN theme_content_width TEXT NOT NULL DEFAULT 'standard';

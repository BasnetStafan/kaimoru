-- Theme base colours: the paper, ink and surface knobs
-- beside the accent (the polish programme's rebrand
-- surface). Each is a `#RRGGBB` hex the storefront's
-- matching token takes, validated in the admin service
-- with the accent's own rule; empty — the default — keeps
-- the built-in colour, so existing rows and a fresh
-- install render exactly as before.
--
-- A backup was taken and restore-proven before this
-- migration was written.
ALTER TABLE shop_settings
    ADD COLUMN theme_paper TEXT NOT NULL DEFAULT '',
    ADD COLUMN theme_ink TEXT NOT NULL DEFAULT '',
    ADD COLUMN theme_surface TEXT NOT NULL DEFAULT '';

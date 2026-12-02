-- Merchant features F9 (docs/specs/MERCHANT_FEATURES_SPEC.md
-- section 9): the selected theme preset. A closed key set
-- (default/bold/minimal/soft) enforced in the admin
-- service; the column is a plain text key like the other
-- theme knobs, and 'default' — the built-in look — is the
-- default, so existing rows and a fresh install render
-- exactly as before.
ALTER TABLE shop_settings
    ADD COLUMN theme_preset TEXT NOT NULL DEFAULT 'default';

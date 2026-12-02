-- Membership ranks (MERCHANT_FEATURES_SPEC section 4): the
-- tier thresholds and the optional per-tier point earn
-- percents on the settings row. Thresholds are lifetime
-- counted spend in integer yen (the RFM definitions). The
-- earn percent columns are nullable: NULL means the shop
-- rate applies, mirroring products.points_earn_percent,
-- so the shipped defaults leave earn resolution unchanged.
--
-- A backup was taken and restore-proven before this
-- migration was written
-- (~/backups/agentic-commerce/agentic_commerce-20261202-114644.sql).

ALTER TABLE shop_settings
    ADD COLUMN rank_bronze_threshold_yen BIGINT NOT NULL DEFAULT 10000,
    ADD COLUMN rank_silver_threshold_yen BIGINT NOT NULL DEFAULT 50000,
    ADD COLUMN rank_gold_threshold_yen BIGINT NOT NULL DEFAULT 100000,
    ADD COLUMN rank_bronze_earn_percent INT,
    ADD COLUMN rank_silver_earn_percent INT,
    ADD COLUMN rank_gold_earn_percent INT;

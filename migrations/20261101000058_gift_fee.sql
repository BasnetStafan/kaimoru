-- Merchant features, Feature 7 (docs/specs/MERCHANT_FEATURES_SPEC.md
-- section 7): the gift options switch and fee, extending
-- gift V1 (migration 20261101000021). gift_enabled defaults
-- TRUE so the shipped always-available gift section keeps
-- today's behaviour until an operator turns it off; the
-- fee defaults to 0 (no charge) until configured.
ALTER TABLE shop_settings
    ADD COLUMN gift_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN gift_fee_yen BIGINT NOT NULL DEFAULT 0;

-- The buyer's wrapping choice and the fee actually
-- charged, snapshotted on the order like the COD fee:
-- later settings changes never rewrite a placed order.
ALTER TABLE orders
    ADD COLUMN gift_wrapping BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN gift_fee_yen BIGINT NOT NULL DEFAULT 0;

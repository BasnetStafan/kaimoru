//! Membership ranks: the tier catalogue and the pure rules
//! that derive a member's tier from lifetime counted spend
//! (docs/specs/MERCHANT_FEATURES_SPEC.md section 4).
//!
//! A tier is always derived, never stored: the same spend
//! figure the RFM page aggregates (counted orders, net of
//! refunds) is compared against the operator's thresholds,
//! so the rank a member sees can never disagree with the
//! measures the shop sees.

use crate::models::shop_settings::RankSettings;

/// Default lifetime-spend threshold of the bronze tier, in yen.
pub const BRONZE_THRESHOLD_DEFAULT_YEN: i64 = 10_000;
/// Default lifetime-spend threshold of the silver tier, in yen.
pub const SILVER_THRESHOLD_DEFAULT_YEN: i64 = 50_000;
/// Default lifetime-spend threshold of the gold tier, in yen.
pub const GOLD_THRESHOLD_DEFAULT_YEN: i64 = 100_000;

/// One membership tier, in ascending order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberRank {
    /// Below the bronze threshold.
    None,
    /// At or above the bronze threshold.
    Bronze,
    /// At or above the silver threshold.
    Silver,
    /// At or above the gold threshold.
    Gold,
}

impl MemberRank {
    /// The tier's Japanese label, as members and staff see it.
    pub fn label(self) -> &'static str {
        match self {
            MemberRank::None => "ランクなし",
            MemberRank::Bronze => "ブロンズ",
            MemberRank::Silver => "シルバー",
            MemberRank::Gold => "ゴールド",
        }
    }

    /// The tier's configured point earn percent, or `None`
    /// when the tier carries no rate of its own and the shop
    /// rate applies (the `products.points_earn_percent`
    /// precedent). The `None` tier never carries a rate.
    pub fn earn_percent(self, settings: &RankSettings) -> Option<i32> {
        match self {
            MemberRank::None => None,
            MemberRank::Bronze => settings.bronze_earn_percent,
            MemberRank::Silver => settings.silver_earn_percent,
            MemberRank::Gold => settings.gold_earn_percent,
        }
    }

    /// The lifetime spend at which this tier begins, in yen;
    /// the `None` tier begins at zero.
    pub fn threshold_yen(self, settings: &RankSettings) -> i64 {
        match self {
            MemberRank::None => 0,
            MemberRank::Bronze => settings.bronze_threshold_yen,
            MemberRank::Silver => settings.silver_threshold_yen,
            MemberRank::Gold => settings.gold_threshold_yen,
        }
    }

    /// The tier directly above this one, or `None` at the top.
    pub fn next(self) -> Option<MemberRank> {
        match self {
            MemberRank::None => Some(MemberRank::Bronze),
            MemberRank::Bronze => Some(MemberRank::Silver),
            MemberRank::Silver => Some(MemberRank::Gold),
            MemberRank::Gold => None,
        }
    }
}

/// Returns the tier a lifetime counted spend earns under
/// the given thresholds. A spend exactly on a threshold
/// earns that tier.
pub fn rank_for_spend(spend_yen: i64, settings: &RankSettings) -> MemberRank {
    if spend_yen >= settings.gold_threshold_yen {
        MemberRank::Gold
    } else if spend_yen >= settings.silver_threshold_yen {
        MemberRank::Silver
    } else if spend_yen >= settings.bronze_threshold_yen {
        MemberRank::Bronze
    } else {
        MemberRank::None
    }
}

/// The next tier above the member's current one and how
/// much more counted spend reaches it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NextTier {
    /// The tier the member is progressing towards.
    pub rank: MemberRank,
    /// That tier's threshold, in yen.
    pub threshold_yen: i64,
    /// Spend still needed to reach it, in yen (never negative).
    pub remaining_yen: i64,
}

/// Returns the member's next tier and the spend remaining
/// to reach it, or `None` when the member is at the top.
pub fn next_tier(rank: MemberRank, spend_yen: i64, settings: &RankSettings) -> Option<NextTier> {
    let next = rank.next()?;
    let threshold_yen = next.threshold_yen(settings);
    Some(NextTier {
        rank: next,
        threshold_yen,
        remaining_yen: (threshold_yen - spend_yen).max(0),
    })
}

/// Returns progress through the member's current tier as a
/// whole percent, 0-100: the share of the way from the
/// current tier's threshold to the next tier's. The top
/// tier is always 100.
pub fn progress_percent(rank: MemberRank, spend_yen: i64, settings: &RankSettings) -> i64 {
    let Some(next) = next_tier(rank, spend_yen, settings) else {
        return 100;
    };
    let base = rank.threshold_yen(settings);
    let span = next.threshold_yen - base;
    if span <= 0 {
        return 100;
    }
    ((spend_yen - base).max(0) * 100 / span).clamp(0, 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> RankSettings {
        RankSettings::fallback()
    }

    #[test]
    fn spend_below_bronze_is_no_rank() {
        assert_eq!(rank_for_spend(0, &settings()), MemberRank::None);
        assert_eq!(rank_for_spend(9_999, &settings()), MemberRank::None);
    }

    #[test]
    fn spend_on_a_threshold_earns_the_tier() {
        assert_eq!(rank_for_spend(10_000, &settings()), MemberRank::Bronze);
        assert_eq!(rank_for_spend(50_000, &settings()), MemberRank::Silver);
        assert_eq!(rank_for_spend(100_000, &settings()), MemberRank::Gold);
        assert_eq!(rank_for_spend(1_000_000, &settings()), MemberRank::Gold);
    }

    #[test]
    fn tier_rates_default_to_none() {
        let s = settings();
        assert_eq!(MemberRank::Bronze.earn_percent(&s), None);
        assert_eq!(MemberRank::Gold.earn_percent(&s), None);
        assert_eq!(MemberRank::None.earn_percent(&s), None);
    }

    #[test]
    fn next_tier_reports_the_remaining_spend() {
        let s = settings();
        let next = next_tier(MemberRank::Bronze, 30_000, &s).expect("silver is next");
        assert_eq!(next.rank, MemberRank::Silver);
        assert_eq!(next.remaining_yen, 20_000);
        assert_eq!(next_tier(MemberRank::Gold, 500_000, &s), None);
    }

    #[test]
    fn progress_is_a_clamped_share_of_the_span() {
        let s = settings();
        assert_eq!(progress_percent(MemberRank::None, 5_000, &s), 50);
        assert_eq!(progress_percent(MemberRank::Bronze, 10_000, &s), 0);
        assert_eq!(progress_percent(MemberRank::Gold, 100_000, &s), 100);
    }
}

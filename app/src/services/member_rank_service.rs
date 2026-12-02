//! Membership rank service: a member's current tier,
//! lifetime counted spend and progress, plus the tier
//! earn percent the order placement snapshots.

use sqlx::PgPool;

use crate::error::AppError;
use crate::models::member_rank::{
    MemberRank, NextTier, next_tier, progress_percent, rank_for_spend,
};
use crate::models::shop_settings::RankSettings;
use crate::repositories::member_rank_repository;

/// A member's rank standing, display-ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberRankStatus {
    /// The member's current tier.
    pub rank: MemberRank,
    /// Lifetime counted spend in yen (the RFM definition).
    pub spend_yen: i64,
    /// The next tier and the spend remaining to reach it;
    /// `None` at the top tier.
    pub next: Option<NextTier>,
    /// Progress through the current tier, 0-100.
    pub progress_percent: i64,
}

/// Returns a member's rank standing under the given
/// thresholds: one aggregate read, then the pure tier rules.
pub async fn status(
    pool: &PgPool,
    user_id: i64,
    settings: &RankSettings,
) -> Result<MemberRankStatus, AppError> {
    let spend_yen = member_rank_repository::lifetime_counted_spend(pool, user_id).await?;
    let rank = rank_for_spend(spend_yen, settings);
    Ok(MemberRankStatus {
        rank,
        spend_yen,
        next: next_tier(rank, spend_yen, settings),
        progress_percent: progress_percent(rank, spend_yen, settings),
    })
}

/// Returns the point earn percent a member's tier carries,
/// or `None` when the tier has no rate of its own and the
/// shop rate applies. Placement calls this BEFORE the order
/// exists, so an order never lifts its own earn rate.
pub async fn tier_earn_percent(
    pool: &PgPool,
    user_id: i64,
    settings: &RankSettings,
) -> Result<Option<i32>, AppError> {
    let spend_yen = member_rank_repository::lifetime_counted_spend(pool, user_id).await?;
    Ok(rank_for_spend(spend_yen, settings).earn_percent(settings))
}

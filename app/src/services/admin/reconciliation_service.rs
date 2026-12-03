//! Admin payment reconciliation: the read-only screen
//! version of `scripts/ops/reconcile_payments.sh`.
//!
//! The same three questions, the same queries' logic: what
//! is still open, what was actually captured per method net
//! of refunds, and what is flagged for a human. Nothing here
//! writes; money movement stays in the order/payment flows.
//! The queries live in the reconciliation repository; this
//! service only assembles the screen's three lists.

use sqlx::PgPool;

use crate::error::AppError;
use crate::repositories::admin::reconciliation_repository;

pub use reconciliation_repository::{CapturedTotal, FlaggedPayment, OpenPayment};

/// Loads the three reconciliation lists.
///
/// # Errors
///
/// Returns [`AppError`] when a query fails: the screen shows
/// real figures or an error, never a partial picture.
pub async fn load(
    pool: &PgPool,
) -> Result<(Vec<OpenPayment>, Vec<CapturedTotal>, Vec<FlaggedPayment>), AppError> {
    Ok((
        reconciliation_repository::open_payments(pool).await?,
        reconciliation_repository::captured_totals(pool).await?,
        reconciliation_repository::flagged_payments(pool).await?,
    ))
}

//! Admin payment reconciliation queries.
//!
//! The data access behind the read-only 決済照合 screen:
//! what is still open, what was actually captured per
//! method net of refunds, and what is flagged for a
//! human. The same three questions as
//! `scripts/ops/reconcile_payments.sh`.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::error::AppError;

/// One open (unsettled) KOMOJU payment.
pub struct OpenPayment {
    /// Payment row id.
    pub id: i64,
    /// The order it belongs to.
    pub order_id: i64,
    /// Method code (`credit_card` etc.).
    pub method: String,
    /// Payment status code.
    pub status: String,
    /// Expected amount in yen.
    pub amount_yen: i64,
    /// When the payment row was created.
    pub created_at: DateTime<Utc>,
    /// The payment deadline, when the provider set one.
    pub payment_deadline: Option<DateTime<Utc>>,
    /// The order's creation time (its number derives from it).
    pub order_created_at: DateTime<Utc>,
}

/// One method's captured totals.
pub struct CapturedTotal {
    /// Method code.
    pub method: String,
    /// Number of captured payments.
    pub count: i64,
    /// Net captured yen (amount minus refunds).
    pub net_yen: i64,
}

/// One flagged payment.
pub struct FlaggedPayment {
    /// Payment row id.
    pub id: i64,
    /// The order it belongs to.
    pub order_id: i64,
    /// Payment status code.
    pub status: String,
    /// The operator-facing flag note.
    pub flag_note: String,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
    /// The order's creation time (its number derives from it).
    pub order_created_at: DateTime<Utc>,
}

/// Every open (pending or failed) KOMOJU payment,
/// oldest first.
///
/// # Errors
///
/// Returns [`AppError`] when the query fails.
pub async fn open_payments(pool: &PgPool) -> Result<Vec<OpenPayment>, AppError> {
    let rows = sqlx::query_as::<
        _,
        (
            i64,
            i64,
            String,
            String,
            i64,
            DateTime<Utc>,
            Option<DateTime<Utc>>,
            DateTime<Utc>,
        ),
    >(
        "SELECT p.id, p.order_id, p.method, p.status, p.amount_yen, p.created_at, \
                p.payment_deadline, o.created_at \
         FROM payments p JOIN orders o ON o.id = p.order_id \
         WHERE p.provider = 'komoju' AND p.status IN ('pending_payment', 'failed') \
         ORDER BY p.created_at",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("open payments", e))?;
    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                order_id,
                method,
                status,
                amount_yen,
                created_at,
                payment_deadline,
                order_created_at,
            )| OpenPayment {
                id,
                order_id,
                method,
                status,
                amount_yen,
                created_at,
                payment_deadline,
                order_created_at,
            },
        )
        .collect())
}

/// Captured totals per method, net of refunds.
///
/// # Errors
///
/// Returns [`AppError`] when the query fails.
pub async fn captured_totals(pool: &PgPool) -> Result<Vec<CapturedTotal>, AppError> {
    let rows = sqlx::query_as::<_, (String, i64, i64)>(
        "SELECT method, count(*)::bigint, \
                sum(amount_yen - amount_refunded_yen)::bigint \
         FROM payments \
         WHERE provider = 'komoju' AND status IN ('paid', 'partially_refunded') \
         GROUP BY method ORDER BY method",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("captured totals", e))?;
    Ok(rows
        .into_iter()
        .map(|(method, count, net_yen)| CapturedTotal {
            method,
            count,
            net_yen,
        })
        .collect())
}

/// Every payment carrying an operator flag note, oldest
/// change first.
///
/// # Errors
///
/// Returns [`AppError`] when the query fails.
pub async fn flagged_payments(pool: &PgPool) -> Result<Vec<FlaggedPayment>, AppError> {
    let rows = sqlx::query_as::<_, (i64, i64, String, String, DateTime<Utc>, DateTime<Utc>)>(
        "SELECT p.id, p.order_id, p.status, p.flag_note, p.updated_at, o.created_at \
         FROM payments p JOIN orders o ON o.id = p.order_id \
         WHERE p.flag_note IS NOT NULL ORDER BY p.updated_at",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("flagged payments", e))?;
    Ok(rows
        .into_iter()
        .map(
            |(id, order_id, status, flag_note, updated_at, order_created_at)| FlaggedPayment {
                id,
                order_id,
                status,
                flag_note,
                updated_at,
                order_created_at,
            },
        )
        .collect())
}

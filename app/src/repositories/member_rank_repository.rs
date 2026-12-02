//! Member rank repository: the lifetime counted spend read
//! behind every rank surface.

use std::collections::HashMap;

use sqlx::PgPool;

use crate::error::AppError;

/// Returns a member's lifetime counted spend in integer
/// yen: the RFM monetary definition (docs/specs/RFM_SPEC.md)
/// — every non-cancelled order on the member's account,
/// each contributing `GREATEST(total - refunded, 0)` with
/// refunds summed over the order's payments. One aggregate
/// over the member's own orders; guests are never scored.
pub async fn lifetime_counted_spend(pool: &PgPool, user_id: i64) -> Result<i64, AppError> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(SUM(GREATEST(o.total_yen - COALESCE(p.refunded, 0), 0)), 0)::bigint \
         FROM orders o \
         LEFT JOIN (SELECT order_id, SUM(amount_refunded_yen) AS refunded \
                    FROM payments GROUP BY order_id) p ON p.order_id = o.id \
         WHERE o.user_id = $1 AND o.status <> 'cancelled'",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::db("lifetime counted spend", e))
}

/// Counted lifetime spend for a set of members in ONE
/// query (the admin customer list's rank column rides
/// along like the RFM bands: a lookup, not a join).
/// Members with no counted orders are absent from the map.
pub async fn lifetime_counted_spend_map(
    pool: &PgPool,
    user_ids: &[i64],
) -> Result<HashMap<i64, i64>, AppError> {
    let rows: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT o.user_id, \
                COALESCE(SUM(GREATEST(o.total_yen - COALESCE(p.refunded, 0), 0)), 0)::bigint \
                    AS counted_spend_yen \
         FROM orders o \
         LEFT JOIN (SELECT order_id, SUM(amount_refunded_yen) AS refunded \
                    FROM payments GROUP BY order_id) p ON p.order_id = o.id \
         WHERE o.user_id = ANY($1) AND o.status <> 'cancelled' \
         GROUP BY o.user_id",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::db("lifetime counted spend map", e))?;
    Ok(rows.into_iter().collect())
}

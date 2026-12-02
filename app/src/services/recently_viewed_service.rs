//! Recently-viewed products （チェック履歴): the visitor's
//! product-view history, kept in the session.
//!
//! The history is a plain list of product ids in the
//! session (newest first, de-duplicated, capped at
//! [`RECENTLY_VIEWED_LIMIT`]). Recording happens when a
//! public product page renders; the rails on the product
//! page, the cart page and the home page resolve the ids
//! at render time through the same card loader the
//! favourites page uses, so a product that went non-public
//! or was deleted drops off silently and prices, stock and
//! sale state are always current — never a snapshot taken
//! when the page was viewed.
//!
//! This replaces the former localStorage strip: that
//! client-only version rendered snapshot names and prices
//! it could never refresh and could not drop a product
//! that had left the catalogue. The session list stores
//! ids only — no personal data — and behaves identically
//! for guests and members.

use sqlx::PgPool;
use tower_sessions::Session;

use crate::models::Product;
use crate::repositories::product_repository;
use crate::session::SESSION_RECENTLY_VIEWED;

/// How many viewed products the history keeps.
pub const RECENTLY_VIEWED_LIMIT: usize = 12;

/// Moves `product_id` to the front of the history: a
/// revisit refreshes the entry instead of duplicating it,
/// and the tail is cut at the cap. Pure, so the ordering
/// rules are unit-testable without a session.
pub fn push_viewed(history: &[i64], product_id: i64) -> Vec<i64> {
    let mut next: Vec<i64> = Vec::with_capacity(RECENTLY_VIEWED_LIMIT + 1);
    next.push(product_id);
    for id in history {
        if *id != product_id && next.len() < RECENTLY_VIEWED_LIMIT {
            next.push(*id);
        }
    }
    next
}

/// The session's recorded history, newest first (empty
/// when nothing was recorded or the session read fails).
pub async fn history(session: &Session) -> Vec<i64> {
    session
        .get::<Vec<i64>>(SESSION_RECENTLY_VIEWED)
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Records a view of `product_id` in the session. A failed
/// session write is not worth failing the page over: the
/// history is a convenience, so the error is swallowed
/// like the cart owner's.
pub async fn record(session: &Session, product_id: i64) {
    let current = history(session).await;
    let _ = session
        .insert(SESSION_RECENTLY_VIEWED, push_viewed(&current, product_id))
        .await;
}

/// The rail's products: the recorded history resolved to
/// public products in history order, with `exclude` (the
/// product being viewed) removed. Resolution failures
/// degrade to an empty rail — the rail never fails the
/// page carrying it.
pub async fn rail_products(pool: &PgPool, session: &Session, exclude: Option<i64>) -> Vec<Product> {
    let ids: Vec<i64> = history(session)
        .await
        .into_iter()
        .filter(|id| Some(*id) != exclude)
        .collect();
    if ids.is_empty() {
        return Vec::new();
    }
    match product_repository::find_cards_by_ids(pool, &ids).await {
        Ok(products) => products,
        Err(e) => {
            tracing::error!("recently viewed rail load failed: {e}");
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_viewed_puts_the_newest_first() {
        assert_eq!(push_viewed(&[], 7), vec![7]);
        assert_eq!(push_viewed(&[7], 9), vec![9, 7]);
        assert_eq!(push_viewed(&[9, 7], 11), vec![11, 9, 7]);
    }

    #[test]
    fn push_viewed_revisit_moves_to_the_front_without_duplicating() {
        assert_eq!(push_viewed(&[11, 9, 7], 9), vec![9, 11, 7]);
        assert_eq!(push_viewed(&[11, 9, 7], 11), vec![11, 9, 7]);
    }

    #[test]
    fn push_viewed_caps_the_history_at_the_limit() {
        let full: Vec<i64> = (1..=12).collect();
        let pushed = push_viewed(&full, 99);
        assert_eq!(pushed.len(), RECENTLY_VIEWED_LIMIT);
        assert_eq!(pushed[0], 99);
        assert_eq!(pushed[RECENTLY_VIEWED_LIMIT - 1], 11);
    }
}

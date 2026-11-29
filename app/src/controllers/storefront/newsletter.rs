//! Newsletter subscription: the メルマガ登録 block's post
//! target (CMS_SPEC §10).
//!
//! Mail subscriptions in this shop are member consent
//! records (see `mail_subscription_service`): there is no
//! guest subscription store, and this endpoint builds no
//! parallel one. A signed-in member whose submitted
//! address is their own account address subscribes
//! through the same consent service the signup form and
//! MyPage use; anyone else is routed to the flow that
//! can actually take their consent — a member naming a
//! different address is refused (consent must come from
//! the address's owner), and a guest is sent to signup,
//! which collects the same consent beside the account.

use axum::{
    Form, Router,
    http::HeaderMap,
    response::{IntoResponse, Redirect, Response},
    routing::post,
};
use serde::Deserialize;
use sqlx::PgPool;
use tower_sessions::Session;

use crate::services::mail_subscription_service;
use crate::session::SESSION_FLASH;

/// The routes this controller owns.
pub fn router() -> Router<PgPool> {
    Router::new().route("/newsletter/subscribe", post(subscribe))
}

/// The block's form: just the address. The block renders
/// it as a plain post; the CSRF middleware has already
/// injected the session token into the form.
#[derive(Deserialize)]
struct SubscribeForm {
    /// The address as typed.
    email: String,
}

/// `POST /newsletter/subscribe`: subscribe the signed-in
/// member's own address, or route the submitter to the
/// flow that can take their consent. Every outcome is a
/// 303 back to the page the block sits on (or `/`) with
/// a flash saying what happened.
async fn subscribe(
    axum::extract::State(pool): axum::extract::State<PgPool>,
    session: Session,
    headers: HeaderMap,
    Form(form): Form<SubscribeForm>,
) -> Response {
    let back = back_path(&headers);
    let Some(user) = crate::session::current_user(&pool, &session).await else {
        let _ = session
            .insert(
                SESSION_FLASH,
                "メールマガジンの登録には会員登録が必要です。会員登録の際にご登録いただけます。",
            )
            .await;
        return Redirect::to("/signup").into_response();
    };
    if !form.email.trim().eq_ignore_ascii_case(user.email.trim()) {
        let _ = session
            .insert(
                SESSION_FLASH,
                "ログイン中のアカウントのメールアドレスでご登録ください。",
            )
            .await;
        return Redirect::to(&back).into_response();
    }
    match mail_subscription_service::record_newsletter(&pool, user.id).await {
        Ok(()) => {
            let _ = session
                .insert(SESSION_FLASH, "メールマガジンへの登録が完了しました。")
                .await;
        }
        Err(e) => {
            tracing::error!("newsletter subscribe failed: {e}");
            let _ = session
                .insert(
                    SESSION_FLASH,
                    "登録に失敗しました。しばらくしてからもう一度お試しください。",
                )
                .await;
        }
    }
    Redirect::to(&back).into_response()
}

/// Where the post returns to: the referer's path when it
/// is a local path, else the homepage. An absolute or
/// protocol-relative referer is never honoured (open
/// redirect guard — the same discipline the agent
/// settlement's back path applies, widened to any local
/// page because the block can sit on any of them).
fn back_path(headers: &HeaderMap) -> String {
    headers
        .get("referer")
        .and_then(|value| value.to_str().ok())
        .and_then(|referer| referer.parse::<axum::http::Uri>().ok())
        .map(|uri| uri.path().to_string())
        .filter(|path| path.starts_with('/') && !path.starts_with("//"))
        .unwrap_or_else(|| "/".to_string())
}

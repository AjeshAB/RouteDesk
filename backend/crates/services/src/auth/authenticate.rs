//! Finding out who a request comes from.

use chrono::Utc;
use common::security::hash_token;
use domain::{access::Actor, shared::DomainError, users::User};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, shared::load_actor};

/// The person behind a request, and the session they used.
#[derive(Debug, Clone)]
pub struct SignedIn {
    /// The session of this device.
    pub session_id: Uuid,
    /// Who they are.
    pub user: User,
    /// What they may do.
    pub actor: Actor,
}

/// Looks up the session for a cookie's secret and renews it.
///
/// Reads the session, account and roles from the database each time. That is
/// what makes a revoked device or a changed role take effect on the very next
/// request.
pub async fn authenticate(ctx: &AppContext, token: &str) -> ServiceResult<SignedIn> {
    let mut conn = ctx.pool.acquire().await?;
    let idle_cutoff = ctx.session_policy.idle_cutoff(Utc::now());

    let session = db::sessions::find_open(&mut conn, &hash_token(token), idle_cutoff)
        .await?
        .ok_or(DomainError::NotSignedIn)?;
    let user = db::users::find(&mut conn, session.user_id)
        .await?
        .ok_or(DomainError::NotSignedIn)?;
    let actor = load_actor(&mut conn, user.id)
        .await?
        .ok_or(DomainError::NotSignedIn)?;

    db::sessions::touch(&mut conn, session.id).await?;

    Ok(SignedIn {
        session_id: session.id,
        actor,
        user,
    })
}

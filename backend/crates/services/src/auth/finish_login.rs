//! The second step of logging in: the code from the person's app.

use chrono::Utc;
use common::security::{SecretToken, hash_token};
use domain::{sessions::ClientInfo, shared::DomainError, two_factor::SignInCode};

use super::NewSession;
use crate::{
    AppContext, ServiceError, ServiceResult,
    two_factor::shared::{
        accept_code, forget_wrong_codes, lock_key, refuse_code, require_not_blocked,
    },
};

/// Starts a session once the code for a correct password is right.
///
/// `challenge_token` is what [`login`](super::login) gave this browser. It
/// works for a few minutes and only once. A backup code is accepted in place of
/// a code from the app, and is used up by it.
pub async fn finish_login(
    ctx: &AppContext,
    challenge_token: &str,
    typed_code: &str,
    client: &ClientInfo,
) -> ServiceResult<NewSession> {
    let code = SignInCode::parse(typed_code)?;
    let mut tx = ctx.pool.begin().await?;
    let challenge = db::login_challenges::find_open(&mut tx, &hash_token(challenge_token))
        .await?
        .ok_or(DomainError::LoginExpired)?;
    let user = db::users::find(&mut tx, challenge.user_id)
        .await?
        .ok_or(DomainError::LoginExpired)?;

    require_not_blocked(&mut tx, user.id).await?;
    // An administrator may have reset two-step sign-in meanwhile. The person
    // then simply logs in again with the password.
    let Some((key, true)) = lock_key(ctx, &mut tx, user.id, &user.email).await? else {
        return Err(DomainError::LoginExpired.into());
    };
    if accept_code(&mut tx, user.id, &key, &code).await?.is_none() {
        tx.rollback().await?;
        return Err(refuse_code(ctx, user.id).await);
    }

    let token = SecretToken::generate().map_err(ServiceError::random)?;
    let expires_at = ctx.session_policy.expires_at(Utc::now());
    db::login_challenges::delete(&mut tx, challenge.id).await?;
    forget_wrong_codes(&mut tx, user.id).await?;
    db::sessions::insert(&mut tx, user.id, &token.hash, client, expires_at, true).await?;
    db::users::record_login(&mut tx, user.id).await?;
    tx.commit().await?;

    Ok(NewSession {
        token: token.plain,
        expires_at,
    })
}

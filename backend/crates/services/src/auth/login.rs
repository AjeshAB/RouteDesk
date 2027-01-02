//! Logging in with email and password.

use chrono::{DateTime, Duration, Utc};
use common::security::SecretToken;
use domain::{
    demo::{DEMO_PASSWORD, is_on_this_computer},
    sessions::ClientInfo,
    shared::DomainError,
    two_factor::CHALLENGE_MINUTES,
    users::normalise_email,
};

use super::known_device::{is_known_device, mark_device};
use crate::{AppContext, ServiceError, ServiceResult, shared::passwords};

/// A session that was just created.
pub struct NewSession {
    /// The secret for the browser's cookie.
    pub token: String,
    /// When the session ends at the latest.
    pub expires_at: DateTime<Utc>,
}

/// A correct password that waits for a code from the person's app.
pub struct NewChallenge {
    /// The secret for the browser's cookie, which
    /// [`finish_login`](super::finish_login) needs.
    pub token: String,
    /// When the code has to be given by.
    pub expires_at: DateTime<Utc>,
}

/// What came of a correct password.
pub enum LoginStep {
    /// The person is logged in.
    SignedIn(NewSession),
    /// The person uses two-step sign-in, so a code has to follow.
    CodeNeeded(NewChallenge),
}

/// A correct password, and what came of it.
pub struct LoginResult {
    /// Logged in, or waiting for a code.
    pub step: LoginStep,
    /// The mark for the browser's cookie that it knows this account. See
    /// [`is_blocked`](domain::sessions::LoginAttempts::is_blocked).
    pub device_mark: String,
}

/// Checks the credentials and starts a session for this device, or, for people
/// with two-step sign-in, waits for their code.
///
/// `device_mark` is the browser's mark from an earlier correct password, if it
/// has one.
pub async fn login(
    ctx: &AppContext,
    email: &str,
    password: String,
    client: &ClientInfo,
    device_mark: Option<&str>,
) -> ServiceResult<LoginResult> {
    let email = normalise_email(email);
    let is_known = is_known_device(ctx, device_mark, &email);
    let mut conn = ctx.pool.acquire().await?;

    // Recorded before counting, so that guesses sent at the same moment all
    // see each other and cannot slip past the limit together. A success below
    // removes it again.
    db::failed_logins::insert(&mut conn, &email, &client.ip).await?;
    let attempts = db::failed_logins::count_recent(&mut conn, &email, &client.ip)
        .await?
        .before_this_one();
    if attempts.is_blocked(is_known) {
        return Err(DomainError::TooManyAttempts.into());
    }

    let credentials = db::users::find_credentials_by_email(&mut conn, &email).await?;
    // The slow check runs without a connection, so that many logins at once
    // cannot take all of them from the rest of the API.
    drop(conn);
    let stored_hash = credentials.as_ref().map(|user| user.password_hash.clone());
    let is_demo_password = password == DEMO_PASSWORD;
    let is_correct = passwords::verify(password, stored_hash).await?;

    let Some(user) = credentials.filter(|_| is_correct) else {
        return Err(DomainError::InvalidCredentials.into());
    };
    // Said only after the password proved right, so strangers learn nothing.
    if !user.is_active {
        return Err(DomainError::AccountDeactivated.into());
    }
    // The demo password is public. Wherever others can reach the site, it
    // would let anyone in, so it only works on this computer.
    if is_demo_password && !is_on_this_computer(&ctx.app_origin) {
        return Err(DomainError::Forbidden(
            "The demo password works only when RouteDesk runs on this computer. Use \
             Forgot password to choose a password of your own."
                .to_owned(),
        )
        .into());
    }

    let token = SecretToken::generate().map_err(ServiceError::random)?;
    let device_mark = mark_device(ctx, &email)?;

    let mut tx = ctx.pool.begin().await?;
    db::failed_logins::clear(&mut tx, &email, &client.ip).await?;
    let step = if db::user_two_factor::is_enabled(&mut tx, user.id).await? {
        let expires_at = Utc::now() + Duration::minutes(CHALLENGE_MINUTES);
        db::login_challenges::insert(&mut tx, user.id, &token.hash, client, expires_at).await?;
        LoginStep::CodeNeeded(NewChallenge {
            token: token.plain,
            expires_at,
        })
    } else {
        let expires_at = ctx.session_policy.expires_at(Utc::now());
        db::sessions::insert(&mut tx, user.id, &token.hash, client, expires_at, false).await?;
        db::users::record_login(&mut tx, user.id).await?;
        LoginStep::SignedIn(NewSession {
            token: token.plain,
            expires_at,
        })
    };
    tx.commit().await?;
    Ok(LoginResult { step, device_mark })
}

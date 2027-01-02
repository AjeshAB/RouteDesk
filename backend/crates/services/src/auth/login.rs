//! Logging in with email and password.

use chrono::{DateTime, Duration, Utc};
use common::security::SecretToken;
use domain::{
    sessions::ClientInfo, shared::DomainError, two_factor::CHALLENGE_MINUTES,
    users::normalise_email,
};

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

/// Checks the credentials and starts a session for this device, or, for people
/// with two-step sign-in, waits for their code.
pub async fn login(
    ctx: &AppContext,
    email: &str,
    password: String,
    client: &ClientInfo,
) -> ServiceResult<LoginStep> {
    let email = normalise_email(email);
    let mut conn = ctx.pool.acquire().await?;

    let attempts = db::failed_logins::count_recent(&mut conn, &email, &client.ip).await?;
    if attempts.is_blocked() {
        return Err(DomainError::TooManyAttempts.into());
    }

    let credentials = db::users::find_credentials_by_email(&mut conn, &email).await?;
    let stored_hash = credentials.as_ref().map(|user| user.password_hash.clone());
    let is_correct = passwords::verify(password, stored_hash).await?;

    let Some(user) = credentials.filter(|_| is_correct) else {
        db::failed_logins::insert(&mut conn, &email, &client.ip).await?;
        return Err(DomainError::InvalidCredentials.into());
    };
    // Said only after the password proved right, so strangers learn nothing.
    if !user.is_active {
        return Err(DomainError::AccountDeactivated.into());
    }
    let needs_code = db::user_two_factor::is_enabled(&mut conn, user.id).await?;

    let token = SecretToken::generate().map_err(ServiceError::random)?;
    drop(conn);

    let mut tx = ctx.pool.begin().await?;
    db::failed_logins::clear(&mut tx, &email, &client.ip).await?;
    let step = if needs_code {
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
    Ok(step)
}

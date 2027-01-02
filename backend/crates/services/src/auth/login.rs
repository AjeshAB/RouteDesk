//! Logging in with email and password.

use chrono::{DateTime, Utc};
use common::security::SecretToken;
use domain::{sessions::ClientInfo, shared::DomainError, users::normalise_email};

use crate::{AppContext, ServiceError, ServiceResult, shared::passwords};

/// A session that was just created.
pub struct NewSession {
    /// The secret for the browser's cookie.
    pub token: String,
    /// When the session ends at the latest.
    pub expires_at: DateTime<Utc>,
}

/// Checks the credentials and starts a session for this device.
pub async fn login(
    ctx: &AppContext,
    email: &str,
    password: String,
    client: &ClientInfo,
) -> ServiceResult<NewSession> {
    let email = normalise_email(email);
    let mut conn = ctx.pool.acquire().await?;

    // Recorded before counting, so that guesses sent at the same moment all
    // see each other and cannot slip past the limit together. A success below
    // removes it again.
    db::failed_logins::insert(&mut conn, &email, &client.ip).await?;
    let attempts = db::failed_logins::count_recent(&mut conn, &email, &client.ip)
        .await?
        .before_this_one();
    if attempts.is_blocked() {
        return Err(DomainError::TooManyAttempts.into());
    }

    let credentials = db::users::find_credentials_by_email(&mut conn, &email).await?;
    // The slow check runs without a connection, so that many logins at once
    // cannot take all of them from the rest of the API.
    drop(conn);
    let stored_hash = credentials.as_ref().map(|user| user.password_hash.clone());
    let is_correct = passwords::verify(password, stored_hash).await?;

    let Some(user) = credentials.filter(|_| is_correct) else {
        return Err(DomainError::InvalidCredentials.into());
    };
    // Said only after the password proved right, so strangers learn nothing.
    if !user.is_active {
        return Err(DomainError::AccountDeactivated.into());
    }

    let token = SecretToken::generate().map_err(ServiceError::random)?;
    let expires_at = ctx.session_policy.expires_at(Utc::now());

    let mut tx = ctx.pool.begin().await?;
    db::failed_logins::clear(&mut tx, &email, &client.ip).await?;
    db::sessions::insert(&mut tx, user.id, &token.hash, client, expires_at).await?;
    db::users::record_login(&mut tx, user.id).await?;
    tx.commit().await?;

    Ok(NewSession {
        token: token.plain,
        expires_at,
    })
}

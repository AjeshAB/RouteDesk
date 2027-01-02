//! Asking for a password reset link.

use chrono::{Duration, Utc};
use common::security::SecretToken;
use domain::{mail_logs::MailKind, users::normalise_email};
use integrations::mail::Email;

use crate::{AppContext, ServiceError, ServiceResult, mail_logs::send_logged};

/// How long a link works.
const LINK_LIFETIME_MINUTES: i64 = 30;

/// Most links one account gets per hour, so nobody's inbox can be flooded.
const MAX_LINKS_PER_HOUR: i64 = 3;

/// Emails a reset link, if the address belongs to an active account.
///
/// Succeeds either way. The caller must give the same answer every time, or the
/// form would reveal who has an account.
pub async fn request_password_reset(ctx: &AppContext, email: &str) -> ServiceResult<()> {
    let email = normalise_email(email);
    let mut tx = ctx.pool.begin().await?;

    let Some(user) = db::users::find_credentials_by_email(&mut tx, &email)
        .await?
        .filter(|user| user.is_active)
    else {
        return Ok(());
    };
    // Holding the row makes requests for one account wait for each other, so
    // the hourly limit cannot be passed by sending many at once.
    db::users::lock_credentials(&mut tx, user.id).await?;
    if db::password_resets::count_last_hour(&mut tx, user.id).await? >= MAX_LINKS_PER_HOUR {
        return Ok(());
    }

    let token = SecretToken::generate().map_err(ServiceError::random)?;
    let expires_at = Utc::now() + Duration::minutes(LINK_LIFETIME_MINUTES);
    db::password_resets::insert(&mut tx, user.id, &token.hash, expires_at).await?;
    tx.commit().await?;

    // Sent in the background: waiting for a mail server would make known
    // addresses measurably slower than unknown ones.
    let ctx = ctx.clone();
    let message = reset_email(user.email, &ctx.app_origin, &token.plain);
    tokio::spawn(async move {
        match send_logged(&ctx, MailKind::PasswordReset, message).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::error!(%error, "password reset email failed"),
            Err(error) => tracing::error!(%error, "password reset email could not be logged"),
        }
    });
    Ok(())
}

/// Writes the message.
///
/// The secret sits behind a `#`, which browsers never send to servers, so it
/// stays out of access logs.
fn reset_email(to: String, app_origin: &str, token: &str) -> Email {
    Email::automatic(
        to,
        "Reset your RouteDesk password".to_owned(),
        format!(
            "Someone asked to reset the password for this RouteDesk account.\n\n\
             Choose a new password here:\n{app_origin}/reset-password#token={token}\n\n\
             The link works once, for {LINK_LIFETIME_MINUTES} minutes. \
             If you did not ask for it, you can ignore this email."
        ),
    )
}

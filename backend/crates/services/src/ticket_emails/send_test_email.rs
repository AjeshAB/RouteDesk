//! Trying out the mail server.

use domain::{
    access::{Actor, catalogue::tickets},
    mail_logs::MailKind,
    shared::DomainError,
};
use integrations::mail::Email;

use crate::{AppContext, ServiceResult, mail_logs::send_logged};

/// Emails the person who asks for it, and passes on what the mail server says.
/// Returns the address.
pub async fn send_test_email(ctx: &AppContext, actor: &Actor) -> ServiceResult<String> {
    actor.require(tickets::CONFIGURE)?;
    if ctx.mailer.sender().is_none() {
        return Err(DomainError::Conflict(
            "No mail server is set up. Add its settings to the server first.".to_owned(),
        )
        .into());
    }
    let user = db::users::find(&mut *ctx.pool.acquire().await?, actor.user_id)
        .await?
        .ok_or(DomainError::NotSignedIn)?;
    let email = Email::automatic(
        user.email.clone(),
        "RouteDesk can send emails".to_owned(),
        "This is a test. The mail server works.".to_owned(),
    );
    send_logged(ctx, MailKind::TestEmail, email)
        .await?
        .map_err(|error| {
            DomainError::Conflict(format!(
                "The email could not be sent. The mail server said: {}",
                error.reason
            ))
        })?;
    Ok(user.email)
}

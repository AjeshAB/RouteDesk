//! Trying out a report.

use domain::{
    access::Actor, email_reports::EmailReportInput, mail_logs::MailKind, shared::DomainError,
};
use integrations::mail::Email;

use super::preview_email_report::write_preview;
use crate::{AppContext, ServiceResult, mail_logs::send_logged};

/// Emails the preview of a report to the person who asks for it, and passes on what
/// the mail server says. Returns the address.
pub async fn send_report_to_me(
    ctx: &AppContext,
    actor: &Actor,
    input: EmailReportInput,
) -> ServiceResult<String> {
    let mut conn = ctx.pool.acquire().await?;
    let written = write_preview(ctx, &mut conn, actor, input).await?;
    if ctx.mailer.sender().is_none() {
        return Err(DomainError::Conflict(
            "No mail server is set up. Add its settings to the server first.".to_owned(),
        )
        .into());
    }
    let user = db::users::find(&mut conn, actor.user_id)
        .await?
        .ok_or(DomainError::NotSignedIn)?;
    let mut email = Email::automatic(user.email.clone(), written.subject, written.plain);
    email.html = Some(written.html);
    // The connection would otherwise stay taken while the mail server answers.
    drop(conn);
    send_logged(ctx, MailKind::ReportTest, email)
        .await?
        .map_err(|error| {
            DomainError::Conflict(format!(
                "The email could not be sent. The mail server said: {}",
                error.reason
            ))
        })?;
    Ok(user.email)
}

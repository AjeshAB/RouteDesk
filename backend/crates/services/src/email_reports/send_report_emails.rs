//! Sending reports.

use domain::mail_logs::MailTry;
use integrations::mail::Email;

use crate::{AppContext, ServiceResult};

/// Sends the emails that wait, oldest first. Runs on a timer after
/// [`run_email_reports`](super::run_email_reports). One that fails is tried again
/// later.
pub async fn send_report_emails(ctx: &AppContext) -> ServiceResult<()> {
    loop {
        // One each, so that no email is repeated if the program stops halfway.
        let mut tx = ctx.pool.begin().await?;
        let Some(waiting) = db::email_report_emails::take_waiting(&mut tx).await? else {
            return Ok(());
        };
        let mut email = Email::automatic(waiting.address, waiting.subject, waiting.plain);
        email.id = waiting.id;
        email.html = Some(waiting.html);
        let sent = ctx.mailer.send(email).await;
        let attempt = match &sent {
            Ok(()) => {
                db::email_report_emails::mark_sent(&mut tx, waiting.id).await?;
                MailTry::Sent
            }
            Err(error) => {
                tracing::warn!(email_id = %waiting.id, %error, "a report was not sent");
                let problem = &error.reason;
                let given_up = db::email_report_emails::note_problem(
                    &mut tx,
                    waiting.id,
                    problem,
                    error.is_final,
                )
                .await?;
                MailTry::Refused { problem, given_up }
            }
        };
        db::mail_logs::note_try(&mut tx, waiting.id, ctx.mailer.sender(), attempt).await?;
        tx.commit().await?;
    }
}

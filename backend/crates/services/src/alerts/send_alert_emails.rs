//! Sending the emails of alerts.

use domain::mail_logs::MailTry;
use integrations::mail::Email;

use crate::{AppContext, ServiceResult};

/// Emails for each transaction. Small, so that little is repeated if the program
/// stops halfway.
const BATCH: i64 = 20;

/// Sends the emails that wait. Runs on a timer after
/// [`run_alerts`](super::run_alerts). One that fails is tried again on later runs.
pub async fn send_alert_emails(ctx: &AppContext) -> ServiceResult<()> {
    loop {
        let mut tx = ctx.pool.begin().await?;
        let waiting = db::alert_emails::take_waiting(&mut tx, BATCH).await?;
        let is_last = (waiting.len() as i64) < BATCH;
        let mut has_failed = false;
        for email in waiting {
            let message = Email::automatic(email.address, email.subject, email.message);
            let sent = ctx.mailer.send(message).await;
            let attempt = match &sent {
                Ok(()) => {
                    db::alert_emails::mark_sent(&mut tx, email.id).await?;
                    MailTry::Sent
                }
                Err(error) => {
                    has_failed = true;
                    // The address is a customer's or colleague's, so it stays out
                    // of the log.
                    tracing::warn!(email_id = %email.id, %error, "an alert could not be sent");
                    let given_up =
                        db::alert_emails::note_problem(&mut tx, email.id, error.is_final).await?;
                    MailTry::Refused {
                        problem: &error.reason,
                        given_up,
                    }
                }
            };
            db::mail_logs::note_try(&mut tx, email.id, ctx.mailer.sender(), attempt).await?;
        }
        tx.commit().await?;
        // Trying the same ones again at once would use up their tries.
        if is_last || has_failed {
            return Ok(());
        }
    }
}

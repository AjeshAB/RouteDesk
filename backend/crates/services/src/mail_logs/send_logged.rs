//! Sending an email at once, and writing it in the mail log.

use db::mail_logs::NewMailLog;
use domain::mail_logs::{MailKind, MailTry};
use integrations::mail::{Email, MailError};

use crate::{AppContext, ServiceResult};

/// Sends an email that does not wait in a table of its own, such as a password
/// reset link, and notes in the mail log what the mail server said.
///
/// The outer result is about the database, the inner one passes on what the mail
/// server said. Only the subject and the addresses are logged, never the text,
/// which can hold a secret link.
pub(crate) async fn send_logged(
    ctx: &AppContext,
    kind: MailKind,
    email: Email,
) -> ServiceResult<Result<(), MailError>> {
    let id = email.id;
    let mut conn = ctx.pool.acquire().await?;
    let new = NewMailLog {
        id,
        kind,
        to_address: &email.to,
        subject: &email.subject,
    };
    db::mail_logs::insert(&mut conn, new).await?;
    let sent = ctx.mailer.send(email).await;
    let attempt = match &sent {
        Ok(()) => MailTry::Sent,
        Err(error) => MailTry::Refused {
            problem: &error.reason,
            // Nothing tries these again: somebody asks once more instead.
            given_up: true,
        },
    };
    db::mail_logs::note_try(&mut conn, id, ctx.mailer.sender(), attempt).await?;
    Ok(sent)
}

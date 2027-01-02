//! Sending emails about tickets.

use domain::{mail_logs::MailTry, ticket_emails::EmailFooter};
use integrations::mail::Email;

use crate::{AppContext, ServiceResult};

/// Sends the emails that wait, oldest first. Runs on a timer, so there is nobody
/// whose permission could be checked. One that fails is tried again later.
pub async fn send_ticket_emails(ctx: &AppContext) -> ServiceResult<()> {
    // Without a mail server they only go to the log, which has no address.
    let sender = ctx
        .mailer
        .sender()
        .unwrap_or("support@localhost")
        .to_owned();
    let domain = sender.split_once('@').map_or("", |(_, domain)| domain);
    loop {
        // One each, so that no email is repeated if the program stops halfway.
        let mut tx = ctx.pool.begin().await?;
        let Some(waiting) = db::ticket_emails::take_waiting(&mut tx).await? else {
            return Ok(());
        };
        let id = waiting.id;
        if waiting.address == sender {
            // It would come back to us and go round in circles.
            let problem = "This is the address of the helpdesk itself.";
            db::ticket_emails::note_problem(&mut tx, id, problem, true).await?;
            let attempt = MailTry::Refused {
                problem,
                given_up: true,
            };
            db::mail_logs::note_try(&mut tx, id, ctx.mailer.sender(), attempt).await?;
            tx.commit().await?;
            continue;
        }
        let page = format!("{}/customer/tickets/{}", ctx.app_origin, waiting.ticket_id);
        let footer = EmailFooter {
            code: &waiting.ticket_code,
            reads_answers: ctx.inbox.is_some(),
            page: waiting.has_page.then_some(page.as_str()),
        };
        let email = Email {
            id,
            earlier: db::ticket_emails::list_earlier_ids(&mut tx, &waiting, domain).await?,
            body: footer.below(&waiting.body),
            html: None,
            is_automatic: !waiting.is_answer,
            to: waiting.address,
            subject: waiting.subject,
        };
        let sent = ctx.mailer.send(email).await;
        let attempt = match &sent {
            Ok(()) => {
                db::ticket_emails::mark_sent(&mut tx, id).await?;
                MailTry::Sent
            }
            Err(error) => {
                tracing::warn!(email_id = %id, %error, "an email about a ticket was not sent");
                let problem = &error.reason;
                let given_up =
                    db::ticket_emails::note_problem(&mut tx, id, problem, error.is_final).await?;
                MailTry::Refused { problem, given_up }
            }
        };
        db::mail_logs::note_try(&mut tx, id, ctx.mailer.sender(), attempt).await?;
        tx.commit().await?;
    }
}

//! Reading the mailbox.

use chrono::{TimeDelta, Utc};
use db::{mailboxes::MailboxState, received_emails::NewReceivedEmail};
use domain::ticket_emails::IncomingOutcome;
use integrations::mail::{FetchedEmail, MailboxPosition};

use super::handle_email::handle_email;
use crate::{AppContext, ServiceResult};

/// How long one message can hold up the others. What fails is mostly the database
/// or the file storage, and those come back.
const PATIENCE: TimeDelta = TimeDelta::hours(1);

/// Reads new messages and turns them into tickets and answers. Runs on a timer, so
/// there is nobody whose permission could be checked. Does nothing if no mailbox is
/// set up.
///
/// Several copies of the program can run this: one works, the others skip their
/// turn.
pub async fn receive_emails(ctx: &AppContext) -> ServiceResult<()> {
    let Some(inbox) = &ctx.inbox else {
        return Ok(());
    };
    let name = inbox.name();
    let mut turn = ctx.pool.begin().await?;
    if !db::mailboxes::try_lock(&mut turn).await? {
        return Ok(());
    }
    let mut conn = ctx.pool.acquire().await?;
    loop {
        let state = db::mailboxes::find(&mut conn, name).await?;
        let fetched = match inbox.fetch(position_of(&state)).await {
            Ok(fetched) => fetched,
            Err(error) => {
                tracing::warn!(%error, "the mailbox cannot be read");
                let reason = &error.reason;
                db::mailboxes::note_problem(&mut conn, name, reason, false).await?;
                break;
            }
        };
        let position = fetched.position;
        if fetched.emails.is_empty() {
            db::mailboxes::move_on(&mut conn, name, position.validity, position.last).await?;
            break;
        }
        for message in fetched.emails {
            let position = message.position;
            let Err(error) = handle(ctx, name, message).await else {
                continue;
            };
            tracing::error!(%error, "an email could not be handled");
            let stuck_since = state.stuck_since.unwrap_or_else(Utc::now);
            if Utc::now() - stuck_since < PATIENCE {
                let problem = "An email could not be handled. It is tried again.";
                db::mailboxes::note_problem(&mut conn, name, problem, true).await?;
                return Ok(());
            }
            give_up(ctx, name, position).await?;
        }
    }
    turn.commit().await?;
    Ok(())
}

fn position_of(state: &MailboxState) -> Option<MailboxPosition> {
    Some(MailboxPosition {
        validity: u32::try_from(state.uid_validity?).ok()?,
        last: u32::try_from(state.last_uid?).ok()?,
    })
}

/// Handles one message and notes that it is done, in one transaction.
async fn handle(ctx: &AppContext, mailbox: &str, message: FetchedEmail) -> ServiceResult<()> {
    let MailboxPosition { validity, last } = message.position;
    let Some(email) = message.email else {
        return give_up(ctx, mailbox, message.position).await;
    };
    let mut tx = ctx.pool.begin().await?;
    handle_email(ctx, &mut tx, email).await?;
    db::mailboxes::move_on(&mut tx, mailbox, validity, last).await?;
    tx.commit().await?;
    Ok(())
}

/// Leaves a message alone. It stays in the mailbox, and administrators see that
/// there was one.
async fn give_up(
    ctx: &AppContext,
    mailbox: &str,
    MailboxPosition { validity, last }: MailboxPosition,
) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let unknown = NewReceivedEmail::default();
    let id = db::received_emails::insert(&mut tx, unknown, IncomingOutcome::Unreadable).await?;
    db::mail_logs::copy_received_email(&mut tx, id).await?;
    db::mailboxes::move_on(&mut tx, mailbox, validity, last).await?;
    tx.commit().await?;
    Ok(())
}

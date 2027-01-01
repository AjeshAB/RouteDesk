//! Seeing whether emails go out and come in.

use domain::{
    access::{Actor, catalogue::tickets},
    ticket_emails::MailStatus,
};

use crate::{AppContext, ServiceResult};

/// Says which mail server and mailbox are set up, and whether they work.
pub async fn get_mail_status(ctx: &AppContext, actor: &Actor) -> ServiceResult<MailStatus> {
    actor.require(tickets::CONFIGURE)?;
    let mut conn = ctx.pool.acquire().await?;
    let backlog = db::ticket_emails::count_backlog(&mut conn).await?;
    let inbox = ctx.inbox.as_ref().map(|inbox| inbox.name().to_owned());
    let mailbox = match &inbox {
        Some(name) => db::mailboxes::find(&mut conn, name).await?,
        None => Default::default(),
    };
    Ok(MailStatus {
        sender: ctx.mailer.sender().map(str::to_owned),
        inbox,
        read_at: mailbox.read_at,
        inbox_problem: mailbox.problem,
        waiting: backlog.waiting,
        sending_problem: backlog.problem,
        failed: backlog.failed,
    })
}

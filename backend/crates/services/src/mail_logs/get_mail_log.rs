//! Looking at one line of the mail log.

use domain::{
    access::{Actor, catalogue::mail_logs},
    mail_logs::MailLog,
    shared::DomainError,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult};

/// Finds one email that was sent or read.
pub async fn get_mail_log(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<MailLog> {
    actor.require(mail_logs::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    db::mail_logs::find(&mut conn, id)
        .await?
        .ok_or_else(|| DomainError::NotFound("The email").into())
}

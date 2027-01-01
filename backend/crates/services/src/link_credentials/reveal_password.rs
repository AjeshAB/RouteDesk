//! Showing a stored password.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{load_credential, require_staff};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Decrypts the password of a login and records who looked.
///
/// The record is stored before the password is returned, so nobody can look
/// without leaving a trace.
pub async fn reveal_password(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<String> {
    actor.require(links::VIEW)?;
    require_staff(actor)?;
    let mut tx = ctx.pool.begin().await?;
    let credential = load_credential(&mut tx, actor, id).await?;
    actor.require(credential.kind.reveal_permission())?;
    let ciphertext = db::link_credentials::find_ciphertext(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The password"))?;
    let password = ctx.secret_box.decrypt(&ciphertext, id.as_bytes())?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, credential.link_id),
        ChangeAction::PasswordRevealed,
        Changes::default().initial("login", &credential.name),
    )
    .await?;
    tx.commit().await?;
    Ok(password)
}

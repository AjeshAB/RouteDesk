//! Helpers for the services of logins.

use domain::{
    access::Actor,
    change_log::Changes,
    links::{Credential, CredentialInput, PasswordChange},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{AppContext, ServiceResult, links::load_link};

/// Keeps customers out. The logins of a link are for staff.
pub(super) fn require_staff(actor: &Actor) -> Result<(), DomainError> {
    if actor.is_customer() {
        return Err(DomainError::Forbidden(
            "You do not have permission to do this.".to_owned(),
        ));
    }
    Ok(())
}

/// Loads a login, if the person can see its link.
pub(super) async fn load_credential(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Credential> {
    let credential = db::link_credentials::find(conn, id)
        .await?
        .ok_or(DomainError::NotFound("The login"))?;
    load_link(conn, actor, credential.link_id).await?;
    Ok(credential)
}

/// Encrypts and stores a new password, or removes the current one.
///
/// Returns whether there was anything to do.
pub(super) async fn store_password(
    conn: &mut PgConnection,
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: &CredentialInput,
) -> ServiceResult<bool> {
    let ciphertext = match input.password_change() {
        PasswordChange::Keep => return Ok(false),
        PasswordChange::Remove => None,
        PasswordChange::Replace(password) => {
            Some(ctx.secret_box.encrypt(&password, id.as_bytes())?)
        }
    };
    db::link_credentials::add_password(
        conn,
        id,
        ciphertext.as_deref(),
        ctx.secret_box.key_id(),
        actor.user_id,
    )
    .await?;
    Ok(true)
}

/// What changed about a login. Says that its password changed, never what it is.
pub(super) fn changes_between(
    before: Option<&Credential>,
    after: Option<&Credential>,
    is_password_changed: bool,
) -> Changes {
    let name = before.or(after).map_or("", |login| login.name.as_str());
    let changes = Changes::between(before, after);
    let changes = if is_password_changed {
        changes.initial("password", &"changed")
    } else {
        changes
    };
    changes.labelled(&format!("Login {name}"))
}

//! Helpers for the services of contacts.

use domain::{
    access::Actor,
    contacts::Contact,
    shared::{DomainError, RecordOwner},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    shared::{OwnerAccess, require_owner},
};

/// Loads a contact that the person may change.
pub(super) async fn load_editable_contact(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<(Contact, RecordOwner)> {
    let (contact, owner) = db::contacts::find(conn, id)
        .await?
        .ok_or(DomainError::NotFound("The contact"))?;
    require_owner(conn, actor, owner, OwnerAccess::Edit).await?;
    Ok((contact, owner))
}

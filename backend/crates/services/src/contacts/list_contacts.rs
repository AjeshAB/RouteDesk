//! Listing the contacts of a record.

use domain::{access::Actor, contacts::Contact, shared::RecordOwner};

use crate::{
    AppContext, ServiceResult,
    shared::{OwnerAccess, require_owner},
};

/// Lists the contacts of a record. Customers get them without notes.
pub async fn list_contacts(
    ctx: &AppContext,
    actor: &Actor,
    owner: RecordOwner,
) -> ServiceResult<Vec<Contact>> {
    let mut conn = ctx.pool.acquire().await?;
    require_owner(&mut conn, actor, owner, OwnerAccess::View).await?;
    let mut contacts = db::contacts::list(&mut conn, owner).await?;
    if actor.is_customer() {
        for contact in &mut contacts {
            contact.notes = None;
        }
    }
    Ok(contacts)
}

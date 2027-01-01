//! Listing the contacts of a record.

use domain::{
    access::Actor,
    contacts::{Contact, ContactOwner},
};

use super::shared::{Access, require_owner};
use crate::{AppContext, ServiceResult};

/// Lists the contacts of a record. Customers get them without notes.
pub async fn list_contacts(
    ctx: &AppContext,
    actor: &Actor,
    owner: ContactOwner,
) -> ServiceResult<Vec<Contact>> {
    let mut conn = ctx.pool.acquire().await?;
    require_owner(&mut conn, actor, owner, Access::View).await?;
    let mut contacts = db::contacts::list(&mut conn, owner).await?;
    if actor.is_customer() {
        for contact in &mut contacts {
            contact.notes = None;
        }
    }
    Ok(contacts)
}

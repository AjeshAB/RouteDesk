//! Listing the files of a record.

use domain::{access::Actor, files::StoredFile, shared::RecordOwner};

use crate::{
    AppContext, ServiceResult,
    shared::{OwnerAccess, require_owner},
};

/// Lists the files of a record that are for this person, newest first. Customers
/// do not learn who uploaded them.
pub async fn list_files(
    ctx: &AppContext,
    actor: &Actor,
    owner: RecordOwner,
) -> ServiceResult<Vec<StoredFile>> {
    let mut conn = ctx.pool.acquire().await?;
    require_owner(&mut conn, actor, owner, OwnerAccess::View).await?;
    let mut files = db::files::list(&mut conn, owner).await?;
    files.retain(|file| file.audience.includes(actor));
    if actor.is_customer() {
        for file in &mut files {
            file.uploaded_by_name = None;
        }
    }
    Ok(files)
}

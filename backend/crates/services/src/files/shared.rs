//! Helpers for the services of files.

use domain::{
    access::Actor,
    change_log::EntityType,
    files::{FileAudience, StoredFile},
    shared::{DomainError, RecordOwner},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    shared::{OwnerAccess, history_of, require_owner},
};

/// Loads a file, if the person may see it or change it. A file that is not for
/// them counts as missing, so that they do not learn about it.
pub(super) async fn load_file(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
    access: OwnerAccess,
) -> ServiceResult<(StoredFile, RecordOwner)> {
    let missing = DomainError::NotFound("The file");
    let (file, owner) = db::files::find(conn, id).await?.ok_or(missing.clone())?;
    require_owner(conn, actor, owner, access).await?;
    if !file.audience.includes(actor) {
        return Err(missing.into());
    }
    Ok((file, owner))
}

/// The history in which a change to a file appears. Names of files about costs
/// are only for people who see costs.
pub(super) fn history_for(
    owner: RecordOwner,
    audiences: impl IntoIterator<Item = FileAudience>,
) -> (EntityType, Uuid) {
    if audiences
        .into_iter()
        .any(|audience| audience == FileAudience::Costs)
    {
        (EntityType::Cost, owner.id)
    } else {
        history_of(owner)
    }
}

/// The key of a file in the storage.
pub(super) fn storage_key(id: Uuid) -> String {
    format!("files/{id}")
}

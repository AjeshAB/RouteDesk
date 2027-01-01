//! Removing content that no record needs any more.

use super::shared::storage_key;
use crate::{AppContext, ServiceResult};

/// How many files one run removes. The next run takes the rest.
const BATCH: i64 = 100;

/// Removes the content of deleted files and failed uploads from the storage.
///
/// Called by a timer and not by a person, so there is no permission to check.
/// What cannot be removed now is tried again next time.
pub async fn remove_leftovers(ctx: &AppContext) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let mut gone = Vec::new();
    for id in db::file_removals::lock_due(&mut tx, BATCH).await? {
        match ctx.files.delete(&storage_key(id)).await {
            Ok(()) => gone.push(id),
            Err(error) => tracing::warn!(%id, %error, "a deleted file is still in the storage"),
        }
    }
    db::file_removals::finish(&mut tx, &gone).await?;
    tx.commit().await?;
    Ok(())
}

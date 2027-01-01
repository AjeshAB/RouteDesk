//! Opening a file.

use domain::{access::Actor, files::StoredFile};
use uuid::Uuid;

use super::shared::{load_file, storage_key};
use crate::{AppContext, ServiceResult, shared::OwnerAccess};

/// A file with its content.
pub struct FileContent {
    /// What is known about it.
    pub file: StoredFile,
    /// The content.
    pub content: Vec<u8>,
}

/// Reads a file from the storage.
pub async fn get_file_content(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<FileContent> {
    let (file, _) = {
        let mut conn = ctx.pool.acquire().await?;
        load_file(&mut conn, actor, id, OwnerAccess::View).await?
    };
    let content = ctx.files.get(&storage_key(id)).await?;
    Ok(FileContent { file, content })
}

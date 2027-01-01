//! Uploading a file.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes},
    files::{FileAudience, FileFormat, FileInput, StoredFile},
    lists::ListKey,
    shared::{DomainError, RecordOwner},
};
use uuid::Uuid;

use super::shared::{history_for, storage_key};
use crate::{
    AppContext, ServiceError, ServiceResult,
    shared::{OwnerAccess, load_choice, record_change, require_owner},
};

/// Adds a file to a record.
///
/// The content goes into the storage first. Should anything fail after that, a
/// note made before makes sure that it is removed again.
pub async fn create_file(
    ctx: &AppContext,
    actor: &Actor,
    owner: RecordOwner,
    input: FileInput,
    content: Vec<u8>,
) -> ServiceResult<StoredFile> {
    let id = Uuid::now_v7();
    let (format, input) = {
        let mut conn = ctx.pool.acquire().await?;
        require_owner(&mut conn, actor, owner, OwnerAccess::Add).await?;
        let (format, mut input) = check(input, &content)?;
        if actor.is_customer() {
            // They could not see it themselves otherwise.
            input.audience = FileAudience::Customer;
        } else if owner.kind.is_internal() {
            input.audience = FileAudience::Staff;
        }
        load_choice(&mut conn, "type_id", ListKey::FileType, input.type_id).await?;
        db::file_removals::plan(&mut conn, id).await?;
        (format, input)
    };
    let size_bytes = i64::try_from(content.len()).unwrap_or(i64::MAX);
    ctx.files
        .put(&storage_key(id), content, format.content_type())
        .await?;

    let mut tx = ctx.pool.begin().await?;
    // The record may be gone by now.
    require_owner(&mut tx, actor, owner, OwnerAccess::Add).await?;
    if !db::file_removals::cancel(&mut tx, id).await? {
        return Err(ServiceError::Internal("an upload took too long".to_owned()));
    }
    let new = db::files::NewFile {
        id,
        owner,
        format,
        size_bytes,
        uploaded_by: Some(actor.user_id),
    };
    db::files::insert(&mut tx, new, &input).await?;
    let (created, _) = db::files::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The file"))?;
    record_change(
        &mut tx,
        actor,
        history_for(owner, [created.audience]),
        ChangeAction::Updated,
        Changes::between(None, Some(&created)).labelled(&format!("File {}", created.name)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

/// Checks the content and what was said about it.
fn check(input: FileInput, content: &[u8]) -> Result<(FileFormat, FileInput), DomainError> {
    if content.is_empty() {
        return Err(DomainError::field("file", "This file is empty."));
    }
    let format = FileFormat::recognise(input.name.trim(), content).ok_or_else(|| {
        DomainError::field(
            "file",
            "This kind of file is not accepted, or its name does not match its content. \
             Use a picture (JPG, PNG, WebP, HEIC), PDF, Word (.docx), Excel (.xlsx), CSV or \
             text file.",
        )
    })?;
    Ok((format, input.checked(format)?))
}

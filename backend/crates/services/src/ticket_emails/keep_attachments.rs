//! Keeping the files that came with an email.

use domain::{
    change_log::{ChangeAction, Changes},
    files::{FileAudience, FileFormat, FileInput, MAX_FILE_BYTES},
    shared::{RecordOwner, RecordOwnerKind},
    tickets::TicketEntryInput,
};
use integrations::mail::Attachment;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    AppContext, ServiceError, ServiceResult,
    files::storage_key,
    shared::{Author, history_of, record_change},
};

/// Most files that are kept of one email.
const MOST: usize = 20;

/// Adds files to a ticket, and notes which ones were left out.
///
/// Like an upload, each is announced before it goes into the storage. Should the
/// transaction fail later, the announcement makes sure that it is removed again.
pub(super) async fn keep_attachments(
    ctx: &AppContext,
    conn: &mut PgConnection,
    author: Author<'_>,
    ticket_id: Uuid,
    files: Vec<Attachment>,
    audience: FileAudience,
) -> ServiceResult<()> {
    let owner = RecordOwner {
        kind: RecordOwnerKind::Ticket,
        id: ticket_id,
    };
    let mut left_out = Vec::new();
    for (index, file) in files.into_iter().enumerate() {
        let Attachment { name, content } = file;
        let format = FileFormat::recognise(&name, &content)
            .filter(|_| index < MOST && content.len() <= MAX_FILE_BYTES);
        let input = FileInput {
            name: name.clone(),
            type_id: None,
            audience,
            note: None,
        };
        let checked = format.and_then(|format| Some((format, input.checked(format).ok()?)));
        let Some((format, input)) = checked else {
            left_out.push(name);
            continue;
        };
        let id = Uuid::now_v7();
        db::file_removals::plan(&mut *ctx.pool.acquire().await?, id).await?;
        let size_bytes = i64::try_from(content.len()).unwrap_or(i64::MAX);
        ctx.files
            .put(&storage_key(id), content, format.content_type())
            .await?;
        if !db::file_removals::cancel(conn, id).await? {
            return Err(ServiceError::Internal("an upload took too long".to_owned()));
        }
        let new = db::files::NewFile {
            id,
            owner,
            format,
            size_bytes,
            uploaded_by: author.actor.map(|actor| actor.user_id),
        };
        db::files::insert(conn, new, &input).await?;
        let kept = db::files::find(conn, id).await?.map(|(file, _)| file);
        record_change(
            conn,
            author,
            history_of(owner),
            ChangeAction::Updated,
            Changes::between(None, kept.as_ref()).labelled(&format!("File {name}")),
        )
        .await?;
    }
    if !left_out.is_empty() {
        let note = TicketEntryInput::note(format!(
            "These files of the email were left out, because their kind or size is not \
             accepted: {}. They are still in the mailbox.",
            left_out.join(", ")
        ));
        let author = Author::ROUTEDESK.of_entry();
        db::ticket_entries::insert(conn, Uuid::now_v7(), ticket_id, author, &note).await?;
    }
    Ok(())
}

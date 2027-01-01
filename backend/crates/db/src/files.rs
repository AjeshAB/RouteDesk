//! The `files` table. The content itself is in the file storage.

use chrono::{DateTime, Utc};
use domain::{
    files::{FileFormat, FileInput, StoredFile},
    shared::{RecordOwner, RecordOwnerKind},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `files` row with the names of what it refers to.
struct FileRow {
    id: Uuid,
    project_id: Option<Uuid>,
    location_id: Option<Uuid>,
    isp_id: Option<Uuid>,
    link_id: Option<Uuid>,
    ticket_id: Option<Uuid>,
    isp_payment_id: Option<Uuid>,
    expense_id: Option<Uuid>,
    name: String,
    type_id: Option<Uuid>,
    type_name: Option<String>,
    audience: String,
    note: Option<String>,
    format: String,
    size_bytes: i64,
    uploaded_by_name: Option<String>,
    created_at: DateTime<Utc>,
}

impl FileRow {
    /// Splits a row into the file and its owner.
    fn into_parts(self) -> sqlx::Result<(StoredFile, RecordOwner)> {
        // A CHECK constraint makes sure that there is exactly one.
        let owner = RecordOwner::from_columns([
            (RecordOwnerKind::Project, self.project_id),
            (RecordOwnerKind::Location, self.location_id),
            (RecordOwnerKind::Isp, self.isp_id),
            (RecordOwnerKind::Link, self.link_id),
            (RecordOwnerKind::Ticket, self.ticket_id),
            (RecordOwnerKind::IspPayment, self.isp_payment_id),
            (RecordOwnerKind::Expense, self.expense_id),
        ])
        .ok_or_else(|| sqlx::Error::Decode("file without an owner".into()))?;
        let file = StoredFile {
            id: self.id,
            name: self.name,
            type_id: self.type_id,
            type_name: self.type_name,
            audience: parse_stored(&self.audience)?,
            note: self.note,
            format: parse_stored(&self.format)?,
            size_bytes: self.size_bytes,
            uploaded_by_name: self.uploaded_by_name,
            created_at: self.created_at,
        };
        Ok((file, owner))
    }
}

/// Lists the files of a record, newest first.
pub async fn list(conn: &mut PgConnection, owner: RecordOwner) -> sqlx::Result<Vec<StoredFile>> {
    select(conn, None, Some(owner))
        .await?
        .into_iter()
        .map(|row| row.into_parts().map(|(file, _)| file))
        .collect()
}

/// Loads one file and the record it belongs to.
pub async fn find(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<(StoredFile, RecordOwner)>> {
    select(conn, Some(id), None)
        .await?
        .pop()
        .map(FileRow::into_parts)
        .transpose()
}

/// Loads the file with this id, or the files of this record.
async fn select(
    conn: &mut PgConnection,
    id: Option<Uuid>,
    owner: Option<RecordOwner>,
) -> sqlx::Result<Vec<FileRow>> {
    let owner_id = |kind| owner.and_then(|owner| owner.id_if(kind));
    sqlx::query_as!(
        FileRow,
        r#"SELECT files.id, project_id, location_id, isp_id, link_id, ticket_id,
                  isp_payment_id, expense_id, name, type_id, list_options.label AS "type_name?", audience, note, format, size_bytes,
                  users.full_name AS "uploaded_by_name?", files.created_at
           FROM files
           LEFT JOIN list_options ON list_options.id = files.type_id
           LEFT JOIN users ON users.id = files.uploaded_by
           WHERE files.id = $1 OR project_id = $2 OR location_id = $3 OR isp_id = $4
              OR link_id = $5 OR ticket_id = $6 OR isp_payment_id = $7 OR expense_id = $8
           ORDER BY files.created_at DESC, files.id DESC"#,
        id,
        owner_id(RecordOwnerKind::Project),
        owner_id(RecordOwnerKind::Location),
        owner_id(RecordOwnerKind::Isp),
        owner_id(RecordOwnerKind::Link),
        owner_id(RecordOwnerKind::Ticket),
        owner_id(RecordOwnerKind::IspPayment),
        owner_id(RecordOwnerKind::Expense)
    )
    .fetch_all(conn)
    .await
}

/// What the program itself knows about a new file.
pub struct NewFile {
    /// Its id.
    pub id: Uuid,
    /// The record it belongs to.
    pub owner: RecordOwner,
    /// Its format.
    pub format: FileFormat,
    /// Size in bytes.
    pub size_bytes: i64,
    /// Who uploaded it. Empty for somebody without a login, who sent it by email.
    pub uploaded_by: Option<Uuid>,
}

/// Stores a new file.
pub async fn insert(conn: &mut PgConnection, new: NewFile, input: &FileInput) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO files
             (id, project_id, location_id, isp_id, link_id, ticket_id, isp_payment_id, expense_id,
              name, type_id, audience, note, format, size_bytes, uploaded_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
        new.id,
        new.owner.id_if(RecordOwnerKind::Project),
        new.owner.id_if(RecordOwnerKind::Location),
        new.owner.id_if(RecordOwnerKind::Isp),
        new.owner.id_if(RecordOwnerKind::Link),
        new.owner.id_if(RecordOwnerKind::Ticket),
        new.owner.id_if(RecordOwnerKind::IspPayment),
        new.owner.id_if(RecordOwnerKind::Expense),
        input.name,
        input.type_id,
        input.audience.as_str(),
        input.note,
        new.format.as_str(),
        new.size_bytes,
        new.uploaded_by
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed description.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &FileInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE files SET name = $2, type_id = $3, audience = $4, note = $5 WHERE id = $1",
        id,
        input.name,
        input.type_id,
        input.audience.as_str(),
        input.note
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a file. A trigger notes that its content has to go as well.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM files WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

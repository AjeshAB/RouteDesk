//! The `contacts` table.

use domain::contacts::{Contact, ContactInput, ContactOwner, ContactOwnerKind};
use sqlx::PgConnection;
use uuid::Uuid;

/// Lists the contacts of a record, in the order they were added.
pub async fn list(conn: &mut PgConnection, owner: ContactOwner) -> sqlx::Result<Vec<Contact>> {
    sqlx::query_as!(
        Contact,
        "SELECT id, name, purpose, job_title, phone, whatsapp, email, available, notes
         FROM contacts
         WHERE project_id = $1 OR location_id = $2 OR isp_id = $3 OR link_id = $4
         ORDER BY created_at, id",
        owner.id_if(ContactOwnerKind::Project),
        owner.id_if(ContactOwnerKind::Location),
        owner.id_if(ContactOwnerKind::Isp),
        owner.id_if(ContactOwnerKind::Link)
    )
    .fetch_all(conn)
    .await
}

/// Loads one contact and the record it belongs to.
pub async fn find(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<(Contact, ContactOwner)>> {
    let row = sqlx::query!(
        "SELECT id, name, purpose, job_title, phone, whatsapp, email, available, notes,
                project_id, location_id, isp_id, link_id
         FROM contacts WHERE id = $1",
        id
    )
    .fetch_optional(conn)
    .await?;
    let Some(row) = row else { return Ok(None) };

    // A CHECK constraint makes sure that exactly one of these is filled in.
    let (kind, owner_id) = [
        (ContactOwnerKind::Project, row.project_id),
        (ContactOwnerKind::Location, row.location_id),
        (ContactOwnerKind::Isp, row.isp_id),
        (ContactOwnerKind::Link, row.link_id),
    ]
    .into_iter()
    .find_map(|(kind, id)| Some((kind, id?)))
    .ok_or_else(|| sqlx::Error::Decode("contact without an owner".into()))?;

    let contact = Contact {
        id: row.id,
        name: row.name,
        purpose: row.purpose,
        job_title: row.job_title,
        phone: row.phone,
        whatsapp: row.whatsapp,
        email: row.email,
        available: row.available,
        notes: row.notes,
    };
    Ok(Some((contact, ContactOwner { kind, id: owner_id })))
}

/// Stores a new contact.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    owner: ContactOwner,
    input: &ContactInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO contacts
             (id, project_id, location_id, isp_id, link_id, name, purpose, job_title, phone,
              whatsapp, email, available, notes)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        id,
        owner.id_if(ContactOwnerKind::Project),
        owner.id_if(ContactOwnerKind::Location),
        owner.id_if(ContactOwnerKind::Isp),
        owner.id_if(ContactOwnerKind::Link),
        input.name,
        input.purpose,
        input.job_title,
        input.phone,
        input.whatsapp,
        input.email,
        input.available,
        input.notes
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed contact.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &ContactInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE contacts
         SET name = $2, purpose = $3, job_title = $4, phone = $5, whatsapp = $6, email = $7,
             available = $8, notes = $9
         WHERE id = $1",
        id,
        input.name,
        input.purpose,
        input.job_title,
        input.phone,
        input.whatsapp,
        input.email,
        input.available,
        input.notes
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a contact.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM contacts WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

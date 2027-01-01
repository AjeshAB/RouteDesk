//! Who is behind an email address: a login or a contact.

use domain::ticket_emails::EmailContact;
use sqlx::PgConnection;
use uuid::Uuid;

/// What is known about an address.
#[derive(Debug)]
pub struct KnownSender {
    /// The login with this address, if it is active.
    pub user_id: Option<Uuid>,
    /// The projects that the address belongs to: those of the login, or else those
    /// that have it as a contact.
    pub project_ids: Vec<Uuid>,
    /// Whether it is a contact of anything, also of an ISP.
    pub is_contact: bool,
}

/// Looks up an address, which has to be in small letters.
pub async fn find(conn: &mut PgConnection, address: &str) -> sqlx::Result<KnownSender> {
    let user_id = sqlx::query_scalar!(
        "SELECT id FROM users WHERE email = $1 AND is_active",
        address
    )
    .fetch_optional(&mut *conn)
    .await?;
    let contacts = sqlx::query_scalar!(
        "SELECT coalesce(contacts.project_id, locations.project_id, sites.project_id)
         FROM contacts
         LEFT JOIN locations ON locations.id = contacts.location_id
         LEFT JOIN links ON links.id = contacts.link_id
         LEFT JOIN locations AS sites ON sites.id = links.location_id
         WHERE lower(contacts.email) = $1",
        address
    )
    .fetch_all(&mut *conn)
    .await?;
    let is_contact = !contacts.is_empty();
    let mut project_ids: Vec<_> = match user_id {
        Some(id) => {
            sqlx::query_scalar!(
                "SELECT project_id FROM user_projects WHERE user_id = $1",
                id
            )
            .fetch_all(conn)
            .await?
        }
        None => contacts.into_iter().flatten().collect(),
    };
    project_ids.sort_unstable();
    project_ids.dedup();
    Ok(KnownSender {
        user_id,
        project_ids,
        is_contact,
    })
}

/// Lists the customer logins and contacts of a project, by name. Each address
/// appears once.
pub async fn list_of_project(
    conn: &mut PgConnection,
    project_id: Uuid,
) -> sqlx::Result<Vec<EmailContact>> {
    sqlx::query_as!(
        EmailContact,
        r#"SELECT name AS "name!", address AS "address!" FROM (
               SELECT DISTINCT ON (address) name, address FROM (
                   SELECT full_name AS name, email AS address, 1 AS rank
                   FROM users JOIN user_projects ON user_projects.user_id = users.id
                   WHERE user_projects.project_id = $1 AND users.is_active
                   UNION ALL
                   SELECT contacts.name, lower(contacts.email), 2
                   FROM contacts
                   LEFT JOIN locations ON locations.id = contacts.location_id
                   LEFT JOIN links ON links.id = contacts.link_id
                   LEFT JOIN locations AS sites ON sites.id = links.location_id
                   WHERE contacts.email IS NOT NULL
                     AND $1 IN (contacts.project_id, locations.project_id, sites.project_id)
               ) AS every
               ORDER BY address, rank
           ) AS people
           ORDER BY lower(name), address"#,
        project_id
    )
    .fetch_all(conn)
    .await
}

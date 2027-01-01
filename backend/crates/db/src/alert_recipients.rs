//! Finding the people that an alert rule names.

use domain::alerts::{AlertRecipients, AlertTarget, RecipientOption, RecipientOptions};
use sqlx::PgConnection;
use uuid::Uuid;

/// A member of staff who is told.
#[derive(Debug)]
pub struct StaffRecipient {
    /// User id.
    pub id: Uuid,
    /// Email address.
    pub email: String,
}

/// Lists the active staff whom an alert is for: those it names itself, and those
/// that the rule chooses by name, by role or by what they do with its ticket.
pub async fn staff(
    conn: &mut PgConnection,
    recipients: &AlertRecipients,
    ticket_id: Option<Uuid>,
    user_ids: &[Uuid],
) -> sqlx::Result<Vec<StaffRecipient>> {
    sqlx::query_as!(
        StaffRecipient,
        "WITH chosen AS (
             SELECT unnest($1::uuid[] || $4::uuid[]) AS user_id
             UNION
             SELECT user_id FROM user_access_roles WHERE role_id = ANY ($2)
             UNION
             SELECT user_id FROM ticket_assignees WHERE ticket_id = $3 AND $5
             UNION
             SELECT user_id FROM ticket_watchers WHERE ticket_id = $3 AND $6
             UNION
             SELECT members.user_id FROM tickets
             JOIN team_members AS members
                 ON members.team_id = tickets.team_id AND members.position = 'lead'
             WHERE tickets.id = $3
               AND ($7 OR $5 AND NOT EXISTS (
                   SELECT 1 FROM ticket_assignees WHERE ticket_id = tickets.id))
         )
         SELECT users.id, users.email FROM users
         WHERE users.is_active AND users.id IN (SELECT user_id FROM chosen)
           AND EXISTS (
             SELECT 1 FROM user_access_roles AS held JOIN roles ON roles.id = held.role_id
             WHERE held.user_id = users.id AND roles.portal = 'operations')",
        &recipients.user_ids,
        &recipients.role_ids,
        ticket_id,
        user_ids,
        recipients.ticket_assignees,
        recipients.ticket_followers,
        recipients.ticket_leads
    )
    .fetch_all(conn)
    .await
}

/// Lists the addresses of the chosen contacts of what the alert is about, and
/// those to which its invoice goes.
pub async fn customer_emails(
    conn: &mut PgConnection,
    recipients: &AlertRecipients,
    target: AlertTarget,
    invoice_id: Option<Uuid>,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"SELECT lower(email) AS "email!" FROM contacts
           WHERE email IS NOT NULL
             AND (project_id = $1 OR location_id = $2 OR link_id = $3)
             AND EXISTS (SELECT 1 FROM unnest($4::text[]) AS word
                         WHERE strpos(lower(purpose), lower(word)) > 0)
           UNION
           SELECT lower(unnest(billing_profiles.invoice_emails)) FROM invoices
           JOIN billing_profiles ON billing_profiles.id = invoices.billing_profile_id
           WHERE $6 AND invoices.id = $5"#,
        target.project_id,
        target.location_id,
        target.link_id,
        &recipients.contact_purposes,
        invoice_id,
        recipients.invoice_emails
    )
    .fetch_all(conn)
    .await
}

/// Lists the staff and staff roles that a rule can name.
pub async fn options(conn: &mut PgConnection) -> sqlx::Result<RecipientOptions> {
    let roles = sqlx::query_as!(
        RecipientOption,
        "SELECT id, name FROM roles WHERE portal = 'operations' ORDER BY lower(name)"
    )
    .fetch_all(&mut *conn)
    .await?;
    let users = sqlx::query_as!(
        RecipientOption,
        "SELECT id, full_name AS name FROM users
         WHERE is_active AND EXISTS (
             SELECT 1 FROM user_access_roles AS held JOIN roles ON roles.id = held.role_id
             WHERE held.user_id = users.id AND roles.portal = 'operations')
         ORDER BY lower(full_name), id"
    )
    .fetch_all(conn)
    .await?;
    Ok(RecipientOptions { roles, users })
}

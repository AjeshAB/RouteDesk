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

/// Lists the active staff among the chosen users and roles.
pub async fn staff(
    conn: &mut PgConnection,
    recipients: &AlertRecipients,
) -> sqlx::Result<Vec<StaffRecipient>> {
    sqlx::query_as!(
        StaffRecipient,
        "SELECT users.id, users.email FROM users
         WHERE users.is_active AND EXISTS (
             SELECT 1 FROM user_access_roles AS held JOIN roles ON roles.id = held.role_id
             WHERE held.user_id = users.id AND roles.portal = 'operations'
               AND (users.id = ANY ($1) OR roles.id = ANY ($2)))",
        &recipients.user_ids,
        &recipients.role_ids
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

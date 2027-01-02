//! The `received_emails` table: what became of each email that came in.

use chrono::{DateTime, Utc};
use domain::ticket_emails::{IncomingOutcome, ReceivedEmail};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// An email to remember.
#[derive(Debug, Default)]
pub struct NewReceivedEmail<'a> {
    /// Its `Message-ID`.
    pub message_id: Option<&'a str>,
    /// Address of the sender.
    pub address: Option<&'a str>,
    /// Its subject.
    pub subject: Option<&'a str>,
    /// The ticket that it is in.
    pub ticket_id: Option<Uuid>,
}

/// Remembers an email, and returns its id.
pub async fn insert(
    conn: &mut PgConnection,
    new: NewReceivedEmail<'_>,
    outcome: IncomingOutcome,
) -> sqlx::Result<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO received_emails (id, message_id, address, subject, outcome, ticket_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        new.message_id,
        new.address,
        new.subject,
        outcome.as_str(),
        new.ticket_id
    )
    .execute(conn)
    .await?;
    Ok(id)
}

/// Whether an email was read before.
pub async fn is_known(conn: &mut PgConnection, message_id: &str) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM received_emails WHERE message_id = $1) AS "exists!""#,
        message_id
    )
    .fetch_one(conn)
    .await
}

/// Finds the ticket of the newest of these emails. People also answer their own
/// emails, or those of a colleague.
pub async fn find_ticket(
    conn: &mut PgConnection,
    message_ids: &[String],
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        r#"SELECT ticket_id AS "ticket_id!" FROM received_emails
           WHERE message_id = ANY ($1) AND ticket_id IS NOT NULL
           ORDER BY received_at DESC LIMIT 1"#,
        message_ids
    )
    .fetch_optional(conn)
    .await
}

/// Counts the tickets that somebody raised by email in the last hour.
pub async fn count_recent_tickets(conn: &mut PgConnection, address: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM received_emails
           WHERE address = $1 AND outcome = 'ticket'
             AND received_at > now() - INTERVAL '1 hour'"#,
        address
    )
    .fetch_one(conn)
    .await
}

/// Lists the latest emails, newest first.
pub async fn list_latest(conn: &mut PgConnection, most: i64) -> sqlx::Result<Vec<ReceivedEmail>> {
    struct Row {
        id: Uuid,
        address: Option<String>,
        subject: Option<String>,
        received_at: DateTime<Utc>,
        outcome: String,
        ticket_id: Option<Uuid>,
        ticket_code: Option<String>,
    }
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT received_emails.id, address, received_emails.subject, received_at, outcome,
                  ticket_id, tickets.code AS "ticket_code?"
           FROM received_emails
           LEFT JOIN tickets ON tickets.id = ticket_id
           ORDER BY received_at DESC LIMIT $1"#,
        most
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(ReceivedEmail {
                id: row.id,
                address: row.address,
                subject: row.subject,
                received_at: row.received_at,
                outcome: parse_stored(&row.outcome)?,
                ticket_id: row.ticket_id,
                ticket_code: row.ticket_code,
            })
        })
        .collect()
}

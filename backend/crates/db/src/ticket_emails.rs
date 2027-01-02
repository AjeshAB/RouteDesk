//! The `ticket_emails` table: emails about tickets on their way out.

use domain::ticket_emails::TicketEmailEvent;
use sqlx::PgConnection;
use uuid::Uuid;

/// How often an email is tried before it is given up. The time in between doubles,
/// so this takes about 17 hours.
const MAX_TRIES: i32 = 10;

/// An email to write down.
#[derive(Debug)]
pub struct NewTicketEmail<'a> {
    /// The ticket that it is about.
    pub ticket_id: Uuid,
    /// The answer that it carries.
    pub entry_id: Option<Uuid>,
    /// Why it is sent.
    pub event: TicketEmailEvent,
    /// Who gets it.
    pub reader: &'a EmailReader,
    /// Its subject.
    pub subject: &'a str,
    /// Its text.
    pub body: &'a str,
}

/// Somebody who can get an email about a ticket.
#[derive(Debug)]
pub struct EmailReader {
    /// Their address.
    pub address: String,
    /// Whether they can open the ticket in the customer portal.
    pub has_page: bool,
}

/// An email that has to go out.
#[derive(Debug)]
pub struct WaitingTicketEmail {
    /// Its id.
    pub id: Uuid,
    /// The ticket that it is about.
    pub ticket_id: Uuid,
    /// Code of that ticket.
    pub ticket_code: String,
    /// Where it goes.
    pub address: String,
    /// Its subject.
    pub subject: String,
    /// Its text.
    pub body: String,
    /// Whether a person wrote it.
    pub is_answer: bool,
    /// Whether the reader can open the ticket in the customer portal.
    pub has_page: bool,
}

/// Picks those of the addresses that may get emails about a ticket. Customer logins
/// lose them together with their account or their project. An address without a
/// login belongs to somebody who wrote to us, or whom staff added.
pub async fn list_readers(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    addresses: &[String],
) -> sqlx::Result<Vec<EmailReader>> {
    sqlx::query_as!(
        EmailReader,
        r#"SELECT given.address AS "address!",
                  tickets.is_for_customer AND user_projects.user_id IS NOT NULL AS "has_page!"
           FROM unnest($2::text[]) AS given (address)
           JOIN tickets ON tickets.id = $1
           LEFT JOIN users ON users.email = given.address
           LEFT JOIN user_projects ON user_projects.user_id = users.id
                                  AND user_projects.project_id = tickets.project_id
           WHERE users.id IS NULL
              OR users.is_active AND (
                  user_projects.user_id IS NOT NULL
                  OR tickets.project_id IS NULL
                  OR NOT EXISTS (
                      SELECT 1 FROM user_access_roles
                      JOIN roles ON roles.id = user_access_roles.role_id
                      WHERE user_access_roles.user_id = users.id AND roles.portal = 'customer'))"#,
        ticket_id,
        addresses
    )
    .fetch_all(conn)
    .await
}

/// Writes down that an email has to be sent, and returns its id.
pub async fn insert(conn: &mut PgConnection, new: NewTicketEmail<'_>) -> sqlx::Result<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO ticket_emails
             (id, ticket_id, entry_id, event, address, subject, body, has_page)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        id,
        new.ticket_id,
        new.entry_id,
        new.event.as_str(),
        new.reader.address,
        new.subject,
        new.body,
        new.reader.has_page
    )
    .execute(conn)
    .await?;
    Ok(id)
}

/// Takes one email that waits and counts the try. It stays locked until the
/// transaction ends, so that no other copy of the program sends it as well.
pub async fn take_waiting(conn: &mut PgConnection) -> sqlx::Result<Option<WaitingTicketEmail>> {
    sqlx::query_as!(
        WaitingTicketEmail,
        r#"UPDATE ticket_emails
           SET tries = tries + 1, next_try_at = now() + make_interval(mins => 1 << tries)
           FROM tickets
           WHERE tickets.id = ticket_emails.ticket_id AND ticket_emails.id = (
               SELECT id FROM ticket_emails
               WHERE sent_at IS NULL AND failed_at IS NULL AND next_try_at <= now()
               ORDER BY created_at, id LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING ticket_emails.id, ticket_emails.ticket_id, tickets.code AS ticket_code,
                     address, ticket_emails.subject, body, event = 'replied' AS "is_answer!",
                     has_page"#
    )
    .fetch_optional(conn)
    .await
}

/// Notes that an email was handed over.
pub async fn mark_sent(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_emails SET sent_at = now(), problem = NULL WHERE id = $1",
        id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes why an email could not be sent. It is given up after many tries, or if
/// trying again is pointless. Returns whether it was given up.
pub async fn note_problem(
    conn: &mut PgConnection,
    id: Uuid,
    problem: &str,
    is_final: bool,
) -> sqlx::Result<bool> {
    let given_up = sqlx::query_scalar!(
        r#"UPDATE ticket_emails
           SET problem = $2, failed_at = CASE WHEN $3 OR tries >= $4 THEN now() END
           WHERE id = $1
           RETURNING failed_at IS NOT NULL AS "given_up!""#,
        id,
        problem,
        is_final,
        MAX_TRIES
    )
    .fetch_optional(conn)
    .await?;
    Ok(given_up.unwrap_or(true))
}

/// Lists the `Message-ID`s of what one person and we wrote to each other about a
/// ticket before, oldest first. `domain` is the part of ours after the `@`.
pub async fn list_earlier_ids(
    conn: &mut PgConnection,
    email: &WaitingTicketEmail,
    domain: &str,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"SELECT message_id AS "message_id!" FROM (
               SELECT message_id, received_at AS at FROM received_emails
               WHERE ticket_id = $1 AND address = $2 AND message_id IS NOT NULL
               UNION ALL
               SELECT '<' || id || '@' || $4 || '>', sent_at FROM ticket_emails
               WHERE ticket_id = $1 AND address = $2 AND id <> $3 AND sent_at IS NOT NULL
               ORDER BY at DESC LIMIT 10
           ) AS latest
           ORDER BY at"#,
        email.ticket_id,
        email.address,
        email.id,
        domain
    )
    .fetch_all(conn)
    .await
}

/// Finds the ticket of the newest of these emails.
pub async fn find_ticket(conn: &mut PgConnection, ids: &[Uuid]) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT ticket_id FROM ticket_emails WHERE id = ANY ($1)
         ORDER BY created_at DESC LIMIT 1",
        ids
    )
    .fetch_optional(conn)
    .await
}

/// How many emails wait or were given up, and the latest problem.
#[derive(Debug)]
pub struct Backlog {
    /// Emails that wait.
    pub waiting: i64,
    /// Why the last of them could not be sent yet.
    pub problem: Option<String>,
    /// Emails that were given up in the last 7 days.
    pub failed: i64,
}

/// Counts what has not gone out.
pub async fn count_backlog(conn: &mut PgConnection) -> sqlx::Result<Backlog> {
    sqlx::query_as!(
        Backlog,
        r#"SELECT count(*) FILTER (WHERE failed_at IS NULL) AS "waiting!",
                  count(*) FILTER (WHERE failed_at > now() - INTERVAL '7 days') AS "failed!",
                  (array_agg(problem ORDER BY created_at DESC)
                      FILTER (WHERE failed_at IS NULL AND problem IS NOT NULL))[1] AS problem
           FROM ticket_emails WHERE sent_at IS NULL"#
    )
    .fetch_one(conn)
    .await
}

/// Drops what waits for anybody but these addresses, and returns their ids.
pub async fn drop_waiting(
    conn: &mut PgConnection,
    ticket_id: Uuid,
    addresses: &[String],
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "DELETE FROM ticket_emails
         WHERE ticket_id = $1 AND sent_at IS NULL AND failed_at IS NULL
           AND address <> ALL ($2)
         RETURNING id",
        ticket_id,
        addresses
    )
    .fetch_all(conn)
    .await
}

//! The `mailboxes` table: how far each mailbox was read.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

/// How far a mailbox was read, and whether that works.
#[derive(Debug, Default)]
pub struct MailboxState {
    /// The numbering of its messages. Empty until it was reached once.
    pub uid_validity: Option<i64>,
    /// Number of the last message that was read.
    pub last_uid: Option<i64>,
    /// When it was last read without a problem.
    pub read_at: Option<DateTime<Utc>>,
    /// Why it cannot be read at the moment.
    pub problem: Option<String>,
    /// Since when the next message cannot be handled.
    pub stuck_since: Option<DateTime<Utc>>,
}

/// Lets one copy of the program read at a time. Returns `false` if another one is
/// busy. Lasts until the transaction ends.
pub async fn try_lock(conn: &mut PgConnection) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT pg_try_advisory_xact_lock(hashtext('routedesk mailbox')) AS "is_free!""#
    )
    .fetch_one(conn)
    .await
}

/// Loads the state of a mailbox. One that is new has an empty state.
pub async fn find(conn: &mut PgConnection, name: &str) -> sqlx::Result<MailboxState> {
    let found = sqlx::query_as!(
        MailboxState,
        "SELECT uid_validity, last_uid, read_at, problem, stuck_since
         FROM mailboxes WHERE name = $1",
        name
    )
    .fetch_optional(conn)
    .await?;
    Ok(found.unwrap_or_default())
}

/// Notes that everything up to a message is done.
pub async fn move_on(
    conn: &mut PgConnection,
    name: &str,
    uid_validity: u32,
    last_uid: u32,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO mailboxes (name, uid_validity, last_uid, read_at) VALUES ($1, $2, $3, now())
         ON CONFLICT (name) DO UPDATE
         SET uid_validity = excluded.uid_validity, last_uid = excluded.last_uid,
             read_at = excluded.read_at, problem = NULL, stuck_since = NULL",
        name,
        i64::from(uid_validity),
        i64::from(last_uid)
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes why a mailbox cannot be read, and whether the next message is the reason.
pub async fn note_problem(
    conn: &mut PgConnection,
    name: &str,
    problem: &str,
    is_stuck: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO mailboxes (name, problem, stuck_since)
         VALUES ($1, $2, CASE WHEN $3 THEN now() END)
         ON CONFLICT (name) DO UPDATE
         SET problem = excluded.problem,
             stuck_since = CASE WHEN $3 THEN coalesce(mailboxes.stuck_since, now()) END",
        name,
        problem,
        is_stuck
    )
    .execute(conn)
    .await?;
    Ok(())
}

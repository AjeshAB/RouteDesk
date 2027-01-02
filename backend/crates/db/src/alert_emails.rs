//! The `alert_emails` table: messages on their way.

use sqlx::PgConnection;
use uuid::Uuid;

/// How often a message is tried before it is given up. The time in between doubles,
/// so this takes about 17 hours.
const MAX_TRIES: i32 = 10;

/// A message that has to go out.
#[derive(Debug)]
pub struct WaitingEmail {
    /// Its id.
    pub id: Uuid,
    /// Where it goes.
    pub address: String,
    /// Title of the alert.
    pub subject: String,
    /// Text of the alert.
    pub message: String,
}

/// Writes down that an alert has to be sent to these addresses.
pub async fn insert(
    conn: &mut PgConnection,
    alert_id: Uuid,
    addresses: &[String],
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO alert_emails (id, alert_id, address)
         SELECT gen_random_uuid(), $1, unnest($2::text[])",
        alert_id,
        addresses
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Takes the messages that wait, oldest first, and counts the try. They stay
/// locked until the transaction ends, so that no other copy of the program sends
/// them as well.
pub async fn take_waiting(conn: &mut PgConnection, most: i64) -> sqlx::Result<Vec<WaitingEmail>> {
    sqlx::query_as!(
        WaitingEmail,
        "UPDATE alert_emails
         SET tries = tries + 1, next_try_at = now() + make_interval(mins => 1 << tries)
         FROM alerts
         WHERE alerts.id = alert_emails.alert_id AND alert_emails.id IN (
             SELECT id FROM alert_emails WHERE sent_at IS NULL AND tries < $1 AND next_try_at <= now()
             ORDER BY created_at, id LIMIT $2 FOR UPDATE SKIP LOCKED)
         RETURNING alert_emails.id, address, subject, message",
        MAX_TRIES,
        most
    )
    .fetch_all(conn)
    .await
}

/// Notes that a message could not be sent. One that the mail server refused for
/// good is not tried again. Returns whether it was given up.
pub async fn note_problem(conn: &mut PgConnection, id: Uuid, is_final: bool) -> sqlx::Result<bool> {
    let given_up = sqlx::query_scalar!(
        r#"UPDATE alert_emails
           SET tries = CASE WHEN $2 THEN greatest(tries, $3) ELSE tries END
           WHERE id = $1
           RETURNING tries >= $3 AS "given_up!""#,
        id,
        is_final,
        MAX_TRIES
    )
    .fetch_optional(conn)
    .await?;
    Ok(given_up.unwrap_or(true))
}

/// Notes that a message was handed over.
pub async fn mark_sent(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE alert_emails SET sent_at = now() WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

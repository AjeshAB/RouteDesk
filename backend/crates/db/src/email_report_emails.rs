//! The `email_report_runs` and `email_report_emails` tables: reports that were
//! written, and their way to each address.

use sqlx::PgConnection;
use uuid::Uuid;

/// How often an email is tried before it is given up. The time in between doubles,
/// so this takes about 17 hours.
const MAX_TRIES: i32 = 10;

/// A report that was written.
#[derive(Debug)]
pub struct NewReportRun<'a> {
    /// The report.
    pub report_id: Uuid,
    /// Subject of the email.
    pub subject: &'a str,
    /// Its text.
    pub plain: &'a str,
    /// The same with a layout.
    pub html: &'a str,
}

/// An email that has to go out.
#[derive(Debug)]
pub struct WaitingReportEmail {
    /// Its id.
    pub id: Uuid,
    /// Where it goes.
    pub address: String,
    /// Its subject.
    pub subject: String,
    /// Its text.
    pub plain: String,
    /// The same with a layout.
    pub html: String,
}

/// Writes down a report and that it has to be sent to these addresses. Returns the
/// id of the run.
pub async fn insert(
    conn: &mut PgConnection,
    new: NewReportRun<'_>,
    addresses: &[String],
) -> sqlx::Result<Uuid> {
    let run_id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO email_report_runs (id, report_id, subject, plain, html)
         VALUES ($1, $2, $3, $4, $5)",
        run_id,
        new.report_id,
        new.subject,
        new.plain,
        new.html
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO email_report_emails (id, run_id, address)
         SELECT gen_random_uuid(), $1, unnest($2::text[])",
        run_id,
        addresses
    )
    .execute(conn)
    .await?;
    Ok(run_id)
}

/// Takes one email that waits and counts the try. It stays locked until the
/// transaction ends, so that no other copy of the program sends it as well.
pub async fn take_waiting(conn: &mut PgConnection) -> sqlx::Result<Option<WaitingReportEmail>> {
    sqlx::query_as!(
        WaitingReportEmail,
        "UPDATE email_report_emails
         SET tries = tries + 1, next_try_at = now() + make_interval(mins => 1 << tries)
         FROM email_report_runs AS runs
         WHERE runs.id = email_report_emails.run_id AND email_report_emails.id = (
             SELECT id FROM email_report_emails
             WHERE sent_at IS NULL AND failed_at IS NULL AND next_try_at <= now()
             ORDER BY created_at, id LIMIT 1 FOR UPDATE SKIP LOCKED)
         RETURNING email_report_emails.id, address, runs.subject, runs.plain, runs.html"
    )
    .fetch_optional(conn)
    .await
}

/// Notes that an email was handed over.
pub async fn mark_sent(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE email_report_emails SET sent_at = now(), problem = NULL WHERE id = $1",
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
        r#"UPDATE email_report_emails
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

/// Removes reports that were written more than so many days ago.
pub async fn delete_old(conn: &mut PgConnection, days: i32) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM email_report_runs WHERE created_at < now() - make_interval(days => $1)",
        days
    )
    .execute(conn)
    .await?;
    Ok(())
}

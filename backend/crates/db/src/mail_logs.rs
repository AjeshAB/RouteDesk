//! The `mail_logs` table: one line for every email that was sent or read.
//!
//! The emails of tickets, alerts and reports wait in tables of their own. Their
//! lines are copied from there when they are written down, and keep the same id,
//! so that each try finds its line.

use chrono::{DateTime, NaiveDate, Utc};
use domain::mail_logs::{MailDirection, MailKind, MailLog, MailLogFilter, MailLogStatus, MailTry};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// An email that is sent straight away, without waiting in a table of its own.
#[derive(Debug)]
pub struct NewMailLog<'a> {
    /// Its id.
    pub id: Uuid,
    /// What it is for.
    pub kind: MailKind,
    /// Where it goes.
    pub to_address: &'a str,
    /// Its subject.
    pub subject: &'a str,
}

/// Writes down an email that is about to be sent.
pub async fn insert(conn: &mut PgConnection, new: NewMailLog<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO mail_logs (id, direction, kind, to_address, subject, status)
         VALUES ($1, 'sent', $2, $3, $4, 'queued')",
        new.id,
        new.kind.as_str(),
        new.to_address,
        new.subject
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes down an email about a ticket that waits to be sent.
pub async fn copy_ticket_email(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO mail_logs (id, direction, kind, detail, to_address, subject, status,
                                ticket_id, project_id, created_at, updated_at)
         SELECT ticket_emails.id, 'sent', 'ticket', event, address, ticket_emails.subject,
                'queued', ticket_id, tickets.project_id, ticket_emails.created_at,
                ticket_emails.created_at
         FROM ticket_emails
         JOIN tickets ON tickets.id = ticket_emails.ticket_id
         WHERE ticket_emails.id = $1
         ON CONFLICT (id) DO NOTHING",
        id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes down the emails of an alert that wait to be sent. Those of earlier
/// reminders are there already.
pub async fn copy_alert_emails(conn: &mut PgConnection, alert_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO mail_logs (id, direction, kind, detail, to_address, subject, status,
                                ticket_id, project_id, created_at, updated_at)
         SELECT alert_emails.id, 'sent', 'alert', alerts.event, address, alerts.subject,
                'queued', alerts.ticket_id, alerts.project_id, alert_emails.created_at,
                alert_emails.created_at
         FROM alert_emails
         JOIN alerts ON alerts.id = alert_emails.alert_id
         WHERE alert_emails.alert_id = $1 AND alert_emails.sent_at IS NULL
         ON CONFLICT (id) DO NOTHING",
        alert_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes down the emails of a report that wait to be sent.
pub async fn copy_report_emails(conn: &mut PgConnection, run_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO mail_logs (id, direction, kind, detail, to_address, subject, status,
                                created_at, updated_at)
         SELECT email_report_emails.id, 'sent', 'report', email_reports.name, address,
                email_report_runs.subject, 'queued', email_report_emails.created_at,
                email_report_emails.created_at
         FROM email_report_emails
         JOIN email_report_runs ON email_report_runs.id = email_report_emails.run_id
         JOIN email_reports ON email_reports.id = email_report_runs.report_id
         WHERE email_report_emails.run_id = $1
         ON CONFLICT (id) DO NOTHING",
        run_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes down an email that came in to the mailbox of the helpdesk.
pub async fn copy_received_email(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO mail_logs (id, direction, kind, detail, from_address, subject, status,
                                ticket_id, project_id, created_at, updated_at)
         SELECT received_emails.id, 'received', 'ticket', outcome, address,
                coalesce(received_emails.subject, ''), 'received', ticket_id,
                tickets.project_id, received_at, received_at
         FROM received_emails
         LEFT JOIN tickets ON tickets.id = received_emails.ticket_id
         WHERE received_emails.id = $1
         ON CONFLICT (id) DO NOTHING",
        id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes what came of a try to send an email. `from_address` is empty while no
/// mail server is set up.
pub async fn note_try(
    conn: &mut PgConnection,
    id: Uuid,
    from_address: Option<&str>,
    attempt: MailTry<'_>,
) -> sqlx::Result<()> {
    let status = attempt.status();
    sqlx::query!(
        "UPDATE mail_logs
         SET tries = tries + 1, from_address = $2, status = $3, problem = $4,
             sent_at = CASE WHEN $3 = 'sent' THEN clock_timestamp() END,
             updated_at = clock_timestamp()
         WHERE id = $1",
        id,
        from_address,
        status.as_str(),
        attempt.problem()
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes that emails will not be sent after all, and why.
pub async fn cancel(conn: &mut PgConnection, ids: &[Uuid], reason: &str) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE mail_logs
         SET status = 'cancelled', problem = $2, updated_at = clock_timestamp()
         WHERE id = ANY ($1) AND status = 'queued'",
        ids,
        reason
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes lines that were written more than so many days ago. Returns how many.
pub async fn delete_old(conn: &mut PgConnection, days: i32) -> sqlx::Result<u64> {
    let done = sqlx::query!(
        "DELETE FROM mail_logs WHERE created_at < now() - make_interval(days => $1)",
        days
    )
    .execute(conn)
    .await?;
    Ok(done.rows_affected())
}

/// A line as it is stored, with the names that it points to.
struct Row {
    id: Uuid,
    direction: String,
    kind: String,
    detail: Option<String>,
    from_address: Option<String>,
    to_address: Option<String>,
    subject: String,
    status: String,
    tries: i32,
    problem: Option<String>,
    ticket_id: Option<Uuid>,
    ticket_code: Option<String>,
    project_id: Option<Uuid>,
    project_name: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    sent_at: Option<DateTime<Utc>>,
}

impl TryFrom<Row> for MailLog {
    type Error = sqlx::Error;

    fn try_from(row: Row) -> sqlx::Result<Self> {
        Ok(Self {
            id: row.id,
            direction: parse_stored(&row.direction)?,
            kind: parse_stored(&row.kind)?,
            detail: row.detail,
            from_address: row.from_address,
            to_address: row.to_address,
            subject: row.subject,
            status: parse_stored(&row.status)?,
            tries: row.tries,
            problem: row.problem,
            ticket_id: row.ticket_id,
            ticket_code: row.ticket_code,
            project_id: row.project_id,
            project_name: row.project_name,
            created_at: row.created_at,
            updated_at: row.updated_at,
            sent_at: row.sent_at,
        })
    }
}

/// The values of a filter, in the form the queries bind them.
struct Bound<'a> {
    search: Option<&'a str>,
    direction: Option<&'static str>,
    kind: Option<&'static str>,
    status: Option<&'static str>,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
}

impl<'a> From<&'a MailLogFilter> for Bound<'a> {
    fn from(filter: &'a MailLogFilter) -> Self {
        Self {
            search: filter.search.as_deref(),
            direction: filter.direction.map(MailDirection::as_str),
            kind: filter.kind.map(MailKind::as_str),
            status: filter.status.map(MailLogStatus::as_str),
            from: filter.from,
            to: filter.to,
        }
    }
}

/// Lists lines, newest first. Days count in `time_zone`.
pub async fn list(
    conn: &mut PgConnection,
    filter: &MailLogFilter,
    time_zone: &str,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<MailLog>> {
    let bound = Bound::from(filter);
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT mail_logs.id, mail_logs.direction, mail_logs.kind, mail_logs.detail,
                  mail_logs.from_address, mail_logs.to_address, mail_logs.subject,
                  mail_logs.status, mail_logs.tries, mail_logs.problem, mail_logs.ticket_id,
                  tickets.code AS "ticket_code?", mail_logs.project_id,
                  projects.name AS "project_name?", mail_logs.created_at,
                  mail_logs.updated_at, mail_logs.sent_at
           FROM mail_logs
           LEFT JOIN tickets ON tickets.id = mail_logs.ticket_id
           LEFT JOIN projects ON projects.id = mail_logs.project_id
           WHERE ($1::text IS NULL
                  OR strpos(lower(coalesce(mail_logs.to_address, '')), lower($1)) > 0
                  OR strpos(lower(coalesce(mail_logs.from_address, '')), lower($1)) > 0
                  OR strpos(lower(mail_logs.subject), lower($1)) > 0
                  OR strpos(lower(coalesce(tickets.code, '')), lower($1)) > 0)
             AND ($2::text IS NULL OR mail_logs.direction = $2)
             AND ($3::text IS NULL OR mail_logs.kind = $3)
             AND ($4::text IS NULL OR mail_logs.status = $4)
             AND ($5::date IS NULL OR mail_logs.created_at >= $5::date::timestamp AT TIME ZONE $7)
             AND ($6::date IS NULL
                  OR mail_logs.created_at < ($6::date + 1)::timestamp AT TIME ZONE $7)
           ORDER BY mail_logs.created_at DESC, mail_logs.id DESC
           LIMIT $8 OFFSET $9"#,
        bound.search,
        bound.direction,
        bound.kind,
        bound.status,
        bound.from,
        bound.to,
        time_zone,
        limit,
        offset
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(MailLog::try_from).collect()
}

/// Counts what [`list`] would return without paging.
pub async fn count(
    conn: &mut PgConnection,
    filter: &MailLogFilter,
    time_zone: &str,
) -> sqlx::Result<i64> {
    let bound = Bound::from(filter);
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!"
           FROM mail_logs
           LEFT JOIN tickets ON tickets.id = mail_logs.ticket_id
           WHERE ($1::text IS NULL
                  OR strpos(lower(coalesce(mail_logs.to_address, '')), lower($1)) > 0
                  OR strpos(lower(coalesce(mail_logs.from_address, '')), lower($1)) > 0
                  OR strpos(lower(mail_logs.subject), lower($1)) > 0
                  OR strpos(lower(coalesce(tickets.code, '')), lower($1)) > 0)
             AND ($2::text IS NULL OR mail_logs.direction = $2)
             AND ($3::text IS NULL OR mail_logs.kind = $3)
             AND ($4::text IS NULL OR mail_logs.status = $4)
             AND ($5::date IS NULL OR mail_logs.created_at >= $5::date::timestamp AT TIME ZONE $7)
             AND ($6::date IS NULL
                  OR mail_logs.created_at < ($6::date + 1)::timestamp AT TIME ZONE $7)"#,
        bound.search,
        bound.direction,
        bound.kind,
        bound.status,
        bound.from,
        bound.to,
        time_zone
    )
    .fetch_one(conn)
    .await
}

/// Finds one line.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<MailLog>> {
    let row = sqlx::query_as!(
        Row,
        r#"SELECT mail_logs.id, mail_logs.direction, mail_logs.kind, mail_logs.detail,
                  mail_logs.from_address, mail_logs.to_address, mail_logs.subject,
                  mail_logs.status, mail_logs.tries, mail_logs.problem, mail_logs.ticket_id,
                  tickets.code AS "ticket_code?", mail_logs.project_id,
                  projects.name AS "project_name?", mail_logs.created_at,
                  mail_logs.updated_at, mail_logs.sent_at
           FROM mail_logs
           LEFT JOIN tickets ON tickets.id = mail_logs.ticket_id
           LEFT JOIN projects ON projects.id = mail_logs.project_id
           WHERE mail_logs.id = $1"#,
        id
    )
    .fetch_optional(conn)
    .await?;
    row.map(MailLog::try_from).transpose()
}

/// The numbers that the dashboard shows.
#[derive(Debug)]
pub struct MailLogCounts {
    /// Given up in the last 7 days.
    pub failed: i64,
    /// Waiting to be sent.
    pub queued: i64,
    /// Sent in the last 24 hours.
    pub sent_today: i64,
    /// Came in in the last 24 hours.
    pub received_today: i64,
}

/// Counts what the dashboard shows.
pub async fn count_recent(conn: &mut PgConnection) -> sqlx::Result<MailLogCounts> {
    sqlx::query_as!(
        MailLogCounts,
        r#"SELECT
               count(*) FILTER (WHERE status = 'failed'
                                  AND updated_at > now() - INTERVAL '7 days') AS "failed!",
               count(*) FILTER (WHERE status = 'queued') AS "queued!",
               count(*) FILTER (WHERE status = 'sent'
                                  AND sent_at > now() - INTERVAL '1 day') AS "sent_today!",
               count(*) FILTER (WHERE status = 'received'
                                  AND created_at > now() - INTERVAL '1 day') AS "received_today!"
           FROM mail_logs
           WHERE status IN ('failed', 'queued')
              OR created_at > now() - INTERVAL '7 days'"#
    )
    .fetch_one(conn)
    .await
}

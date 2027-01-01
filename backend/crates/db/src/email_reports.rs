//! The `email_reports` table.

use chrono::NaiveDateTime;
use domain::email_reports::{
    EmailReport, EmailReportInput, LastReportRun, ReportRecipients, ReportSchedule,
};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::stored::parse_stored;

/// What is stored as a document, because nothing searches by it.
#[derive(Debug, Serialize, Deserialize)]
struct StoredSettings {
    schedule: ReportSchedule,
    recipients: ReportRecipients,
    days_ahead: u32,
    skips_empty: bool,
}

impl From<&EmailReportInput> for StoredSettings {
    fn from(input: &EmailReportInput) -> Self {
        Self {
            schedule: input.schedule.clone(),
            recipients: input.recipients.clone(),
            days_ahead: input.days_ahead,
            skips_empty: input.skips_empty,
        }
    }
}

/// Lists every report by name, each with what became of its last email.
pub async fn list(conn: &mut PgConnection) -> sqlx::Result<Vec<EmailReport>> {
    select(conn, None).await
}

/// Loads one report.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<EmailReport>> {
    Ok(select(conn, Some(id)).await?.pop())
}

async fn select(conn: &mut PgConnection, id: Option<Uuid>) -> sqlx::Result<Vec<EmailReport>> {
    let rows = sqlx::query!(
        r#"SELECT email_reports.id, email_reports.name, kind, is_on, team_id,
                  teams.name AS "team_name?", settings AS "settings: Json<StoredSettings>",
                  handled_until, runs.created_at AS "run_at?",
                  coalesce(emails.sent, 0) AS "sent!", coalesce(emails.waiting, 0) AS "waiting!",
                  coalesce(emails.failed, 0) AS "failed!", emails.problem
           FROM email_reports
           LEFT JOIN teams ON teams.id = team_id
           LEFT JOIN LATERAL (
               SELECT id, created_at FROM email_report_runs
               WHERE report_id = email_reports.id ORDER BY created_at DESC LIMIT 1
           ) AS runs ON TRUE
           LEFT JOIN LATERAL (
               SELECT count(*) FILTER (WHERE sent_at IS NOT NULL) AS sent,
                      count(*) FILTER (WHERE sent_at IS NULL AND failed_at IS NULL) AS waiting,
                      count(*) FILTER (WHERE failed_at IS NOT NULL) AS failed,
                      max(problem) AS problem
               FROM email_report_emails WHERE run_id = runs.id
           ) AS emails ON TRUE
           WHERE $1::uuid IS NULL OR email_reports.id = $1
           ORDER BY lower(email_reports.name)"#,
        id
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| {
            let settings = row.settings.0;
            Ok(EmailReport {
                id: row.id,
                input: EmailReportInput {
                    name: row.name,
                    kind: parse_stored(&row.kind)?,
                    is_on: row.is_on,
                    team_id: row.team_id,
                    schedule: settings.schedule,
                    recipients: settings.recipients,
                    days_ahead: settings.days_ahead,
                    skips_empty: settings.skips_empty,
                },
                team_name: row.team_name,
                handled_until: row.handled_until,
                last_run: row.run_at.map(|at| LastReportRun {
                    at,
                    sent: row.sent,
                    waiting: row.waiting,
                    failed: row.failed,
                    problem: row.problem,
                }),
            })
        })
        .collect()
}

/// Stores a new report, whose first time is the next one after `now`.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    input: &EmailReportInput,
    now: NaiveDateTime,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO email_reports (id, name, kind, is_on, team_id, settings, handled_until)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        id,
        input.name,
        input.kind.as_str(),
        input.is_on,
        input.team_id,
        Json(StoredSettings::from(input)) as _,
        now
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed report.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    input: &EmailReportInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE email_reports
         SET name = $2, kind = $3, is_on = $4, team_id = $5, settings = $6 WHERE id = $1",
        id,
        input.name,
        input.kind.as_str(),
        input.is_on,
        input.team_id,
        Json(StoredSettings::from(input)) as _
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notes up to when the times of a report were dealt with.
pub async fn set_handled_until(
    conn: &mut PgConnection,
    id: Uuid,
    time: NaiveDateTime,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE email_reports SET handled_until = $2 WHERE id = $1",
        id,
        time
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a report and its emails, also those that wait.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM email_reports WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Lets one copy of the program write reports at a time. Returns `false` if another
/// one is busy. Lasts until the transaction ends.
pub async fn try_lock(conn: &mut PgConnection) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT pg_try_advisory_xact_lock(hashtext('routedesk email reports')) AS "is_free!""#
    )
    .fetch_one(conn)
    .await
}

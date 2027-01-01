//! Helpers for the services of email reports.

use domain::{
    access::{Actor, catalogue::alerts},
    email_reports::{EmailReport, EmailReportInput},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Cleans and checks what somebody wants to send out. They must be able to see what
/// is in the report: otherwise they could email it to themselves.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    actor: &Actor,
    input: EmailReportInput,
) -> ServiceResult<EmailReportInput> {
    actor.require_staff()?;
    actor.require(alerts::EDIT)?;
    actor.require(input.kind.permission())?;
    let input = input.checked()?;
    if let Some(team_id) = input.team_id {
        let team = db::teams::find(conn, team_id).await?;
        team.ok_or(DomainError::field("team_id", "Choose one of the options."))?;
    }
    Ok(input)
}

/// Loads one report.
pub(super) async fn load_report(conn: &mut PgConnection, id: Uuid) -> ServiceResult<EmailReport> {
    let found = db::email_reports::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The report"))?)
}

/// Explains a failed write when there is a report with this name already.
pub(super) fn explain_taken(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "email_reports_name_unique",
        DomainError::field("name", "This name is in use already."),
    )
}

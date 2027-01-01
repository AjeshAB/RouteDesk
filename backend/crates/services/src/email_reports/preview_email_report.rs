//! Looking at a report before it goes out.

use documents::WrittenReport;
use domain::{access::Actor, email_reports::EmailReportInput};
use sqlx::PgConnection;

use super::{build_report::build_report, shared::check_input};
use crate::{AppContext, ServiceResult, shared::company_day};

/// Writes a report as it would be now, also one that is not saved yet.
pub async fn preview_email_report(
    ctx: &AppContext,
    actor: &Actor,
    input: EmailReportInput,
) -> ServiceResult<WrittenReport> {
    let mut conn = ctx.pool.acquire().await?;
    write_preview(ctx, &mut conn, actor, input).await
}

/// Writes the preview. It looks back on the same days as the last report that was
/// due, so a weekly one shows a whole week.
pub(super) async fn write_preview(
    ctx: &AppContext,
    conn: &mut PgConnection,
    actor: &Actor,
    input: EmailReportInput,
) -> ServiceResult<WrittenReport> {
    // Who gets it does not matter yet.
    let input = EmailReportInput {
        is_on: false,
        ..input
    };
    let input = check_input(conn, actor, input).await?;
    let now = company_day(conn).await?.now;
    let day = input
        .schedule
        .last_time(now)
        .map_or(now.date(), |time| time.date());
    Ok(build_report(ctx, conn, &input, day).await?.written)
}

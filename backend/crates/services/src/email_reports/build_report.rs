//! Collecting what is in a report.

use chrono::NaiveDate;
use db::ticket_report::TicketReportScope;
use documents::{ReportFrame, WrittenReport, email_report};
use domain::{
    email_reports::{
        EmailReportInput, ReportContent, ReportKind, isp_payments_due, missing_isp_bills,
        team_tickets, ticket_activity, unpaid_invoices,
    },
    invoices::{InvoiceFilter, InvoiceStatus},
    isp_payments::{IspPaymentFilter, list_dues},
    shared::{PageRequest, add_days},
};
use sqlx::PgConnection;

use crate::{AppContext, ServiceResult, shared::company_day};

/// Rows that are loaded for a list that has its own total. The email shows no more.
const ROWS: u32 = 100;

/// Most invoices of each status that are looked at.
const MANY: PageRequest = PageRequest {
    page: 1,
    page_size: 10_000,
};

/// A report with the knowledge whether anybody needs it.
pub(super) struct BuiltReport {
    /// The email.
    pub written: WrittenReport,
    /// Whether there is nothing to report.
    pub is_empty: bool,
}

/// Writes the report that goes out on `day`. Whoever calls this has checked that the
/// reader may see it, or that somebody who may has set it up.
pub(super) async fn build_report(
    ctx: &AppContext,
    conn: &mut PgConnection,
    input: &EmailReportInput,
    day: NaiveDate,
) -> ServiceResult<BuiltReport> {
    let content = load_content(conn, input, day).await?;
    let frame = ReportFrame {
        name: &input.name,
        origin: &ctx.app_origin,
    };
    Ok(BuiltReport {
        written: email_report(&content, frame),
        is_empty: content.is_empty,
    })
}

async fn load_content(
    conn: &mut PgConnection,
    input: &EmailReportInput,
    day: NaiveDate,
) -> ServiceResult<ReportContent> {
    let here = company_day(conn).await?;
    let team = match input.team_id {
        Some(id) => db::teams::find(conn, id).await?.map(|team| team.name),
        None => None,
    };
    let period = input.schedule.period(day);
    let scope = TicketReportScope {
        team_id: input.team_id,
        period,
        time_zone: &here.time_zone,
    };
    Ok(match input.kind {
        ReportKind::TeamTickets => {
            let teams = db::ticket_report::count_by_team(conn, scope).await?;
            let members = db::ticket_report::count_by_member(conn, scope).await?;
            let tickets =
                db::ticket_report::list_not_done(conn, input.team_id, i64::from(ROWS)).await?;
            let counts = teams.iter().map(|team| team.counts).sum();
            team_tickets(team.as_deref(), period, counts, &members, &tickets)
        }
        ReportKind::TicketActivity => {
            let teams = db::ticket_report::count_by_team(conn, scope).await?;
            let members = db::ticket_report::count_by_member(conn, scope).await?;
            ticket_activity(team.as_deref(), period, &teams, &members)
        }
        ReportKind::UnpaidInvoices => {
            let mut invoices = Vec::new();
            for status in [
                InvoiceStatus::Overdue,
                InvoiceStatus::PartPaid,
                InvoiceStatus::Unpaid,
            ] {
                let filter = InvoiceFilter {
                    status: Some(status),
                    ..InvoiceFilter::default()
                };
                invoices.extend(db::invoices::list(conn, &filter, MANY).await?.0);
            }
            unpaid_invoices(invoices, here.today, input.days_ahead)
        }
        ReportKind::IspPaymentsDue => {
            let costs = db::isp_costs::list(conn, None).await?;
            let categories = db::tax_categories::list(conn).await?;
            let until = add_days(here.today, i64::from(input.days_ahead));
            let dues = list_dues(&costs, &categories, here.today, until);
            isp_payments_due(dues, here.today)
        }
        ReportKind::MissingIspBills => {
            let filter = IspPaymentFilter {
                is_bill_missing: true,
                ..IspPaymentFilter::default()
            };
            let page = PageRequest::new(None, Some(ROWS));
            let (payments, total) = db::isp_payments::list(conn, &filter, page).await?;
            missing_isp_bills(&payments, total)
        }
    })
}

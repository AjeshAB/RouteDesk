//! Reports that go out by email every day, week or month.
//!
//! [`ReportKind`] lists what there is. Each kind has a file here that turns records
//! into [`ReportContent`], which the `documents` crate writes as an email.

mod content;
mod isp_payments_due;
mod kind;
mod missing_isp_bills;
mod period;
mod recipients;
mod report;
mod schedule;
mod team_tickets;
mod ticket_activity;
mod ticket_counts;
mod unpaid_invoices;

pub use content::{ReportCell, ReportContent, ReportRow, ReportTable};
pub use isp_payments_due::isp_payments_due;
pub use kind::{ReportKind, ReportKindInfo};
pub use missing_isp_bills::missing_isp_bills;
pub use period::ReportPeriod;
pub use recipients::ReportRecipients;
pub use report::{EmailReport, EmailReportInput, LastReportRun};
pub use schedule::{ReportFrequency, ReportSchedule};
pub use team_tickets::team_tickets;
pub use ticket_activity::ticket_activity;
pub use ticket_counts::{MemberTickets, OpenTicket, TeamTickets, TicketCounts};
pub use unpaid_invoices::unpaid_invoices;

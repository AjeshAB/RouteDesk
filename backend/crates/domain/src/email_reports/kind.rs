//! What a report can be about.

use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    access::{
        Permission,
        catalogue::{customer_invoices, isp_payments, ticket_reports},
    },
    shared::stored_enum,
};

stored_enum! {
    /// What a report lists.
    pub enum ReportKind {
        /// Where a team stands: its counts and every ticket that is not done.
        TeamTickets = "team_tickets",
        /// What teams and people did since the last report.
        TicketActivity = "ticket_activity",
        /// Invoices that customers have not paid.
        UnpaidInvoices = "unpaid_invoices",
        /// What ISPs have to be paid.
        IspPaymentsDue = "isp_payments_due",
        /// Payments to ISPs without the ISP's invoice.
        MissingIspBills = "missing_isp_bills",
    }
}

/// What people read about a kind of report.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReportKindInfo {
    /// The kind.
    pub kind: ReportKind,
    /// Its name.
    pub label: &'static str,
    /// What is in it.
    pub description: &'static str,
    /// Whether it can be limited to one team.
    pub has_team: bool,
    /// Whether it can look some days ahead.
    pub has_days_ahead: bool,
    /// Whether the person may set it up. Needs access to what is in it.
    pub is_allowed: bool,
}

impl ReportKind {
    /// Every kind, in the order people see them.
    pub const ALL: [Self; 5] = [
        Self::TeamTickets,
        Self::TicketActivity,
        Self::UnpaidInvoices,
        Self::IspPaymentsDue,
        Self::MissingIspBills,
    ];

    /// What somebody has to be able to see to send it out.
    pub fn permission(self) -> Permission {
        match self {
            Self::TeamTickets | Self::TicketActivity => ticket_reports::VIEW,
            Self::UnpaidInvoices => customer_invoices::VIEW,
            Self::IspPaymentsDue | Self::MissingIspBills => isp_payments::VIEW,
        }
    }

    /// Whether it can be limited to one team.
    pub fn has_team(self) -> bool {
        matches!(self, Self::TeamTickets | Self::TicketActivity)
    }

    /// Whether it can look some days ahead.
    pub fn has_days_ahead(self) -> bool {
        matches!(self, Self::UnpaidInvoices | Self::IspPaymentsDue)
    }

    /// Describes the kind.
    pub fn info(self, is_allowed: bool) -> ReportKindInfo {
        let (label, description) = match self {
            Self::TeamTickets => (
                "Tickets that are not done",
                "How many tickets are open, late and without anybody, who has how many, and a \
                 list of them with the late ones first.",
            ),
            Self::TicketActivity => (
                "Ticket activity",
                "What came in, what was closed and how much of it on time, by team and by \
                 person, since the report before.",
            ),
            Self::UnpaidInvoices => (
                "Overdue customer invoices",
                "Invoices whose due date has passed and what is left to pay on them.",
            ),
            Self::IspPaymentsDue => (
                "ISP payments to make",
                "What ISPs have to be paid, with what is late first.",
            ),
            Self::MissingIspBills => (
                "Missing ISP invoices",
                "Payments to ISPs to which nobody has added the ISP's invoice.",
            ),
        };
        ReportKindInfo {
            kind: self,
            label,
            description,
            has_team: self.has_team(),
            has_days_ahead: self.has_days_ahead(),
            is_allowed,
        }
    }
}

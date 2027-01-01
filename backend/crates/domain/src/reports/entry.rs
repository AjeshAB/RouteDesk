//! One line of a report.

use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::DateBasis;
use crate::{isp_payments::IspDue, shared::stored_enum};

stored_enum! {
    /// Where an entry comes from.
    pub enum EntryKind {
        /// A line of an issued invoice.
        Invoice = "invoice",
        /// A line of a credit note, which takes income back.
        CreditNote = "credit_note",
        /// Something an ISP was paid for.
        IspPayment = "isp_payment",
        /// Something an ISP still has to be paid for.
        IspDue = "isp_due",
        /// Money that an ISP paid back.
        IspRefund = "isp_refund",
        /// A one-off payment for a location.
        LocationExpense = "location_expense",
        /// Something for our own office.
        OfficeExpense = "office_expense",
    }
}

impl EntryKind {
    /// What it is called.
    pub fn label(self) -> &'static str {
        match self {
            Self::Invoice => "Invoice",
            Self::CreditNote => "Credit note",
            Self::IspPayment => "ISP payment",
            Self::IspDue => "ISP payment due",
            Self::IspRefund => "ISP refund",
            Self::LocationExpense => "Location expense",
            Self::OfficeExpense => "Office expense",
        }
    }
}

/// Income or a cost.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReportEntry {
    /// Where it comes from.
    pub kind: EntryKind,
    /// The invoice, payment or expense. Empty for what is only due.
    pub record_id: Option<Uuid>,
    /// Number of the invoice or bill.
    pub number: Option<String>,
    /// What it is for.
    pub description: String,
    /// Project.
    pub project_id: Option<Uuid>,
    /// Name of the project.
    pub project_name: Option<String>,
    /// Location.
    pub location_id: Option<Uuid>,
    /// Name of the location.
    pub location_name: Option<String>,
    /// Code of the link.
    pub link_code: Option<String>,
    /// ISP of the link, or who was paid.
    pub isp_id: Option<Uuid>,
    /// Name of the ISP.
    pub isp_name: Option<String>,
    /// Day by which it has to be paid.
    pub due_on: NaiveDate,
    /// Day on which it was paid in full.
    pub paid_on: Option<NaiveDate>,
    /// Day on which the link went live.
    pub activated_on: Option<NaiveDate>,
    /// First day of the price or cost.
    pub commenced_on: Option<NaiveDate>,
    /// Currency code.
    pub currency: String,
    /// Before tax, in hundredths (paise). Negative for a credit note or a refund.
    /// For expenses the whole amount, because their tax is not recorded.
    pub net: i64,
    /// Tax.
    pub tax: i64,
}

impl ReportEntry {
    /// The day that counts for a report.
    pub fn day(&self, basis: DateBasis) -> Option<NaiveDate> {
        match basis {
            DateBasis::Due => Some(self.due_on),
            DateBasis::Paid => self.paid_on,
            DateBasis::Activation => self.activated_on,
            DateBasis::Commencement => self.commenced_on,
        }
    }
}

impl From<IspDue> for ReportEntry {
    fn from(due: IspDue) -> Self {
        Self {
            kind: EntryKind::IspDue,
            record_id: None,
            number: None,
            description: due.description,
            project_id: Some(due.project_id),
            project_name: Some(due.project_name),
            location_id: due.location_id,
            location_name: due.location_name,
            link_code: due.link_code,
            isp_id: due.isp_id,
            isp_name: due.isp_name,
            due_on: due.due_on,
            paid_on: None,
            activated_on: due.live_on,
            commenced_on: Some(due.starts_on),
            currency: due.currency,
            net: due.net,
            tax: due.tax,
        }
    }
}

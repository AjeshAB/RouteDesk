//! What is printed on an invoice.

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{InvoiceStatus, Party, Payment};
use crate::{shared::stored_enum, tax::PlaceOfSupply};

stored_enum! {
    /// Kind of document.
    pub enum InvoiceKind {
        /// Asks for money.
        Invoice = "invoice",
        /// Takes back an invoice or a part of it.
        CreditNote = "credit_note",
    }
}

/// One row in a list of invoices.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Invoice {
    /// Invoice id.
    pub id: Uuid,
    /// Invoice or credit note.
    pub kind: InvoiceKind,
    /// Number. Empty for a draft.
    pub number: Option<String>,
    /// Where it stands.
    pub status: InvoiceStatus,
    /// Project it is for.
    pub project_id: Uuid,
    /// Name of the project.
    pub project_name: String,
    /// Name of the customer on it.
    pub buyer_name: String,
    /// Day it was issued.
    pub issued_on: Option<NaiveDate>,
    /// Last day to pay.
    pub due_on: Option<NaiveDate>,
    /// Currency code.
    pub currency: String,
    /// Before tax, in hundredths (paise).
    pub net: i64,
    /// Tax.
    pub tax: i64,
    /// With tax.
    pub total: i64,
    /// Paid so far, with income tax that was held back.
    pub paid: i64,
    /// Taken back by credit notes.
    pub credited: i64,
    /// Left to pay. Negative if the customer has money coming back.
    pub open: i64,
    /// When it was created.
    pub created_at: DateTime<Utc>,
}

/// An invoice with everything on it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct InvoiceDetails {
    /// The row in the list.
    #[serde(flatten)]
    pub invoice: Invoice,
    /// Billing profile it was made for.
    #[serde(skip)]
    pub billing_profile_id: Uuid,
    /// Our registration on it.
    #[serde(skip)]
    pub seller_id: Uuid,
    /// Place whose tax applies.
    #[serde(skip)]
    pub place: PlaceOfSupply,
    /// Whether it is exempt because of a special economic zone or export.
    pub is_zero_rated: bool,
    /// Who sells.
    pub seller: Party,
    /// Who buys.
    pub buyer: Party,
    /// State or country whose tax applies.
    pub place_of_supply: String,
    /// Reason, or a sentence that the law asks for.
    pub note: Option<String>,
    /// For a credit note: the invoice it corrects.
    pub corrects: Option<InvoiceSummary>,
    /// What is charged.
    pub lines: Vec<InvoiceLine>,
    /// Payments, oldest first.
    pub payments: Vec<Payment>,
    /// Credit notes for it.
    pub credit_notes: Vec<InvoiceSummary>,
}

/// A link to another document.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct InvoiceSummary {
    /// Its id.
    pub id: Uuid,
    /// Its number.
    pub number: String,
    /// Day it was issued.
    pub issued_on: NaiveDate,
    /// With tax.
    pub total: i64,
}

/// One line on an invoice.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct InvoiceLine {
    /// Line id.
    pub id: Uuid,
    /// The charge it came from.
    #[serde(skip)]
    pub charge_id: Option<Uuid>,
    /// Its tax category.
    #[serde(skip)]
    pub tax_category_id: Option<Uuid>,
    /// What it is for.
    pub description: String,
    /// Site and link.
    pub place: String,
    /// SAC or HSN code.
    pub service_code: Option<String>,
    /// First day.
    pub period_start: NaiveDate,
    /// Last day.
    pub period_end: NaiveDate,
    /// Price for one, in hundredths (paise).
    pub unit_price: i64,
    /// Number of pieces times price periods, in thousandths.
    pub quantity_milli: i64,
    /// Discount in hundredths of a percent.
    pub discount_bp: i32,
    /// Before tax.
    pub net: i64,
    /// Amount before tax that credit notes took back.
    pub credited: i64,
    /// Taxes on this line.
    pub taxes: Vec<LineTax>,
}

/// A tax on a line, copied from the rates of that day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct LineTax {
    /// Name, such as CGST.
    pub name: String,
    /// Hundredths of a percent.
    pub rate_bp: i32,
    /// Amount in hundredths (paise).
    pub amount: i64,
}

/// One tax added up over all lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxTotal {
    /// Name, such as CGST.
    pub name: String,
    /// Hundredths of a percent.
    pub rate_bp: i32,
    /// Amount before tax that it applies to.
    pub net: i64,
    /// The tax.
    pub amount: i64,
}

impl InvoiceDetails {
    /// Adds up each tax, in the order they first appear.
    pub fn tax_totals(&self) -> Vec<TaxTotal> {
        let mut totals: Vec<TaxTotal> = Vec::new();
        for line in &self.lines {
            for tax in &line.taxes {
                match totals
                    .iter_mut()
                    .find(|total| total.name == tax.name && total.rate_bp == tax.rate_bp)
                {
                    Some(total) => {
                        total.net += line.net;
                        total.amount += tax.amount;
                    }
                    None => totals.push(TaxTotal {
                        name: tax.name.clone(),
                        rate_bp: tax.rate_bp,
                        net: line.net,
                        amount: tax.amount,
                    }),
                }
            }
        }
        totals
    }
}

/// Limits a list of invoices.
#[derive(Debug, Clone, Default)]
pub struct InvoiceFilter {
    /// Part of a number, customer or project name.
    pub search: Option<String>,
    /// Only invoices of this project.
    pub project_id: Option<Uuid>,
    /// Only invoices with this status.
    pub status: Option<InvoiceStatus>,
    /// Only invoices or only credit notes.
    pub kind: Option<InvoiceKind>,
    /// For customers: the user whose projects are shown. Hides drafts too.
    pub visible_to: Option<Uuid>,
}

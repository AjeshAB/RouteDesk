//! An invoice or credit note that is about to be stored.

use chrono::NaiveDate;
use uuid::Uuid;

use super::{InvoiceDetails, InvoiceKind, LineTax, Party, PlannedInvoice, PlannedLine};
use crate::tax::PlaceOfSupply;

/// An invoice or credit note to store.
#[derive(Debug, Clone)]
pub struct NewInvoice {
    /// Invoice or credit note.
    pub kind: InvoiceKind,
    /// For a credit note: the invoice it corrects.
    pub corrects_id: Option<Uuid>,
    /// Project it is for.
    pub project_id: Uuid,
    /// Who it goes to.
    pub billing_profile_id: Uuid,
    /// Our registration on it.
    pub seller_id: Uuid,
    /// Number and dates. Empty for a draft.
    pub numbering: Option<Numbering>,
    /// Currency code.
    pub currency: String,
    /// Who sells.
    pub seller: Party,
    /// Who buys.
    pub buyer: Party,
    /// Place whose tax applies.
    pub place: PlaceOfSupply,
    /// That place in words.
    pub place_name: String,
    /// Whether it is exempt because of a special economic zone or export.
    pub is_zero_rated: bool,
    /// Reason, or a sentence that the law asks for.
    pub note: Option<String>,
    /// What is charged or taken back.
    pub lines: Vec<NewInvoiceLine>,
}

/// What makes a draft an invoice.
#[derive(Debug, Clone)]
pub struct Numbering {
    /// Number, without gaps.
    pub number: String,
    /// Day it is issued.
    pub issued_on: NaiveDate,
    /// Last day to pay. Empty for a credit note.
    pub due_on: Option<NaiveDate>,
}

/// A line to store.
#[derive(Debug, Clone)]
pub struct NewInvoiceLine {
    /// The charge it comes from.
    pub charge_id: Option<Uuid>,
    /// For a credit note: the line it corrects.
    pub corrects_id: Option<Uuid>,
    /// Its tax category.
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
    /// Price for one.
    pub unit_price: i64,
    /// Pieces times price periods, in thousandths.
    pub quantity_milli: i64,
    /// Discount in hundredths of a percent.
    pub discount_bp: i32,
    /// Before tax.
    pub net: i64,
    /// Whether nobody else may invoice this period.
    pub holds_period: bool,
    /// Taxes on it.
    pub taxes: Vec<LineTax>,
}

impl NewInvoice {
    /// Sum before tax.
    pub fn net(&self) -> i64 {
        self.lines.iter().map(|line| line.net).sum()
    }

    /// Sum of all taxes.
    pub fn tax(&self) -> i64 {
        self.lines
            .iter()
            .flat_map(|line| &line.taxes)
            .map(|tax| tax.amount)
            .sum()
    }

    /// Makes a draft from a plan.
    pub fn draft(project_id: Uuid, planned: PlannedInvoice, seller: Party, buyer: Party) -> Self {
        Self {
            kind: InvoiceKind::Invoice,
            corrects_id: None,
            project_id,
            billing_profile_id: planned.billing_profile_id,
            seller_id: planned.seller_id,
            numbering: None,
            currency: planned.currency,
            seller,
            buyer,
            place: planned.place,
            place_name: planned.place_name,
            is_zero_rated: planned.is_zero_rated,
            note: None,
            lines: planned
                .lines
                .into_iter()
                .map(NewInvoiceLine::from)
                .collect(),
        }
    }

    /// Makes a credit note for an invoice. It repeats who and where, because both
    /// have to match.
    pub fn credit_note(
        invoice: &InvoiceDetails,
        numbering: Numbering,
        reason: String,
        lines: Vec<NewInvoiceLine>,
    ) -> Self {
        Self {
            kind: InvoiceKind::CreditNote,
            corrects_id: Some(invoice.invoice.id),
            project_id: invoice.invoice.project_id,
            billing_profile_id: invoice.billing_profile_id,
            seller_id: invoice.seller_id,
            numbering: Some(numbering),
            currency: invoice.invoice.currency.clone(),
            seller: invoice.seller.clone(),
            buyer: invoice.buyer.clone(),
            place: invoice.place.clone(),
            place_name: invoice.place_of_supply.clone(),
            is_zero_rated: invoice.is_zero_rated,
            note: Some(reason),
            lines,
        }
    }
}

impl From<PlannedLine> for NewInvoiceLine {
    fn from(line: PlannedLine) -> Self {
        Self {
            charge_id: Some(line.charge_id),
            corrects_id: None,
            tax_category_id: Some(line.tax_category_id),
            description: line.description,
            place: line.place,
            service_code: line.service_code,
            period_start: line.period_start,
            period_end: line.period_end,
            unit_price: line.unit_price,
            quantity_milli: line.quantity_milli,
            discount_bp: line.discount_bp,
            net: line.net,
            holds_period: true,
            taxes: line.taxes,
        }
    }
}

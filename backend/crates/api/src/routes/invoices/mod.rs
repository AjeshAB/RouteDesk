//! Invoices, credit notes and payments.

mod add_payment;
mod create_due_invoices;
mod credit_invoice;
mod delete_draft;
mod delete_payment;
mod get_invoice;
mod get_invoice_pdf;
mod issue_invoice;
mod list_invoices;
mod preview_invoices;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_invoices::list_invoices))
        .routes(routes!(
            get_invoice::get_invoice,
            delete_draft::delete_draft
        ))
        .routes(routes!(issue_invoice::issue_invoice))
        .routes(routes!(get_invoice_pdf::get_invoice_pdf))
        .routes(routes!(credit_invoice::credit_invoice))
        .routes(routes!(add_payment::add_payment))
        .routes(routes!(delete_payment::delete_payment))
        .routes(routes!(preview_invoices::preview_invoices))
        .routes(routes!(create_due_invoices::create_due_invoices))
}

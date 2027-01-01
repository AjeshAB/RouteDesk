//! Giving out numbers.

use chrono::NaiveDate;
use domain::{
    invoices::{InvoiceKind, document_number},
    places::Country,
    sellers::Seller,
    shared::fiscal_year,
};
use sqlx::PgConnection;

use crate::ServiceResult;

/// Takes the next number for an invoice or credit note of a seller. Call it last,
/// because others wait for this series until the transaction ends.
pub(crate) async fn take_number(
    conn: &mut PgConnection,
    seller: &Seller,
    country: &Country,
    kind: InvoiceKind,
    date: NaiveDate,
) -> ServiceResult<String> {
    let year = fiscal_year(date, country.fiscal_year_start_month);
    let number = db::number_series::take_next(conn, seller.id, kind, &year).await?;
    let prefix = match kind {
        InvoiceKind::Invoice => &seller.details.invoice_prefix,
        InvoiceKind::CreditNote => &seller.details.credit_prefix,
    };
    Ok(document_number(prefix, &year, number))
}

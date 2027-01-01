//! Payments to ISPs whose invoice nobody has added.

use super::{ReportCell, ReportContent, ReportRow, ReportTable};
use crate::isp_payments::IspPayment;

/// Writes up the payments without an ISP invoice. `total` counts them all, also
/// those that are not in `payments`.
pub fn missing_isp_bills(payments: &[IspPayment], total: i64) -> ReportContent {
    let rows = payments
        .iter()
        .map(|payment| ReportRow {
            cells: vec![
                ReportCell::Text(payment.isp_name.clone().unwrap_or("No ISP".to_owned())),
                ReportCell::Text(payment.summary.clone()),
                ReportCell::Text(payment.places.clone()),
                ReportCell::Day(payment.paid_on),
                ReportCell::optional(payment.reference.as_deref()),
                ReportCell::Money(payment.net + payment.tax, payment.currency.clone()),
            ],
            path: Some(format!("/operations/isp-payments/{}", payment.id)),
        })
        .collect();
    ReportContent {
        title: format!("Missing ISP invoices: {total}"),
        intro: "These payments were made, but the ISP's invoice was not added to them. Open a \
                payment and add the file with the type for ISP invoices."
            .to_owned(),
        figures: vec![("Without an invoice", ReportCell::Number(total))],
        tables: vec![ReportTable::new(
            "Payments",
            &["ISP", "For", "Place", "Paid on", "Reference", "With tax"],
            rows,
            usize::try_from(total).unwrap_or_default(),
            "/operations/isp-payments",
        )],
        is_empty: total == 0,
    }
}

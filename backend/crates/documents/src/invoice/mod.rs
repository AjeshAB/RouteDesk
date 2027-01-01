//! The PDF of an invoice or credit note.
//!
//! Shows what rule 46 of the Indian CGST Rules asks for. In countries where a
//! seller needs less, the extra lines do no harm.

mod heading;
mod line_table;
mod totals;

use domain::invoices::{InvoiceDetails, InvoiceKind};

use crate::{
    DocumentError,
    pdf::{Canvas, Fonts},
};

/// Draws an invoice, a draft of one, or a credit note.
pub fn invoice_pdf(invoice: &InvoiceDetails) -> Result<Vec<u8>, DocumentError> {
    let fonts = Fonts::load()?;
    let mut canvas = Canvas::new(&fonts);
    heading::draw(&mut canvas, invoice);
    line_table::draw(&mut canvas, invoice);
    totals::draw(&mut canvas, invoice);
    let number = invoice.invoice.number.as_deref().unwrap_or("Draft");
    let title = format!("{} {number}", title_of(invoice));
    canvas.finish(&title, &format!("{title}, {}", invoice.seller.name))
}

/// What the document is called. Only a registered seller may call an invoice a
/// tax invoice.
fn title_of(invoice: &InvoiceDetails) -> &'static str {
    let has_tax_lines = invoice.lines.iter().any(|line| !line.taxes.is_empty());
    match invoice.invoice.kind {
        InvoiceKind::CreditNote => "Credit note",
        InvoiceKind::Invoice if invoice.seller.tax_number.is_some() && has_tax_lines => {
            "Tax invoice"
        }
        InvoiceKind::Invoice => "Invoice",
    }
}

#[cfg(test)]
mod tests;

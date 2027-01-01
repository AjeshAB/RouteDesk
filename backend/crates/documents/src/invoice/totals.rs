//! Sums, taxes, how to pay and the signature.

use domain::invoices::{InvoiceDetails, InvoiceKind};

use crate::{
    format::{decimal, money},
    pdf::{Align, Canvas, LEFT, RIGHT, Style},
};

const LABELS: f32 = LEFT + 266.0;
const NOTES_WIDTH: f32 = 245.0;

/// Draws everything below the lines.
pub(super) fn draw(canvas: &mut Canvas<'_>, invoice: &InvoiceDetails) {
    let taxes = invoice.tax_totals();
    // The sums are never torn apart.
    canvas.need_room(70.0 + taxes.len() as f32 * Style::BODY.line_height());
    canvas.rule();
    canvas.y += 8.0;
    let currency = &invoice.invoice.currency;
    let mut rows = vec![("Before tax".to_owned(), invoice.invoice.net, Style::BODY)];
    rows.extend(taxes.into_iter().map(|tax| {
        let label = format!(
            "{} {}% on {}",
            tax.name,
            decimal(i64::from(tax.rate_bp), 2),
            money(tax.net, currency)
        );
        (label, tax.amount, Style::BODY)
    }));
    let total = match invoice.invoice.kind {
        InvoiceKind::Invoice => "Total",
        InvoiceKind::CreditNote => "Total taken back",
    };
    let strong = Style {
        size: 11.0,
        ..Style::STRONG
    };
    rows.push((total.to_owned(), invoice.invoice.total, strong));
    for (label, amount, style) in rows {
        canvas.text_at(LABELS, canvas.y, Align::Left, style, &label);
        let text = money(amount, currency);
        canvas.text_at(RIGHT, canvas.y, Align::Right, style, &text);
        canvas.y += style.line_height();
    }

    canvas.y += 14.0;
    draw_notes(canvas, invoice);
    draw_signature(canvas, invoice);
}

fn draw_notes(canvas: &mut Canvas<'_>, invoice: &InvoiceDetails) {
    let is_invoice = matches!(invoice.invoice.kind, InvoiceKind::Invoice);
    let note_label = if is_invoice { "Note" } else { "Reason" };
    let sections = [
        (note_label, invoice.note.as_ref()),
        (
            "How to pay",
            invoice
                .seller
                .payment_details
                .as_ref()
                .filter(|_| is_invoice),
        ),
        ("", invoice.seller.footer.as_ref()),
    ];
    for (label, text) in sections {
        let Some(text) = text else { continue };
        let body = Style::BODY;
        let lines = canvas
            .fonts
            .wrap(text, body.size, false, RIGHT - LEFT)
            .len() as f32;
        canvas.need_room(lines * body.line_height() + 20.0);
        if !label.is_empty() {
            canvas.y = canvas.column(LEFT, canvas.y, NOTES_WIDTH, Style::SMALL, label);
        }
        canvas.y = canvas.column(LEFT, canvas.y, RIGHT - LEFT, body, text) + 8.0;
    }
}

fn draw_signature(canvas: &mut Canvas<'_>, invoice: &InvoiceDetails) {
    canvas.need_room(66.0);
    let y = canvas.y + 6.0;
    let seller = format!("For {}", invoice.seller.name);
    canvas.text_at(RIGHT, y, Align::Right, Style::BODY, &seller);
    canvas.text_at(
        RIGHT,
        y + 44.0,
        Align::Right,
        Style::SMALL,
        "Authorised signatory",
    );
    canvas.y = y + 58.0;
}

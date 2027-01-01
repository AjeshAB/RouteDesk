//! Who sells to whom, with number and dates.

use domain::invoices::{InvoiceDetails, Party};

use super::title_of;
use crate::pdf::{Align, Canvas, LEFT, RIGHT, Style};

const COLUMN: f32 = 245.0;
const MIDDLE: f32 = LEFT + 266.0;

/// Draws the top of the first page.
pub(super) fn draw(canvas: &mut Canvas<'_>, invoice: &InvoiceDetails) {
    let top = canvas.y;
    canvas.text_at(LEFT, top, Align::Left, Style::TITLE, title_of(invoice));
    let left = draw_party(canvas, LEFT, top + 34.0, None, &invoice.seller);
    let right = draw_facts(canvas, top + 34.0, invoice);
    canvas.y = left.max(right) + 12.0;
    canvas.rule();

    let start = canvas.y + 10.0;
    let left = draw_party(canvas, LEFT, start, Some("Bill to"), &invoice.buyer);
    let right = draw_place(canvas, start, invoice);
    canvas.y = left.max(right) + 14.0;
}

/// Writes a name, address and tax number. Returns where it ends.
fn draw_party(
    canvas: &mut Canvas<'_>,
    x: f32,
    top: f32,
    label: Option<&str>,
    party: &Party,
) -> f32 {
    let mut y = top;
    if let Some(label) = label {
        y = canvas.column(x, y, COLUMN, Style::SMALL, label);
    }
    y = canvas.column(x, y, COLUMN, Style::STRONG, &party.name);
    let contact: Vec<&str> = [party.email.as_deref(), party.phone.as_deref()]
        .into_iter()
        .flatten()
        .collect();
    let lines = party
        .address
        .iter()
        .cloned()
        .chain(party.region.as_ref().map(|name| format!("State: {name}")))
        .chain(
            party
                .tax_number
                .as_ref()
                .map(|number| format!("{}: {number}", party.tax_number_label)),
        )
        .chain((!contact.is_empty()).then(|| contact.join(", ")));
    for line in lines {
        y = canvas.column(x, y, COLUMN, Style::BODY, &line);
    }
    y
}

/// Writes number and dates on the right. Returns where they end.
fn draw_facts(canvas: &mut Canvas<'_>, top: f32, invoice: &InvoiceDetails) -> f32 {
    let day = |date: chrono::NaiveDate| date.format("%-d %b %Y").to_string();
    let head = &invoice.invoice;
    let mut facts = vec![(
        "Number",
        head.number
            .clone()
            .unwrap_or_else(|| "Draft, not issued yet".to_owned()),
    )];
    facts.extend(head.issued_on.map(|date| ("Date", day(date))));
    facts.extend(head.due_on.map(|date| ("Pay by", day(date))));
    if let Some(original) = &invoice.corrects {
        facts.push(("For invoice", original.number.clone()));
        facts.push(("Invoice date", day(original.issued_on)));
    }
    draw_pairs(canvas, top, &facts)
}

/// Writes what the tax depends on, on the right. Returns where it ends.
fn draw_place(canvas: &mut Canvas<'_>, top: f32, invoice: &InvoiceDetails) -> f32 {
    let mut facts = vec![("Place of supply", invoice.place_of_supply.clone())];
    if invoice.seller.tax_number.is_some() {
        facts.push(("Reverse charge", "No".to_owned()));
    }
    draw_pairs(canvas, top, &facts)
}

fn draw_pairs(canvas: &mut Canvas<'_>, top: f32, pairs: &[(&str, String)]) -> f32 {
    let mut y = top;
    for (label, value) in pairs {
        canvas.text_at(MIDDLE, y, Align::Left, Style::BODY, label);
        y = canvas.column(
            MIDDLE + 90.0,
            y,
            RIGHT - MIDDLE - 90.0,
            Style::STRONG,
            value,
        );
    }
    y
}

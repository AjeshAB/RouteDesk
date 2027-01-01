//! What is charged, one row per line.

use domain::invoices::{InvoiceDetails, InvoiceLine};

use crate::{
    format::{decimal, money},
    pdf::{Align, Canvas, LEFT, RIGHT, Style},
};

const DESCRIPTION: f32 = LEFT + 18.0;
const DESCRIPTION_WIDTH: f32 = 196.0;
const CODE: f32 = LEFT + 222.0;
/// Right edges of the columns with numbers.
const QUANTITY: f32 = LEFT + 300.0;
const PRICE: f32 = LEFT + 375.0;
const DISCOUNT: f32 = LEFT + 412.0;
const TAX: f32 = LEFT + 442.0;

/// Draws the table. Repeats its heading on every page.
pub(super) fn draw(canvas: &mut Canvas<'_>, invoice: &InvoiceDetails) {
    draw_heading(canvas);
    for (number, line) in (1..).zip(&invoice.lines) {
        draw_line(canvas, number, line, &invoice.invoice.currency);
    }
}

fn draw_heading(canvas: &mut Canvas<'_>) {
    let y = canvas.y;
    for (x, align, text) in [
        (LEFT, Align::Left, "#"),
        (DESCRIPTION, Align::Left, "Description"),
        (CODE, Align::Left, "SAC/HSN"),
        (QUANTITY, Align::Right, "Quantity"),
        (PRICE, Align::Right, "Price"),
        (DISCOUNT, Align::Right, "Disc."),
        (TAX, Align::Right, "Tax"),
        (RIGHT, Align::Right, "Before tax"),
    ] {
        canvas.text_at(x, y, align, Style::SMALL, text);
    }
    canvas.y += 13.0;
    canvas.rule();
    canvas.y += 6.0;
}

fn draw_line(canvas: &mut Canvas<'_>, number: i32, line: &InvoiceLine, currency: &str) {
    let day = |date: chrono::NaiveDate| date.format("%-d %b %Y").to_string();
    let period = if line.period_start == line.period_end {
        day(line.period_start)
    } else {
        format!("{} to {}", day(line.period_start), day(line.period_end))
    };
    let notes: Vec<&String> = [&line.place, &period]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect();

    let wrapped = |style: Style, text: &str| {
        canvas
            .fonts
            .wrap(text, style.size, style.is_bold, DESCRIPTION_WIDTH)
            .len() as f32
            * style.line_height()
    };
    let height = wrapped(Style::BODY, &line.description)
        + notes
            .iter()
            .map(|text| wrapped(Style::SMALL, text))
            .sum::<f32>();
    if !canvas.has_room(height + 7.0) {
        canvas.new_page();
        draw_heading(canvas);
    }

    let top = canvas.y;
    let mut y = canvas.column(
        DESCRIPTION,
        top,
        DESCRIPTION_WIDTH,
        Style::BODY,
        &line.description,
    );
    for text in notes {
        y = canvas.column(DESCRIPTION, y, DESCRIPTION_WIDTH, Style::SMALL, text);
    }
    let rate: i32 = line.taxes.iter().map(|tax| tax.rate_bp).sum();
    let percent = |value: i32| format!("{}%", decimal(i64::from(value), 2));
    for (x, align, text) in [
        (LEFT, Align::Left, number.to_string()),
        (
            CODE,
            Align::Left,
            line.service_code.clone().unwrap_or_default(),
        ),
        (QUANTITY, Align::Right, decimal(line.quantity_milli, 3)),
        (PRICE, Align::Right, money(line.unit_price, currency)),
        (
            DISCOUNT,
            Align::Right,
            if line.discount_bp == 0 {
                String::new()
            } else {
                percent(line.discount_bp)
            },
        ),
        (
            TAX,
            Align::Right,
            if line.taxes.is_empty() {
                String::new()
            } else {
                percent(rate)
            },
        ),
        (RIGHT, Align::Right, money(line.net, currency)),
    ] {
        canvas.text_at(x, top, align, Style::BODY, &text);
    }
    canvas.y = y + 7.0;
}

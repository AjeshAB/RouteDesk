//! A list of tickets as a spreadsheet.

use chrono::Duration;
use domain::tickets::{Ticket, TicketField, TicketValue};
use rust_xlsxwriter::{Color, Format, Workbook, XlsxError};

use crate::DocumentError;

/// Draws a sheet with a row for each ticket and a column for each field. Times
/// are those of a clock that is `utc_offset_minutes` ahead of UTC.
pub fn ticket_export(
    fields: &[TicketField],
    tickets: &[Ticket],
    utc_offset_minutes: i32,
) -> Result<Vec<u8>, DocumentError> {
    draw(fields, tickets, utc_offset_minutes)
        .map_err(|error| DocumentError::Write(error.to_string()))
}

fn draw(
    fields: &[TicketField],
    tickets: &[Ticket],
    utc_offset_minutes: i32,
) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Tickets")?;
    sheet.set_freeze_panes(1, 0)?;
    let header = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0xF1F0EC));
    let day = Format::new().set_num_format("dd/mm/yyyy");
    let moment = Format::new().set_num_format("dd/mm/yyyy hh:mm");
    for (column, field) in (0..).zip(fields) {
        sheet.write_string_with_format(0, column, &field.label, &header)?;
        let is_long = matches!(field.key.as_str(), "subject" | "description");
        sheet.set_column_width(column, if is_long { 48 } else { 20 })?;
        for (row, ticket) in (1..).zip(tickets) {
            // Text is written as text, so a subject that starts with "=" cannot
            // turn into a formula.
            match TicketValue::of(ticket, field) {
                TicketValue::Empty => {}
                TicketValue::Text(text) => {
                    sheet.write_string(row, column, text)?;
                }
                TicketValue::Number(number) => {
                    sheet.write_number(row, column, number)?;
                }
                TicketValue::Day(value) => {
                    sheet.write_datetime_with_format(row, column, value, &day)?;
                }
                TicketValue::Moment(value) => {
                    let local = value + Duration::minutes(utc_offset_minutes.into());
                    sheet.write_datetime_with_format(row, column, local.naive_utc(), &moment)?;
                }
            }
        }
    }
    if !fields.is_empty() {
        let last_row = u32::try_from(tickets.len()).unwrap_or(u32::MAX);
        let last_column = u16::try_from(fields.len() - 1).unwrap_or(u16::MAX);
        sheet.autofilter(0, 0, last_row, last_column)?;
    }
    workbook.save_to_buffer()
}

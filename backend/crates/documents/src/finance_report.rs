//! Income and costs as a spreadsheet.

use chrono::NaiveDate;
use domain::reports::{ReportEntry, ReportGroup, ReportGrouping};
use rust_xlsxwriter::{Color, Format, Workbook, Worksheet, XlsxError};

use crate::DocumentError;

/// How the cells of a report look.
struct Looks {
    header: Format,
    money: Format,
    day: Format,
}

/// Draws one sheet with the sums of each group, and one with every entry.
pub fn finance_report(
    grouping: ReportGrouping,
    groups: &[ReportGroup],
    entries: &[ReportEntry],
) -> Result<Vec<u8>, DocumentError> {
    draw(grouping, groups, entries).map_err(|error| DocumentError::Write(error.to_string()))
}

fn draw(
    grouping: ReportGrouping,
    groups: &[ReportGroup],
    entries: &[ReportEntry],
) -> Result<Vec<u8>, XlsxError> {
    let looks = Looks {
        header: Format::new()
            .set_bold()
            .set_background_color(Color::RGB(0xE6F4EE)),
        money: Format::new().set_num_format("#,##0.00"),
        day: Format::new().set_num_format("dd/mm/yyyy"),
    };
    let mut workbook = Workbook::new();
    draw_groups(workbook.add_worksheet(), &looks, grouping, groups)?;
    draw_entries(workbook.add_worksheet(), &looks, entries)?;
    workbook.save_to_buffer()
}

fn draw_groups(
    sheet: &mut Worksheet,
    looks: &Looks,
    grouping: ReportGrouping,
    groups: &[ReportGroup],
) -> Result<(), XlsxError> {
    sheet.set_name("Summary")?;
    let name = match grouping {
        ReportGrouping::Project => "Project",
        ReportGrouping::Location => "Location",
        ReportGrouping::Isp => "ISP",
        ReportGrouping::Month => "Month",
    };
    let columns = [
        (name, 32),
        ("Part of", 28),
        ("Currency", 10),
        ("Income", 16),
        ("ISP costs", 16),
        ("Expenses", 16),
        ("Margin", 16),
    ];
    write_header(sheet, looks, &columns, groups.len())?;
    for (row, group) in (1..).zip(groups) {
        sheet.write_string(row, 0, &group.label)?;
        write_text(sheet, row, 1, group.context.as_ref())?;
        sheet.write_string(row, 2, &group.sums.currency)?;
        let sums = &group.sums;
        for (column, amount) in (3..).zip([sums.income, sums.isp_costs, sums.expenses, sums.margin])
        {
            sheet.write_number_with_format(row, column, in_units(amount), &looks.money)?;
        }
    }
    Ok(())
}

fn draw_entries(
    sheet: &mut Worksheet,
    looks: &Looks,
    entries: &[ReportEntry],
) -> Result<(), XlsxError> {
    sheet.set_name("Entries")?;
    let columns = [
        ("Kind", 18),
        ("Number", 20),
        ("Description", 36),
        ("Project", 28),
        ("Location", 28),
        ("Link", 12),
        ("ISP", 16),
        ("Due date", 13),
        ("Paid on", 13),
        ("Activated on", 13),
        ("Commenced on", 13),
        ("Currency", 10),
        ("Before tax", 16),
        ("Tax", 14),
        ("Total", 16),
    ];
    write_header(sheet, looks, &columns, entries.len())?;
    for (row, entry) in (1..).zip(entries) {
        sheet.write_string(row, 0, entry.kind.label())?;
        write_text(sheet, row, 1, entry.number.as_ref())?;
        sheet.write_string(row, 2, &entry.description)?;
        write_text(sheet, row, 3, entry.project_name.as_ref())?;
        write_text(sheet, row, 4, entry.location_name.as_ref())?;
        write_text(sheet, row, 5, entry.link_code.as_ref())?;
        write_text(sheet, row, 6, entry.isp_name.as_ref())?;
        let days: [Option<NaiveDate>; 4] = [
            Some(entry.due_on),
            entry.paid_on,
            entry.activated_on,
            entry.commenced_on,
        ];
        for (column, day) in (7..).zip(days) {
            if let Some(day) = day {
                sheet.write_datetime_with_format(row, column, day, &looks.day)?;
            }
        }
        sheet.write_string(row, 11, &entry.currency)?;
        for (column, amount) in (12..).zip([entry.net, entry.tax, entry.net + entry.tax]) {
            sheet.write_number_with_format(row, column, in_units(amount), &looks.money)?;
        }
    }
    Ok(())
}

fn write_header(
    sheet: &mut Worksheet,
    looks: &Looks,
    columns: &[(&str, u32)],
    rows: usize,
) -> Result<(), XlsxError> {
    sheet.set_freeze_panes(1, 0)?;
    for (column, (name, width)) in (0..).zip(columns) {
        sheet.write_string_with_format(0, column, *name, &looks.header)?;
        sheet.set_column_width(column, *width)?;
    }
    let last_row = u32::try_from(rows).unwrap_or(u32::MAX);
    let last_column = u16::try_from(columns.len().saturating_sub(1)).unwrap_or(u16::MAX);
    sheet.autofilter(0, 0, last_row, last_column)?;
    Ok(())
}

/// Writes text as text, so that a name that starts with "=" is no formula.
fn write_text(
    sheet: &mut Worksheet,
    row: u32,
    column: u16,
    text: Option<&String>,
) -> Result<(), XlsxError> {
    if let Some(text) = text {
        sheet.write_string(row, column, text)?;
    }
    Ok(())
}

/// An amount in rupees instead of paise. A spreadsheet has no other numbers than
/// floating-point ones, and nothing is calculated with them here.
#[allow(clippy::cast_precision_loss)]
fn in_units(amount: i64) -> f64 {
    amount as f64 / 100.0
}

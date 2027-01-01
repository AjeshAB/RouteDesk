//! The empty spreadsheet to fill in.

use domain::site_imports::{ColumnKind, ImportColumn, ImportColumns, MAX_ROWS, SHEET_NAME};
use rust_xlsxwriter::{
    Color, DataValidation, DataValidationErrorStyle, Format, FormatAlign, Formula, Workbook,
    Worksheet, XlsxError,
};

use crate::DocumentError;

/// Name of the hidden sheet with the choices of the drop-down lists.
const LISTS_SHEET: &str = "Lists";
/// Row of the column names, counted from 0. Headings stand above it.
const HEADER_ROW: u32 = 1;

/// Draws the template: a sheet with a column for everything that can be
/// imported, and a guide that explains each of them.
pub fn site_import_template(columns: &ImportColumns) -> Result<Vec<u8>, DocumentError> {
    draw(columns).map_err(|error| DocumentError::Write(error.to_string()))
}

fn draw(columns: &ImportColumns) -> Result<Vec<u8>, XlsxError> {
    let columns: Vec<_> = columns.iter().collect();
    let mut workbook = Workbook::new();
    draw_sites(workbook.add_worksheet(), &columns)?;
    draw_guide(workbook.add_worksheet(), &columns)?;
    draw_lists(workbook.add_worksheet(), &columns)?;
    workbook.save_to_buffer()
}

/// The sheet to fill in.
fn draw_sites(sheet: &mut Worksheet, columns: &[&ImportColumn]) -> Result<(), XlsxError> {
    sheet.set_name(SHEET_NAME)?;
    sheet.set_freeze_panes(HEADER_ROW + 1, 1)?;
    let heading = Format::new()
        .set_bold()
        .set_font_color(Color::RGB(0x2563EB));
    let last_row = HEADER_ROW + u32::try_from(MAX_ROWS).unwrap_or(u32::MAX - HEADER_ROW);
    let mut last_group = "";
    for (index, column) in (0..).zip(columns) {
        if column.group != last_group {
            sheet.write_with_format(0, index, &column.group, &heading)?;
            last_group = &column.group;
        }
        sheet.write_with_format(HEADER_ROW, index, &column.header, &header_format(column))?;
        sheet.set_column_width(index, width_of(column))?;
        sheet.set_column_format(index, &cell_format(column.kind))?;
        if let Some(choices) = choices_of(index, column) {
            sheet.add_data_validation(HEADER_ROW + 1, index, last_row, index, &choices)?;
        }
    }
    Ok(())
}

/// The sheet that explains the columns.
fn draw_guide(sheet: &mut Worksheet, columns: &[&ImportColumn]) -> Result<(), XlsxError> {
    sheet.set_name("Guide")?;
    let bold = Format::new().set_bold();
    let wrapped = Format::new().set_text_wrap().set_align(FormatAlign::Top);
    let rules = [
        "Fill in the sheet “Sites”, one row for each ISP link.".to_owned(),
        "For a second link at the same location, add a row and repeat only the location name."
            .to_owned(),
        "Leave out the link columns for a location without a link.".to_owned(),
        "You can delete columns that you do not need and change their order. Keep the names."
            .to_owned(),
        "Do not put passwords in this file. Add them in RouteDesk, where they are encrypted."
            .to_owned(),
        format!("One file can hold {MAX_ROWS} rows."),
    ];
    sheet.write_with_format(0, 0, "How to fill in this file", &bold)?;
    let mut row = 1;
    for rule in rules {
        sheet.write(row, 0, rule)?;
        row += 1;
    }
    row += 1;
    for (index, title) in (0..).zip(["Column", "Heading", "Required", "What to enter"]) {
        sheet.write_with_format(row, index, title, &bold)?;
    }
    for column in columns {
        row += 1;
        sheet.write_with_format(row, 0, &column.header, &wrapped)?;
        sheet.write_with_format(row, 1, &column.group, &wrapped)?;
        sheet.write_with_format(
            row,
            2,
            if column.is_required { "Yes" } else { "" },
            &wrapped,
        )?;
        sheet.write_with_format(row, 3, advice_for(column), &wrapped)?;
    }
    for (index, width) in (0..).zip([34, 24, 10, 70]) {
        sheet.set_column_width(index, width)?;
    }
    Ok(())
}

/// The choices of the drop-down lists. They are cells, because a list written
/// into the rule itself may only have 255 characters.
fn draw_lists(sheet: &mut Worksheet, columns: &[&ImportColumn]) -> Result<(), XlsxError> {
    sheet.set_name(LISTS_SHEET)?;
    sheet.set_hidden(true);
    for (index, column) in (0..).zip(columns) {
        for (row, option) in (0..).zip(&column.options) {
            sheet.write(row, index, option)?;
        }
    }
    Ok(())
}

/// The drop-down list of a column, if it has one.
fn choices_of(index: u16, column: &ImportColumn) -> Option<DataValidation> {
    let rule = DataValidation::new();
    let rule = match (column.kind, column.options.len()) {
        (ColumnKind::YesNo, _) => rule.allow_list_strings(&["Yes", "No"]).ok()?,
        (_, 0) => return None,
        (_, count) => {
            let letters = rust_xlsxwriter::column_number_to_name(index);
            let range = format!("={LISTS_SHEET}!${letters}$1:${letters}${count}");
            rule.allow_list_formula(Formula::new(range))
        }
    };
    // A hint only. RouteDesk checks the file itself and explains mistakes better.
    Some(rule.set_error_style(DataValidationErrorStyle::Warning))
}

fn header_format(column: &ImportColumn) -> Format {
    let format = Format::new()
        .set_bold()
        .set_text_wrap()
        .set_align(FormatAlign::Top)
        .set_background_color(Color::RGB(0xF1F0EC));
    if column.is_required {
        format.set_background_color(Color::RGB(0xFDE68A))
    } else {
        format
    }
}

/// How cells of a column behave. Text columns keep what is typed: a circuit ID
/// must not lose its zeros or turn into a date.
fn cell_format(kind: ColumnKind) -> Format {
    match kind {
        ColumnKind::Text => Format::new().set_num_format("@"),
        ColumnKind::Date => Format::new().set_num_format("dd/mm/yyyy"),
        _ => Format::new(),
    }
}

fn width_of(column: &ImportColumn) -> f64 {
    match column.key.as_str() {
        "name" | "address" => 30.0,
        _ => 18.0,
    }
}

/// What to enter, for the guide.
fn advice_for(column: &ImportColumn) -> String {
    let general = match column.kind {
        ColumnKind::Text if column.options.is_empty() => "Text.",
        ColumnKind::Number => "A number.",
        ColumnKind::WholeNumber => "A whole number.",
        ColumnKind::Date => "A date, such as 31/12/2027.",
        ColumnKind::YesNo => "Yes or No.",
        ColumnKind::Text | ColumnKind::Choice if column.options.is_empty() => {
            "A choice from a list that is still empty in RouteDesk."
        }
        ColumnKind::Text | ColumnKind::Choice => "Pick from the list.",
    };
    let special = match column.key.as_str() {
        "name" => "Unique within the project. Repeat it for each further link.",
        "status" => "Active if empty.",
        "isp_id" => "Required for every link.",
        "country_code" => "Can stay empty while RouteDesk has only one country.",
        "is_installed" => "Yes skips the installation stages. No starts with a request.",
        "live_on" => "The day the link went live. Counts as already working.",
        _ => "",
    };
    format!("{general} {special}").trim_end().to_owned()
}

//! Tests of reading and drawing spreadsheets.

use domain::{
    shared::DomainError,
    site_imports::{Cell, SheetRow},
};
use rust_xlsxwriter::{ExcelDateTime, Format, Formula, Workbook};

use super::read_site_import;

/// What the person is told about a file that is refused.
fn refusal(file: &[u8]) -> String {
    let DomainError::Validation(fields) = read_site_import(file).unwrap_err() else {
        panic!("expected a validation error");
    };
    fields["file"].clone()
}

#[test]
fn reads_cells_as_they_look() {
    let mut workbook = Workbook::new();
    workbook.add_worksheet().write(0, 0, "Notes").unwrap();
    let sheet = workbook.add_worksheet().set_name("Sites").unwrap();
    let date = Format::new().set_num_format("dd/mm/yyyy");
    let time = Format::new().set_num_format("hh:mm");
    sheet.write(0, 0, "Location").unwrap();
    for (column, header) in (0..).zip(["Location name", "Day", "Time", "Number", "Tick", "Sum"]) {
        sheet.write(1, column, header).unwrap();
    }
    sheet.write(3, 0, "  Kochi ").unwrap();
    let day = ExcelDateTime::from_ymd(2027, 4, 5).unwrap();
    sheet.write_with_format(3, 1, &day, &date).unwrap();
    let noon = ExcelDateTime::from_hms(12, 30, 0).unwrap();
    sheet.write_with_format(3, 2, &noon, &time).unwrap();
    sheet.write(3, 3, 682_001).unwrap();
    sheet.write(3, 4, true).unwrap();
    sheet
        .write_formula(3, 5, Formula::new("=1/0").set_result("#DIV/0!"))
        .unwrap();
    // Far away, and so not looked at.
    sheet.write(1_048_575, 16_383, "x").unwrap();

    let sheet = read_site_import(&workbook.save_to_buffer().unwrap()).unwrap();
    assert_eq!(sheet.headers[0], "Location name");
    assert_eq!(
        sheet.rows,
        [SheetRow {
            number: 4,
            cells: vec![
                Cell::Text("Kochi".to_owned()),
                Cell::Date("2027-04-05".parse().unwrap()),
                Cell::Text("12:30".to_owned()),
                Cell::Number(682_001.0),
                Cell::YesNo(true),
                Cell::Broken,
            ],
        }]
    );
}

#[test]
fn explains_files_that_it_cannot_use() {
    assert!(refusal(b"Location name,City\nKochi,Kochi").contains("could not be read"));
    let mut workbook = Workbook::new();
    workbook.add_worksheet().write(0, 0, "Site").unwrap();
    let file = workbook.save_to_buffer().unwrap();
    assert!(refusal(&file).contains("no column named"));
}

#[test]
fn refuses_files_that_unpack_to_too_much() {
    use std::io::{Cursor, Read, Write, copy, repeat};
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    archive
        .start_file("bomb", zip::write::SimpleFileOptions::default())
        .unwrap();
    copy(&mut repeat(0).take(60 * 1024 * 1024), &mut archive).unwrap();
    archive.flush().unwrap();
    let file = archive.finish().unwrap().into_inner();
    assert!(file.len() < 1024 * 1024);
    assert!(refusal(&file).contains("too large"));
}

#[test]
fn refuses_rows_padded_far_to_the_right() {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet().set_name("Sites").unwrap();
    sheet.write(0, 0, "Location name").unwrap();
    // Small on disk, but each row would be filled up to its last column.
    for row in 1..1_000 {
        sheet.write(row, 900, "x").unwrap();
    }
    let file = workbook.save_to_buffer().unwrap();
    assert!(refusal(&file).contains("too large"));
}

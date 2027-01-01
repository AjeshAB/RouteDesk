//! Draws an invoice with more lines than fit on a page.

use chrono::NaiveDate;
use domain::{
    invoices::{Invoice, InvoiceDetails, InvoiceKind, InvoiceLine, InvoiceStatus, LineTax, Party},
    tax::PlaceOfSupply,
};
use uuid::Uuid;

use super::{invoice_pdf, title_of};

fn day(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

fn party(name: &str) -> Party {
    Party {
        name: name.to_owned(),
        address: vec![
            "12 MG Road".to_owned(),
            "Kochi 682001".to_owned(),
            "India".to_owned(),
        ],
        tax_number_label: "GST number".to_owned(),
        tax_number: Some("32AAACA1234A1Z5".to_owned()),
        region: Some("Kerala (32)".to_owned()),
        email: Some("accounts@example.com".to_owned()),
        phone: None,
        payment_details: Some("Example Bank, account 000111222\nIFSC EXAM0000001".to_owned()),
        footer: Some("Thank you for your business.".to_owned()),
    }
}

fn line(number: i64) -> InvoiceLine {
    let tax = |name: &str| LineTax {
        name: name.to_owned(),
        rate_bp: 900,
        amount: 54_000,
    };
    InvoiceLine {
        id: Uuid::nil(),
        charge_id: None,
        tax_category_id: None,
        description: format!(
            "Internet plan {number}, 200 Mbps with a static IP address and support"
        ),
        place: "Kochi head office, Jio K-0001".to_owned(),
        service_code: Some("998422".to_owned()),
        period_start: day("2027-01-01"),
        period_end: day("2027-03-31"),
        unit_price: 200_000,
        quantity_milli: 3000,
        discount_bp: 0,
        net: 600_000,
        credited: 0,
        taxes: vec![tax("CGST"), tax("SGST")],
    }
}

fn invoice(lines: i64) -> InvoiceDetails {
    InvoiceDetails {
        invoice: Invoice {
            id: Uuid::nil(),
            kind: InvoiceKind::Invoice,
            number: Some("RD/26-27/00001".to_owned()),
            status: InvoiceStatus::Unpaid,
            project_id: Uuid::nil(),
            project_name: "Acme".to_owned(),
            buyer_name: "Acme".to_owned(),
            issued_on: Some(day("2027-01-01")),
            due_on: Some(day("2027-01-16")),
            currency: "INR".to_owned(),
            net: 600_000 * lines,
            tax: 108_000 * lines,
            total: 708_000 * lines,
            paid: 0,
            credited: 0,
            open: 708_000 * lines,
            created_at: chrono::DateTime::UNIX_EPOCH,
        },
        billing_profile_id: Uuid::nil(),
        seller_id: Uuid::nil(),
        place: PlaceOfSupply {
            country: "IN".to_owned(),
            region: Some("KL".to_owned()),
        },
        is_zero_rated: false,
        seller: party("RouteDesk Networks Pvt Ltd"),
        buyer: party("Acme Stores Pvt Ltd"),
        place_of_supply: "Kerala (32)".to_owned(),
        note: None,
        corrects: None,
        lines: (1..=lines).map(line).collect(),
        payments: vec![],
        credit_notes: vec![],
    }
}

/// Set `SAVE_PDF` to a folder to look at the result.
#[test]
fn draws_one_page_or_several() {
    for (lines, name) in [(3, "short.pdf"), (40, "long.pdf")] {
        let file = invoice_pdf(&invoice(lines)).unwrap();
        assert!(file.starts_with(b"%PDF"));
        if let Ok(folder) = std::env::var("SAVE_PDF") {
            std::fs::write(format!("{folder}/{name}"), file).unwrap();
        }
    }
}

#[test]
fn only_a_registered_seller_sends_tax_invoices() {
    let mut invoice = invoice(1);
    assert_eq!(title_of(&invoice), "Tax invoice");
    invoice.seller.tax_number = None;
    assert_eq!(title_of(&invoice), "Invoice");
}

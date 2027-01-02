//! Files and emails: PDF documents, spreadsheets, reports and QR codes, made and read from data that the services loaded.
//!
//! Everything is drawn by this program itself, without a browser or an outside
//! service, so customer data stays on our own server. The fonts are in `fonts`.

mod email_report;
mod error;
mod finance_report;
mod format;
mod invoice;
mod pdf;
mod qr_code;
mod site_import;
mod ticket_export;

pub use email_report::{ReportFrame, WrittenReport, email_report};
pub use error::DocumentError;
pub use finance_report::finance_report;
pub use invoice::invoice_pdf;
pub use qr_code::qr_code_svg;
pub use site_import::{read_site_import, site_import_template};
pub use ticket_export::ticket_export;

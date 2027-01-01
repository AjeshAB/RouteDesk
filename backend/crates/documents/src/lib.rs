//! PDF documents, drawn from data that the services loaded.
//!
//! Everything is drawn by this program itself, without a browser or an outside
//! service, so customer data stays on our own server. The fonts are in `fonts`.

mod error;
mod format;
mod invoice;
mod pdf;

pub use error::DocumentError;
pub use invoice::invoice_pdf;

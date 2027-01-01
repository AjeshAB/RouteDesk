//! The spreadsheet for importing locations: the empty template, and reading a
//! filled-in one.

mod archive_size;
mod read;
mod template;
#[cfg(test)]
mod tests;

pub use read::read_site_import;
pub use template::site_import_template;

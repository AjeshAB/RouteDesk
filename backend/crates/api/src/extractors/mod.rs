//! Reading requests in a uniform way.

mod client;
mod file;
mod input;
mod signed_in;

pub use client::Client;
pub use file::ApiFile;
pub use input::{ApiJson, ApiPath, ApiQuery};
pub use signed_in::{CurrentSession, CurrentUser};

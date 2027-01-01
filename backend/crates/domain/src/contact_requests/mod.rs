//! Messages that visitors send with the contact form of the public website.

mod contact_request;
mod limits;
mod site_count;

pub use contact_request::ContactRequestInput;
pub use limits::{MAX_PER_ADDRESS_PER_HOUR, MAX_PER_HOUR};
pub use site_count::SiteCount;

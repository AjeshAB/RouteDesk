//! Shared set-up for the tests.

mod records;
mod test_app;
mod test_client;

pub use records::{
    add_link, add_location, add_project, id_of, link_details, location_details, option_id,
};
pub use test_app::{PASSWORD, TestApp};
pub use test_client::TestClient;

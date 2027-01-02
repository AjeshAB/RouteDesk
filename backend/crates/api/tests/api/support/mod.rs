//! Shared set-up for the tests.

mod billing;
mod isp_payments;
mod records;
mod test_app;
mod test_client;
mod tickets;

pub use billing::{
    BilledProject, add_billed_project, add_charge, add_example_charges, add_seller, months_later,
    profile_details, quarterly, run_billing, seller_details, today,
};
pub use isp_payments::{add_cost, isp_dues, linked_costs, pay_isp, payment_for};
pub use records::{
    add_link, add_live_link, add_location, add_project, id_of, link_details, location_details,
    option_id,
};
pub use test_app::{PASSWORD, TestApp};
pub use test_client::{TestClient, TestResponse};
pub use tickets::{
    add_ticket, condition, join, search, status_change, ticket_details, ticket_option,
};

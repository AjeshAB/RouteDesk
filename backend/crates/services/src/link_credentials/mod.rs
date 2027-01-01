//! Logins of a link: Wi-Fi, router, ISP portal and connection.

mod create_credential;
mod delete_credential;
mod list_credentials;
mod reveal_password;
mod shared;
mod update_credential;

pub use create_credential::create_credential;
pub use delete_credential::delete_credential;
pub use list_credentials::list_credentials;
pub use reveal_password::reveal_password;
pub use update_credential::update_credential;

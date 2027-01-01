//! Creates an Admin, for a new installation or to regain access.
//!
//! Usage: `cargo run --bin create_admin -- <email> <full name>`

use std::{env, error::Error, sync::Arc};

use common::config::AppConfig;
use domain::{sessions::SessionPolicy, shared::DomainError};
use integrations::{files::MemoryStore, mail::LogMailer, ping::IcmpPinger};
use services::{AppContext, ServiceError, users::create_first_admin};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let email = arguments.next();
    let full_name = arguments.collect::<Vec<_>>().join(" ");
    let Some(email) = email.filter(|_| !full_name.is_empty()) else {
        return Err("usage: create_admin <email> <full name>".into());
    };

    let config = AppConfig::from_env()?;
    let ctx = AppContext {
        pool: db::connect(&config.database_url).await?,
        mailer: Arc::new(LogMailer),
        inbox: None,
        // This program does not touch files and pings nobody.
        files: Arc::new(MemoryStore::default()),
        pinger: Arc::new(IcmpPinger::default()),
        app_origin: config.app_origin,
        secret_box: config.secret_box,
        session_policy: SessionPolicy::new(config.session_idle_hours, config.session_max_days),
    };

    match create_first_admin(&ctx, &email, &full_name).await {
        Ok(created) => {
            println!("Admin created: {}", created.user.email);
            println!("Temporary password: {}", created.temporary_password);
            println!("It has to be replaced at the first login.");
            Ok(())
        }
        // Say which field is wrong instead of "check the highlighted fields".
        Err(ServiceError::Domain(DomainError::Validation(fields))) => {
            let problems: Vec<String> = fields
                .iter()
                .map(|(field, message)| format!("{field}: {message}"))
                .collect();
            Err(problems.join("\n").into())
        }
        Err(error) => Err(error.into()),
    }
}

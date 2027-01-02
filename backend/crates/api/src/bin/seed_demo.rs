//! Fills a new installation with made-up customers, sites, links, a day of
//! monitoring and a login for every role, for trying RouteDesk.
//!
//! Usage: `cargo run --bin seed_demo`
//!
//! Every demo login shares one public password, so this refuses to run unless
//! `APP_ORIGIN` and `DATABASE_URL` both point at this computer. Pass
//! `--not-only-local` to run it on a test server that nobody else can reach.
//! The API refuses the demo password wherever `APP_ORIGIN` is not this
//! computer, so open such a server through a tunnel to `localhost`. Running it
//! again adds only what is missing.

use std::{env, error::Error, sync::Arc};

use common::config::AppConfig;
use domain::{
    demo::{DEMO_PASSWORD, is_database_on_this_computer, is_on_this_computer},
    sessions::SessionPolicy,
};
use integrations::{files::MemoryStore, mail::LogMailer, ping::IcmpPinger};
use services::{AppContext, demo::seed_demo};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let not_only_local = env::args()
        .skip(1)
        .any(|argument| argument == "--not-only-local");
    let config = AppConfig::from_env()?;
    if !not_only_local && !is_on_this_computer(&config.app_origin) {
        return Err(format!(
            "APP_ORIGIN is {}, which looks like a real site. Demo logins share a public password, \
             so they must never be added there. On a private test server, run this again with \
             --not-only-local.",
            config.app_origin
        )
        .into());
    }
    if !not_only_local && !is_database_on_this_computer(&config.database_url) {
        return Err(
            "DATABASE_URL points at another computer. Demo logins share a public password, so \
             they must never reach a live database. For a private test database, run this again \
             with --not-only-local."
                .into(),
        );
    }

    let ctx = AppContext {
        pool: db::connect(&config.database_url).await?,
        // Nothing is sent: new tickets may want to email, and the log keeps it.
        mailer: Arc::new(LogMailer),
        inbox: None,
        files: Arc::new(MemoryStore::default()),
        // The made-up checks are stored directly. Nothing is pinged.
        pinger: Arc::new(IcmpPinger::default()),
        app_origin: config.app_origin,
        secret_box: config.secret_box,
        session_policy: SessionPolicy::new(config.session_idle_hours, config.session_max_days),
    };

    let summary = seed_demo(&ctx).await?;
    println!(
        "Added {} projects, {} locations, {} links and {} checks.",
        summary.new_projects, summary.new_locations, summary.new_links, summary.new_checks
    );
    println!();
    println!("Every demo login has the password: {DEMO_PASSWORD}");
    println!();
    let mark = |is_new: bool| if is_new { "" } else { " (there already)" };
    println!(
        "  Admin: {}{}",
        summary.admin_email,
        mark(summary.admin_is_new)
    );
    for person in &summary.people {
        println!("  {}: {}{}", person.role, person.email, mark(person.is_new));
    }
    Ok(())
}

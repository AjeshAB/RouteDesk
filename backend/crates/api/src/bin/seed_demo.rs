//! Fills a new installation with made-up customers, sites, links, a day of
//! monitoring and a login for every role, for trying RouteDesk.
//!
//! Usage: `cargo run --bin seed_demo`
//!
//! Every demo login shares one public password, so this refuses to run unless
//! `APP_ORIGIN` and `DATABASE_URL` both point at this computer. Pass `--not-only-local` to run it on a
//! test server that nobody else can reach. Running it again adds only what is
//! missing.

use std::{env, error::Error, sync::Arc};

use common::config::AppConfig;
use domain::{demo::DEMO_PASSWORD, sessions::SessionPolicy};
use integrations::{files::MemoryStore, mail::LogMailer, ping::IcmpPinger};
use services::{AppContext, demo::seed_demo};

/// Hosts that only this computer can reach.
const LOCAL_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let not_only_local = env::args()
        .skip(1)
        .any(|argument| argument == "--not-only-local");
    let config = AppConfig::from_env()?;
    if !not_only_local && !is_local(&config.app_origin) {
        return Err(format!(
            "APP_ORIGIN is {}, which looks like a real site. Demo logins share a public password, \
             so they must never be added there. On a private test server, run this again with \
             --not-only-local.",
            config.app_origin
        )
        .into());
    }
    if !not_only_local && !is_local_database(&config.database_url) {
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

/// Whether an address such as `http://localhost:3000` is this computer.
fn is_local(address: &str) -> bool {
    LOCAL_HOSTS.contains(&host_of(address))
}

/// Whether the database is on this computer. An address without a host, such
/// as `postgres:///routedesk`, uses this computer's socket.
fn is_local_database(url: &str) -> bool {
    host_of(url).is_empty() || is_local(url)
}

/// The host of an address, without user name, password or port.
fn host_of(address: &str) -> &str {
    let authority = address.split_once("://").map_or(address, |(_, rest)| rest);
    let authority = authority.split(['/', '?']).next().unwrap_or_default();
    // The password may hold any character, so the host starts after the last `@`.
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    // An IPv6 address keeps its brackets, and its colons are not a port.
    match authority.split_once(']') {
        Some((address, _)) => &authority[..=address.len()],
        None => authority.split(':').next().unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::{is_local, is_local_database};

    #[test]
    fn knows_this_computer() {
        assert!(is_local("http://localhost:3000"));
        assert!(is_local("http://127.0.0.1"));
        assert!(is_local("http://[::1]:3000"));
        assert!(!is_local("https://desk.example.com"));
        assert!(!is_local("https://localhost.example.com"));
    }

    #[test]
    fn knows_a_database_on_this_computer() {
        assert!(is_local_database(
            "postgres://routedesk:routedesk@localhost:5433/routedesk"
        ));
        assert!(is_local_database("postgres://me@[::1]/routedesk"));
        assert!(is_local_database("postgres:///routedesk"));
        assert!(!is_local_database(
            "postgres://routedesk:p@ss@db.example.com:5432/routedesk"
        ));
        assert!(!is_local_database(
            "postgres://routedesk:localhost@db.example.com/routedesk"
        ));
    }
}

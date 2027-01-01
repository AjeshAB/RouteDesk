//! Adding every kind of demo record in one go.

use domain::demo::{DEMO_ADMIN_EMAIL, DEMO_PASSWORD};

use super::{
    DemoPerson, add_demo_checks::add_demo_checks, add_demo_people::add_demo_people,
    add_demo_sites::add_demo_sites, demo_admin::demo_admin,
};
use crate::{AppContext, ServiceResult, shared::passwords};

/// What [`seed_demo`] did.
#[derive(Debug)]
pub struct DemoSummary {
    /// Login of the demo Admin.
    pub admin_email: &'static str,
    /// Whether the demo Admin was added now.
    pub admin_is_new: bool,
    /// Every demo login other than the Admin, also those that were there already.
    pub people: Vec<DemoPerson>,
    /// Projects added now.
    pub new_projects: usize,
    /// Locations added now.
    pub new_locations: usize,
    /// Links added now.
    pub new_links: usize,
    /// Made-up checks stored now.
    pub new_checks: usize,
}

/// Adds the demo Admin, the demo customers with their sites and links, a day of
/// checks for their live links, and a login for every role.
///
/// What exists already is kept, so it is safe to run again. Checks no
/// permission, like `create_first_admin`: whoever can run it has the database
/// password anyway. Never expose it through the API.
pub async fn seed_demo(ctx: &AppContext) -> ServiceResult<DemoSummary> {
    let password_hash = passwords::hash(DEMO_PASSWORD.to_owned()).await?;
    let (actor, admin_is_new) = demo_admin(ctx, &password_hash).await?;
    let sites = add_demo_sites(ctx, &actor).await?;
    let new_checks = add_demo_checks(ctx, &sites.monitored).await?;
    let people = add_demo_people(ctx, &actor, &sites.projects, &password_hash).await?;
    Ok(DemoSummary {
        admin_email: DEMO_ADMIN_EMAIL,
        admin_is_new,
        people,
        new_projects: sites.new_projects,
        new_locations: sites.new_locations,
        new_links: sites.new_links,
        new_checks,
    })
}

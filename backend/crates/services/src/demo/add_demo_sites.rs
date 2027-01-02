//! The made-up customers with their sites and links.

use std::collections::BTreeMap;

use chrono::{TimeDelta, Utc};
use domain::{
    access::Actor,
    demo::{DEMO_PROJECTS, DemoLink, DemoProject, DemoSite, Health, demo_address},
    fields::Details,
    links::{LinkInput, NewLink, Stage, StageChange},
    lists::{ListKey, ListOption},
    locations::{LocationInput, NewLocation},
    projects::ProjectInput,
    shared::DomainError,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    AppContext, ServiceResult, links::create_link, links::move_link, locations::create_location,
    projects::create_project,
};

/// What was added.
#[derive(Debug, Default)]
pub(super) struct DemoSites {
    /// Every demo project by name, also those that were there already.
    pub projects: Vec<(String, Uuid)>,
    /// Projects added now.
    pub new_projects: usize,
    /// Locations added now.
    pub new_locations: usize,
    /// Links added now.
    pub new_links: usize,
    /// Live links added now, which need a history of checks.
    pub monitored: Vec<MonitoredLink>,
}

/// A new live link and how it is to behave.
#[derive(Debug, Clone, Copy)]
pub(super) struct MonitoredLink {
    /// The link.
    pub link_id: Uuid,
    /// How it did over the last day.
    pub health: Health,
    /// Tells its pings apart from those of the other links.
    pub seed: u32,
}

/// The choices and ISPs that the records refer to, by name.
struct Choices {
    options: Vec<ListOption>,
    isps: Vec<(String, Uuid)>,
}

impl Choices {
    /// A choice of a list by its label. Empty if someone renamed or removed it.
    fn option(&self, list: ListKey, label: &str) -> Option<Uuid> {
        self.options
            .iter()
            .find(|option| option.list == list && option.label == label)
            .map(|option| option.id)
    }

    /// An ISP by name.
    fn isp(&self, name: &str) -> ServiceResult<Uuid> {
        self.isps
            .iter()
            .find(|(isp, _)| isp == name)
            .map(|(_, id)| *id)
            .ok_or_else(|| {
                DomainError::Conflict(format!(
                    "The ISP {name} is missing. Add it under ISPs, then run this again."
                ))
                .into()
            })
    }
}

/// Adds the demo projects that are missing, each with all its sites and links.
///
/// A project that exists already is left as it is, so this can run twice.
pub(super) async fn add_demo_sites(ctx: &AppContext, actor: &Actor) -> ServiceResult<DemoSites> {
    let mut conn = ctx.pool.acquire().await?;
    let choices = Choices {
        options: db::lists::list(&mut conn).await?,
        isps: db::isps::list(&mut conn)
            .await?
            .into_iter()
            .map(|isp| (isp.name, isp.id))
            .collect(),
    };
    let mut added = DemoSites::default();
    // Links are numbered over the whole catalogue, so each keeps its address
    // whichever projects are added now.
    let mut number = 0;
    for project in DEMO_PROJECTS {
        let links_here: usize = project.sites.iter().map(|site| site.links.len()).sum();
        if let Some(id) = db::projects::find_id_by_name(&mut conn, project.name).await? {
            added.projects.push((project.name.to_owned(), id));
        } else {
            let id = add_project(ctx, actor, &choices, project, number, &mut added).await?;
            added.projects.push((project.name.to_owned(), id));
        }
        number += links_here;
    }
    Ok(added)
}

/// Adds one project with its sites and links. `first` is the number of its
/// first link.
async fn add_project(
    ctx: &AppContext,
    actor: &Actor,
    choices: &Choices,
    project: &DemoProject,
    first: usize,
    added: &mut DemoSites,
) -> ServiceResult<Uuid> {
    let input = ProjectInput {
        name: project.name.to_owned(),
        status: project.status,
        details: Details::default(),
    };
    let project_id = create_project(ctx, actor, input).await?.id;
    added.new_projects += 1;
    let mut number = first;
    for (position, site) in project.sites.iter().enumerate() {
        let location_id = add_site(ctx, actor, choices, project_id, site, position).await?;
        added.new_locations += 1;
        for link in site.links {
            let link_id = add_link(ctx, actor, choices, location_id, link, number).await?;
            added.new_links += 1;
            if link.stage == Stage::Live {
                added.monitored.push(MonitoredLink {
                    link_id,
                    health: link.health,
                    seed: u32::try_from(number).unwrap_or_default(),
                });
            }
            number += 1;
        }
    }
    Ok(project_id)
}

/// Adds a location of a project. `position` numbers it within the project,
/// for its made-up site ID.
async fn add_site(
    ctx: &AppContext,
    actor: &Actor,
    choices: &Choices,
    project_id: Uuid,
    site: &DemoSite,
    position: usize,
) -> ServiceResult<Uuid> {
    let site_id = format!("SITE-{:03}", position + 1);
    let details = BTreeMap::from([("site_id".to_owned(), Value::String(site_id))]);
    let location = LocationInput {
        name: site.name.to_owned(),
        billing_profile_id: None,
        type_id: choices.option(ListKey::LocationType, site.kind),
        product_id: None,
        status: site.status,
        address: None,
        city: Some(site.city.to_owned()),
        country_code: "IN".to_owned(),
        region_code: Some(site.region.to_owned()),
        postal_code: None,
        latitude: Some(site.position.0),
        longitude: Some(site.position.1),
        details: Details::from_values(details),
    };
    let new = NewLocation {
        project_id,
        location,
    };
    Ok(create_location(ctx, actor, new).await?.id)
}

/// Adds a link. A live one has a static address to ping and a latency limit.
/// One that is not live yet gets a ticket, and is moved on to its stage.
async fn add_link(
    ctx: &AppContext,
    actor: &Actor,
    choices: &Choices,
    location_id: Uuid,
    link: &DemoLink,
    number: usize,
) -> ServiceResult<Uuid> {
    let is_live = link.stage == Stage::Live;
    let mut details = BTreeMap::from([
        ("plan_name".to_owned(), json!("Demo plan")),
        (
            "account_id".to_owned(),
            Value::String(format!("DEMO-AC-{:04}", number + 1)),
        ),
    ]);
    if is_live {
        details.extend([
            ("ip_type".to_owned(), json!("Static")),
            (
                "static_ipv4".to_owned(),
                Value::String(demo_address(number).to_string()),
            ),
            ("latency_limit_ms".to_owned(), json!(80)),
        ]);
    }
    let days_live = i64::try_from(30 + number * 11).unwrap_or(30);
    let new = NewLink {
        location_id,
        is_installed: is_live,
        live_on: is_live.then(|| Utc::now().date_naive() - TimeDelta::days(days_live)),
        raise_ticket: !is_live,
        link: LinkInput {
            isp_id: choices.isp(link.isp)?,
            role_id: choices.option(ListKey::LinkRole, link.role),
            connection_type_id: choices.option(ListKey::ConnectionType, link.connection),
            circuit_id: Some(format!("DEMO-{:04}", number + 1)),
            download_mbps: Some(link.speed.0),
            upload_mbps: Some(link.speed.1),
            details: Details::from_values(details),
        },
    };
    let created = create_link(ctx, actor, new).await?;
    let mut stage = created.stage;
    for next in [Stage::Feasibility, Stage::Ordered, Stage::Installation] {
        if is_live || stage == link.stage {
            break;
        }
        let change = StageChange {
            from: stage,
            to: next,
            note: None,
            happened_on: None,
        };
        stage = move_link(ctx, actor, created.id, change).await?.stage;
    }
    Ok(created.id)
}

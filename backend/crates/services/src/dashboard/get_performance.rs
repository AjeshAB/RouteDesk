//! How a customer's links did, and where they are heading.

use std::collections::HashMap;

use chrono::{TimeDelta, Utc};
use domain::{
    access::Actor,
    dashboard::{
        CustomerPerformance, EARLIER_DAYS, LinkPast, LinkPerformance, PERFORMANCE_DAYS,
        RECENT_DAYS, Ranking, add_up_sites, find_insights,
    },
    monitoring::LinkTotals,
};

use super::shared::require_dashboard;
use crate::{AppContext, ServiceResult};

/// Compares the customer's links and sites over the last month.
pub async fn get_performance(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<CustomerPerformance> {
    let user_id = require_dashboard(actor)?;
    let now = Utc::now();
    let days_ago = |days| now - TimeDelta::days(days);
    let mut conn = ctx.pool.acquire().await?;
    let conn = &mut *conn;
    let month = db::dashboard::link_figures(conn, user_id, days_ago(PERFORMANCE_DAYS)).await?;
    let both = days_ago(RECENT_DAYS + EARLIER_DAYS);
    let both = db::dashboard::link_figures(conn, user_id, both).await?;
    let recent = db::dashboard::link_figures(conn, user_id, days_ago(RECENT_DAYS)).await?;

    let links: Vec<_> = month
        .iter()
        .map(|link| LinkPerformance {
            link_id: link.link_id,
            quality_percent: link.times.quality_percent(),
            totals: LinkTotals::new(&link.checks, &link.times),
        })
        .collect();
    let by_site: Vec<_> = month
        .iter()
        .map(|link| (link.location_id, link.checks, link.times))
        .collect();
    let sites = add_up_sites(&by_site);

    let recent: HashMap<_, _> = recent.iter().map(|link| (link.link_id, link)).collect();
    let pasts: Vec<_> = both
        .iter()
        // Without checks in the last week there is nothing to compare.
        .filter_map(|all| recent.get(&all.link_id).map(|recent| (all, recent)))
        .map(|(all, recent)| LinkPast {
            link_id: all.link_id,
            recent: recent.checks,
            recent_times: recent.times,
            earlier: all.checks.without(recent.checks),
            earlier_times: all.times.without(recent.times),
        })
        .collect();

    Ok(CustomerPerformance {
        link_ranking: Ranking::new(
            links
                .iter()
                .map(|link| (link.link_id, link.quality_percent, &link.totals)),
        ),
        site_ranking: Ranking::new(
            sites
                .iter()
                .map(|site| (site.location_id, site.quality_percent, &site.totals)),
        ),
        insights: find_insights(&pasts),
        links,
        sites,
    })
}

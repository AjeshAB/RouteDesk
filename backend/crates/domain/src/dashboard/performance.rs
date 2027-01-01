//! How links and sites did over the last month.

use std::collections::BTreeMap;

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{Insight, Ranking};
use crate::monitoring::{LinkTotals, StatusTimes, Tally};

/// Days that the figures and rankings of the dashboard cover.
pub const PERFORMANCE_DAYS: i64 = 30;

/// Everything on the dashboard that looks back.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CustomerPerformance {
    /// Every link that was checked.
    pub links: Vec<LinkPerformance>,
    /// Every site with such a link.
    pub sites: Vec<SitePerformance>,
    /// Which links did best and worst.
    pub link_ranking: Ranking,
    /// Which sites did best and worst.
    pub site_ranking: Ranking,
    /// Where links are heading, what needs attention first.
    pub insights: Vec<Insight>,
}

/// Figures of a link.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LinkPerformance {
    /// The link.
    pub link_id: Uuid,
    /// Share of the time in which it was neither down nor weak, in percent.
    pub quality_percent: Option<f64>,
    /// Its other figures.
    #[serde(flatten)]
    pub totals: LinkTotals,
}

/// Figures of a site: those of its links together.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SitePerformance {
    /// The location.
    pub location_id: Uuid,
    /// Share of the time in which its links were neither down nor weak.
    pub quality_percent: Option<f64>,
    /// Its other figures.
    #[serde(flatten)]
    pub totals: LinkTotals,
}

/// Adds up the links of each site, given as location, checks and times.
pub fn add_up_sites(links: &[(Uuid, Tally, StatusTimes)]) -> Vec<SitePerformance> {
    let mut sites = BTreeMap::<Uuid, (Tally, StatusTimes)>::new();
    for (location_id, checks, times) in links {
        let site = sites.entry(*location_id).or_default();
        *site = (site.0.plus(*checks), site.1.plus(*times));
    }
    sites
        .into_iter()
        .map(|(location_id, (checks, times))| SitePerformance {
            location_id,
            quality_percent: times.quality_percent(),
            totals: LinkTotals::new(&checks, &times),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_is_the_average_of_its_links() {
        let site = Uuid::from_u128(1);
        let times = |down_seconds, weak_seconds| StatusTimes {
            monitored_seconds: 100,
            down_seconds,
            weak_seconds,
            ..StatusTimes::default()
        };
        let links = [
            (site, Tally::default(), times(20, 0)),
            (site, Tally::default(), times(0, 10)),
            (Uuid::from_u128(2), Tally::default(), times(0, 0)),
        ];
        let sites = add_up_sites(&links);
        assert_eq!(sites.len(), 2);
        assert_eq!(sites[0].totals.uptime_percent, Some(90.0));
        assert_eq!(sites[0].quality_percent, Some(85.0));
        assert_eq!(sites[1].quality_percent, Some(100.0));
    }
}

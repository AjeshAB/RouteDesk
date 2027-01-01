//! The first page of the customer portal.
//!
//! - [`DashboardSite`]: every site with its links as they are now
//! - [`Ranking`]: which links and sites did best and worst
//! - [`Outlook`]: where a link is heading, from its own past

mod outlook;
mod performance;
mod ranking;
mod site;

pub use outlook::{
    EARLIER_DAYS, Insight, LinkPast, Outlook, OutlookReason, RECENT_DAYS, find_insights,
};
pub use performance::{
    CustomerPerformance, LinkPerformance, PERFORMANCE_DAYS, SitePerformance, add_up_sites,
};
pub use ranking::{RANKED, Ranking};
pub use site::{CustomerDashboard, DashboardLink, DashboardSite, site_status};

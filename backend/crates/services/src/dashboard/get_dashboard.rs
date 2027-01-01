//! How a customer's sites are doing now.

use domain::{
    access::Actor,
    dashboard::CustomerDashboard,
    monitoring::{LONGEST_GAP_MINUTES, MonitorFilter},
};

use super::shared::require_dashboard;
use crate::{AppContext, ServiceResult};

/// Loads the customer's sites with their links and latest checks.
pub async fn get_dashboard(ctx: &AppContext, actor: &Actor) -> ServiceResult<CustomerDashboard> {
    let user_id = require_dashboard(actor)?;
    let filter = MonitorFilter {
        visible_to: Some(user_id),
        ..MonitorFilter::default()
    };
    let mut conn = ctx.pool.acquire().await?;
    Ok(CustomerDashboard {
        summary: db::link_monitors::summary(&mut conn, &filter, LONGEST_GAP_MINUTES).await?,
        sites: db::dashboard::sites(&mut conn, user_id).await?,
    })
}

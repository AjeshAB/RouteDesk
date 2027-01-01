//! Helpers for the services of monitoring.

use domain::{
    alerts::AlertTarget,
    links::{Link, Stage},
    monitoring::{Limits, MonitoringDetails},
};
use sqlx::PgConnection;

use crate::ServiceResult;

/// Describes how a link is monitored.
pub(super) async fn describe(
    conn: &mut PgConnection,
    link: &Link,
) -> ServiceResult<MonitoringDetails> {
    let monitor = db::link_monitors::find(conn, link.id).await?;
    let rules = db::alert_rules::list(conn).await?;
    let target = AlertTarget {
        project_id: Some(link.project_id),
        location_id: Some(link.location_id),
        link_id: Some(link.id),
    };
    Ok(MonitoringDetails {
        settings: monitor.settings,
        address: monitor.address.map(|address| address.to_string()),
        is_live: link.stage == Stage::Live,
        status: monitor.status,
        status_since: monitor.status_since,
        last_checked_at: monitor.last_checked_at,
        last_replied_at: monitor.last_replied_at,
        limits: Limits::of_link(&rules, target, &link.details),
    })
}

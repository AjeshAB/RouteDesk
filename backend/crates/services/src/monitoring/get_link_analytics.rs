//! Figures about the past of a link.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{
        AnalyticsRange, HourOfDay, LinkAnalytics, LinkTotals, SeriesPoint, StatusTimes, Tally,
    },
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, links::load_link};

/// Works out uptime, outages, latency, losses and jitter of a link over a range.
pub async fn get_link_analytics(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
    range: AnalyticsRange,
) -> ServiceResult<LinkAnalytics> {
    actor.require(monitoring::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let conn = &mut *conn;
    let link = load_link(conn, actor, link_id).await?;
    let time_zone = db::locations::time_zone(conn, link.location_id).await?;
    let now = Utc::now();
    let from = range.start(now);
    let minutes = range.minutes_per_point();

    let points = if range.needs_single_checks() {
        db::link_checks::points(conn, link_id, from, minutes).await?
    } else {
        db::link_check_slots::points(conn, link_id, from, minutes, &time_zone).await?
    };
    let periods = db::link_status_periods::list(conn, link_id, from).await?;
    let hours = db::link_check_slots::hours_of_day(conn, link_id, from, &time_zone).await?;
    let p95_ms = if range.has_all_checks() {
        db::link_checks::p95(conn, link_id, from).await?
    } else {
        None
    };

    let all_checks = points
        .iter()
        .fold(Tally::default(), |sum, (_, point)| sum.plus(*point));
    Ok(LinkAnalytics {
        from,
        to: now,
        minutes_per_point: minutes,
        totals: LinkTotals::new(&all_checks, &StatusTimes::since(from, &periods)),
        p95_ms,
        promised_uptime_percent: link.details.number("uptime_percent"),
        points: points
            .iter()
            .map(|(at, point)| SeriesPoint::new(*at, point))
            .collect(),
        hours: hours
            .iter()
            .map(|(hour, sums)| HourOfDay {
                hour: *hour,
                avg_ms: sums.avg_ms(),
                loss_percent: sums.loss_percent().unwrap_or_default(),
            })
            .collect(),
        periods,
        time_zone,
    })
}

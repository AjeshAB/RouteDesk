//! Pinging a link right now.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{LinkCheck, Measurement, PINGS_PER_CHECK},
    shared::DomainError,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, links::load_link};

/// Pings a link at any stage and returns every answer. Nothing is stored, so that
/// trying a link out does not change its figures.
pub async fn ping_link(ctx: &AppContext, actor: &Actor, link_id: Uuid) -> ServiceResult<LinkCheck> {
    actor.require(monitoring::PING)?;
    let monitor = {
        // Given back before the pings, which take some seconds.
        let mut conn = ctx.pool.acquire().await?;
        load_link(&mut conn, actor, link_id).await?;
        db::link_monitors::find(&mut conn, link_id).await?
    };
    let address = monitor.address.ok_or_else(|| {
        DomainError::Conflict(
            "This link has no static IP address. Edit the link and add one first.".to_owned(),
        )
    })?;
    let checked_at = Utc::now();
    let answers = ctx
        .pinger
        .ping(address, PINGS_PER_CHECK)
        .await
        .map_err(|error| {
            tracing::error!(%error, "a ping from the page of a link failed");
            DomainError::Conflict(
                "The server is not allowed to send pings. Ask whoever runs it to read \
                 \"Monitoring links\" in backend/README.md."
                    .to_owned(),
            )
        })?;
    Ok(LinkCheck {
        checked_at,
        address: address.to_string(),
        measurement: Measurement::new(answers),
    })
}

//! Helpers for the services of the dashboard.

use domain::{
    access::{
        Actor,
        catalogue::{dashboard, links, locations, monitoring},
    },
    shared::DomainError,
};
use uuid::Uuid;

use crate::shared::require_customer;

/// Stops with an error unless the person is a customer who may see everything
/// that the dashboard is made of.
pub(super) fn require_dashboard(actor: &Actor) -> Result<Uuid, DomainError> {
    for permission in [
        dashboard::VIEW,
        locations::VIEW,
        links::VIEW,
        monitoring::VIEW,
    ] {
        actor.require(permission)?;
    }
    require_customer(actor)
}

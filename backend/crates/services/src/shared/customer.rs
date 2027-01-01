//! Services that are only for customers.

use domain::{access::Actor, shared::DomainError};
use uuid::Uuid;

/// Stops with an error if the person is not a customer. Staff have services of
/// their own, which show everything. Returns whose records to show.
pub(crate) fn require_customer(actor: &Actor) -> Result<Uuid, DomainError> {
    actor.limited_to().ok_or_else(|| {
        DomainError::Forbidden("This page is for customers. Use the pages of staff.".to_owned())
    })
}

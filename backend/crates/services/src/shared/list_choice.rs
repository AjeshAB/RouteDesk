//! Checking choices from the editable lists.

use domain::{
    lists::{ListKey, ListOption},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Loads a chosen option and checks that it is from the right list.
///
/// The database only knows that it is an option of some list. A link role as the
/// type of a location would pass there.
pub(crate) async fn load_choice(
    conn: &mut PgConnection,
    field: &'static str,
    list: ListKey,
    id: Option<Uuid>,
) -> ServiceResult<Option<ListOption>> {
    let Some(id) = id else { return Ok(None) };
    let option = db::lists::find(conn, id)
        .await?
        .filter(|option| option.list == list)
        .ok_or_else(|| DomainError::field(field, "Choose one of the options."))?;
    Ok(Some(option))
}

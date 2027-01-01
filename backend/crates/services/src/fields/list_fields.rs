//! Describing the optional details of each kind of record.

use domain::{
    access::Actor,
    fields::{RecordFields, RecordKind},
};

use crate::{AppContext, ServiceResult, shared::load_fields};

/// Lists the fields of every kind of record, hidden ones included: the settings
/// page and old lines of a history name them too.
///
/// Needs no permission besides a login, because every form is built from it.
/// Customers do not learn about internal or hidden fields.
pub async fn list_fields(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<RecordFields>> {
    let mut conn = ctx.pool.acquire().await?;
    let mut records = Vec::new();
    for record in RecordKind::ALL {
        let fields = load_fields(&mut conn, record).await?;
        records.push(if actor.is_customer() {
            fields.for_customers()
        } else {
            fields
        });
    }
    Ok(records)
}

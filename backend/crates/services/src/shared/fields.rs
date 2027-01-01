//! The fields of a record, as an administrator set them up.

use domain::{
    access::Actor,
    fields::{Details, RecordFields, RecordKind},
};
use sqlx::PgConnection;

use crate::ServiceResult;

/// Loads the fields of one kind of record.
pub(crate) async fn load_fields(
    conn: &mut PgConnection,
    record: RecordKind,
) -> ServiceResult<RecordFields> {
    let settings = db::field_settings::list(conn, record).await?;
    let custom = db::custom_fields::list(conn, record).await?;
    Ok(RecordFields::new(record, &settings, &custom))
}

/// Takes internal and hidden details out of records that go to a customer. Staff
/// get everything.
pub(crate) async fn hide_from_customer<'a>(
    conn: &mut PgConnection,
    actor: &Actor,
    record: RecordKind,
    details: impl IntoIterator<Item = &'a mut Details>,
) -> ServiceResult<()> {
    if actor.is_customer() {
        let fields = load_fields(conn, record).await?;
        for details in details {
            details.hide_internal(&fields);
        }
    }
    Ok(())
}

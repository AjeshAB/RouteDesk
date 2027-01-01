//! Taking turns when several copies of the program look after tickets.

use sqlx::PgConnection;

/// Lets one copy of the program work at a time. Returns `false` if another one is
/// busy. Lasts until the transaction ends.
pub async fn try_lock(conn: &mut PgConnection) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT pg_try_advisory_xact_lock(hashtext('routedesk tickets')) AS "is_free!""#
    )
    .fetch_one(conn)
    .await
}

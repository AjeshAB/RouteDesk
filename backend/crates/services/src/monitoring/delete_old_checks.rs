//! Removing single checks after some time.

use domain::monitoring::KEEP_CHECKS_DAYS;
use sqlx::PgPool;

use crate::ServiceResult;

/// Removes checks that are older than we keep them, and returns how many. The sums
/// for every half hour stay. Runs on a timer, without a person.
pub async fn delete_old_checks(pool: &PgPool) -> ServiceResult<u64> {
    let mut conn = pool.acquire().await?;
    Ok(db::link_checks::delete_old(&mut conn, KEEP_CHECKS_DAYS).await?)
}

//! The `staff_absences` table: who is away.

use domain::teams::StaffAbsence;
use sqlx::PgConnection;
use uuid::Uuid;

/// Whether a person is away.
pub async fn find(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<StaffAbsence> {
    let row = sqlx::query!(
        "SELECT back_at FROM staff_absences
         WHERE user_id = $1 AND (back_at IS NULL OR back_at > now())",
        user_id
    )
    .fetch_optional(conn)
    .await?;
    Ok(StaffAbsence {
        is_away: row.is_some(),
        back_at: row.and_then(|row| row.back_at),
    })
}

/// Stores whether a person is away.
pub async fn set(
    conn: &mut PgConnection,
    user_id: Uuid,
    absence: StaffAbsence,
) -> sqlx::Result<()> {
    if absence.is_away {
        sqlx::query!(
            "INSERT INTO staff_absences (user_id, back_at) VALUES ($1, $2)
             ON CONFLICT (user_id) DO UPDATE SET back_at = EXCLUDED.back_at",
            user_id,
            absence.back_at
        )
        .execute(conn)
        .await?;
    } else {
        sqlx::query!("DELETE FROM staff_absences WHERE user_id = $1", user_id)
            .execute(conn)
            .await?;
    }
    Ok(())
}

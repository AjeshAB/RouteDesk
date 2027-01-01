//! The `ticket_settings` table, which has a single row.

use domain::tickets::{TicketSettings, TicketSettingsInput};
use sqlx::PgConnection;

/// Loads the settings.
pub async fn load(conn: &mut PgConnection) -> sqlx::Result<TicketSettings> {
    let row = sqlx::query!(
        "SELECT id, code_prefix, new_status_id, reopen_status_id FROM ticket_settings"
    )
    .fetch_one(conn)
    .await?;
    Ok(TicketSettings {
        id: row.id,
        input: TicketSettingsInput {
            code_prefix: row.code_prefix,
            new_status_id: row.new_status_id,
            reopen_status_id: row.reopen_status_id,
        },
    })
}

/// Makes others who change the settings or lists of tickets wait until this
/// transaction ends. The lists depend on each other, so two changes that are
/// fine on their own could break a rule together.
pub async fn lock(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!("SELECT id FROM ticket_settings FOR UPDATE")
        .fetch_one(conn)
        .await?;
    Ok(())
}

/// Stores changed settings.
pub async fn update(conn: &mut PgConnection, input: &TicketSettingsInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_settings SET code_prefix = $1, new_status_id = $2, reopen_status_id = $3",
        input.code_prefix,
        input.new_status_id,
        input.reopen_status_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

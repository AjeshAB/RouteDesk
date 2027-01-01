//! The `ticket_email_settings` table, which has a single row, and
//! `ticket_email_messages`.

use domain::ticket_emails::{TicketEmailMessage, TicketEmailSettings, TicketEmailSettingsInput};
use sqlx::PgConnection;

use crate::stored::parse_stored;

/// Loads the settings.
pub async fn load(conn: &mut PgConnection) -> sqlx::Result<TicketEmailSettings> {
    let row = sqlx::query!("SELECT id, type_id, accepts_anyone FROM ticket_email_settings")
        .fetch_one(&mut *conn)
        .await?;
    let messages = sqlx::query!("SELECT event, is_on, text FROM ticket_email_messages")
        .fetch_all(conn)
        .await?
        .into_iter()
        .map(|row| {
            Ok(TicketEmailMessage {
                event: parse_stored(&row.event)?,
                is_on: row.is_on,
                text: row.text,
            })
        })
        .collect::<sqlx::Result<_>>()?;
    Ok(TicketEmailSettings {
        id: row.id,
        input: TicketEmailSettingsInput {
            type_id: row.type_id,
            accepts_anyone: row.accepts_anyone,
            messages,
        },
    })
}

/// Makes others who change the settings wait until this transaction ends.
pub async fn lock(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!("SELECT id FROM ticket_email_settings FOR UPDATE")
        .fetch_one(conn)
        .await?;
    Ok(())
}

/// Stores changed settings.
pub async fn update(conn: &mut PgConnection, input: &TicketEmailSettingsInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE ticket_email_settings SET type_id = $1, accepts_anyone = $2",
        input.type_id,
        input.accepts_anyone
    )
    .execute(&mut *conn)
    .await?;
    for message in &input.messages {
        sqlx::query!(
            "UPDATE ticket_email_messages SET is_on = $2, text = $3 WHERE event = $1",
            message.event.as_str(),
            message.is_on,
            message.text
        )
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

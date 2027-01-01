//! Changing what customers are emailed about.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    ticket_emails::{TicketEmailEvent, TicketEmailSettings, TicketEmailSettingsInput},
};

use crate::{AppContext, ServiceResult, shared::record_change};

/// Changes the settings. Emails that wait already still go out.
pub async fn update_ticket_email_settings(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketEmailSettingsInput,
) -> ServiceResult<TicketEmailSettings> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    db::ticket_email_settings::lock(&mut tx).await?;
    let before = db::ticket_email_settings::load(&mut tx).await?;
    let types = db::ticket_types::list(&mut tx).await?;
    let input = input.checked(&types)?;
    db::ticket_email_settings::update(&mut tx, &input).await?;
    let after = db::ticket_email_settings::load(&mut tx).await?;

    let type_name = |id| {
        let found = types.iter().find(|item| item.id == id);
        found.map(|item| &item.input.name)
    };
    let (old, new) = (&before.input, &after.input);
    let mut changes = Changes::default()
        .compare(
            "email_type",
            &type_name(old.type_id),
            &type_name(new.type_id),
        )
        .compare(
            "anyone_raises_by_email",
            &old.accepts_anyone,
            &new.accepts_anyone,
        );
    for event in TicketEmailEvent::ALL {
        let find = |input: &TicketEmailSettingsInput| {
            let message = input.messages.iter().find(|it| it.event == event).cloned();
            message.map(|it| (it.is_on, it.text)).unzip()
        };
        let ((old_on, old_text), (new_on, new_text)) = (find(old), find(new));
        let name = event.as_str();
        changes = changes
            .compare(&format!("email_{name}_is_sent"), &old_on, &new_on)
            .compare(&format!("email_{name}_text"), &old_text, &new_text);
    }
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, after.id),
        ChangeAction::Updated,
        changes,
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

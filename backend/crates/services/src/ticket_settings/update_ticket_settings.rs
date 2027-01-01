//! Changing the settings that apply to every ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    tickets::{TicketSettings, TicketSettingsInput},
};

use super::shared::load_options;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Changes the settings. Tickets that exist keep their code.
pub async fn update_ticket_settings(
    ctx: &AppContext,
    actor: &Actor,
    input: TicketSettingsInput,
) -> ServiceResult<TicketSettings> {
    actor.require(tickets::CONFIGURE)?;
    let mut tx = ctx.pool.begin().await?;
    db::ticket_settings::lock(&mut tx).await?;
    let options = load_options(&mut tx).await?;
    let input = input.checked(&options.statuses)?;
    db::ticket_settings::update(&mut tx, &input).await?;
    let after = db::ticket_settings::load(&mut tx).await?;
    let status_name = |id| {
        let status = options.statuses.iter().find(|status| status.id == id);
        status.map(|status| &status.input.name)
    };
    let (old, new) = (&options.settings.input, &after.input);
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, after.id),
        ChangeAction::Updated,
        Changes::default()
            .compare("code_prefix", &old.code_prefix, &new.code_prefix)
            .compare(
                "new_status",
                &status_name(old.new_status_id),
                &status_name(new.new_status_id),
            )
            .compare(
                "reopen_status",
                &status_name(old.reopen_status_id),
                &status_name(new.reopen_status_id),
            ),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

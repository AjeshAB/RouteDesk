//! Changing the settings that apply to every ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    change_log::{ChangeAction, Changes, EntityType},
    links::Stage,
    shared::DomainError,
    tickets::{TicketSettings, TicketSettingsInput},
};
use uuid::Uuid;

use super::shared::load_options;
use crate::{AppContext, ServiceResult, shared::record_change, tickets::refresh_all_clocks};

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
    let input = input.checked(&options.statuses, &options.types)?;
    let teams = db::teams::list(&mut tx).await?;
    let has_team = |id: Uuid| teams.iter().any(|team| team.id == id);
    if !input.stage_teams.iter().all(|item| has_team(item.team_id)) {
        return Err(DomainError::field("stage_teams", "Choose one of the options.").into());
    }
    db::ticket_settings::update(&mut tx, &input).await?;
    let after = db::ticket_settings::load(&mut tx).await?;
    let status_name = |id| {
        let status = options.statuses.iter().find(|status| status.id == id);
        status.map(|status| &status.input.name)
    };
    let type_name = |id: Option<Uuid>| {
        let found = options.types.iter().find(|item| Some(item.id) == id);
        found.map(|item| &item.input.name)
    };
    let team_name = |settings: &TicketSettingsInput, stage| {
        let id = settings.team_at(stage)?;
        teams
            .iter()
            .find(|team| team.id == id)
            .map(|team| &team.name)
    };
    let (old, new) = (&options.settings.input, &after.input);
    let mut changes = Changes::default()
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
        )
        .compare("reopen_days", &old.reopen_days, &new.reopen_days)
        .compare(
            "new_link_type",
            &type_name(old.connection_type_id),
            &type_name(new.connection_type_id),
        );
    changes = changes
        .compare(
            "link_down_type",
            &type_name(old.link_down_type_id),
            &type_name(new.link_down_type_id),
        )
        .compare(
            "link_down_minutes",
            &old.link_down_minutes,
            &new.link_down_minutes,
        )
        .compare(
            "isp_payment_type",
            &type_name(old.payment_type_id),
            &type_name(new.payment_type_id),
        )
        .compare("payment_days", &old.payment_days, &new.payment_days)
        .compare("warn_percent", &old.warn_percent, &new.warn_percent);
    for stage in Stage::ALL {
        changes = changes.compare(
            &format!("team_at_{}", stage.as_str()),
            &team_name(old, stage),
            &team_name(new, stage),
        );
    }
    record_change(
        &mut tx,
        actor,
        (EntityType::TicketSetting, after.id),
        ChangeAction::Updated,
        changes,
    )
    .await?;
    if old.warn_percent != new.warn_percent {
        refresh_all_clocks(&mut tx).await?;
    }
    tx.commit().await?;
    Ok(after)
}

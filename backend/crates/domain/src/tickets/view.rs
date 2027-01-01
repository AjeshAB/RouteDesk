//! Saved views: filters, columns and layout under a name.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{TicketFields, TicketQuery, TicketViewer};
use crate::{
    access::{Actor, catalogue::tickets},
    shared::{DomainError, Validator, stored_enum, tidy_required},
};

/// Most entries of each list in a view.
const MAX_ENTRIES: usize = 200;

stored_enum! {
    /// How tickets are laid out.
    pub enum TicketLayout {
        /// As rows of a table.
        List = "list",
        /// As cards in columns.
        Board = "board",
    }
}

/// Everything that a view keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketViewSettings {
    /// List or board.
    pub layout: TicketLayout,
    /// Filters and order.
    pub query: TicketQuery,
    /// Keys of the fields that the list shows, in order.
    #[serde(default)]
    pub columns: Vec<String>,
    /// Keys of the fields that each card shows, in order.
    #[serde(default)]
    pub card_fields: Vec<String>,
    /// Key of the field that the list is grouped by. Empty for no groups.
    #[serde(default)]
    pub group_by: Option<String>,
    /// Key of the field that gives the board its columns. Empty for the status.
    #[serde(default)]
    pub board_by: Option<String>,
    /// Values of the board's columns that were put in another order. The others
    /// follow. An empty text stands for tickets without a value.
    #[serde(default)]
    pub column_order: Vec<String>,
    /// Values of the board's columns that are not shown.
    #[serde(default)]
    pub hidden_columns: Vec<String>,
}

impl TicketViewSettings {
    /// Checks that everything in it exists.
    pub fn check(&self, fields: &TicketFields, viewer: &TicketViewer) -> Result<(), DomainError> {
        self.query.resolve(fields, viewer)?;
        let are_known = |keys: &[String]| {
            keys.len() <= MAX_ENTRIES && keys.iter().all(|key| fields.find(key).is_some())
        };
        let can_group = |key: &Option<String>| {
            key.as_ref()
                .is_none_or(|key| fields.find(key).is_some_and(|field| field.can_group))
        };
        let is_short = |values: &[String]| {
            values.len() <= MAX_ENTRIES && values.iter().all(|value| value.chars().count() <= 300)
        };
        let message = "Choose from the fields of tickets.";
        Validator::default()
            .check("columns", are_known(&self.columns), message)
            .check("card_fields", are_known(&self.card_fields), message)
            .check("group_by", can_group(&self.group_by), message)
            .check("board_by", can_group(&self.board_by), message)
            .check("column_order", is_short(&self.column_order), message)
            .check("hidden_columns", is_short(&self.hidden_columns), message)
            .finish()
    }
}

/// A saved view.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TicketView {
    /// View id.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Who made it. Empty for views that came with RouteDesk.
    pub owner_id: Option<Uuid>,
    /// Their name.
    pub owner_name: Option<String>,
    /// Whether all staff see it. Otherwise only its owner does.
    pub is_shared: bool,
    /// Whether the person who asks keeps it in the sidebar.
    pub is_pinned: bool,
    /// What it shows.
    pub settings: TicketViewSettings,
}

/// What a person enters for a view.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TicketViewInput {
    /// Its name.
    pub name: String,
    /// Whether all staff see it.
    pub is_shared: bool,
    /// What it shows.
    pub settings: TicketViewSettings,
}

impl TicketViewInput {
    /// Cleans and checks the input.
    pub fn checked(
        self,
        fields: &TicketFields,
        viewer: &TicketViewer,
    ) -> Result<Self, DomainError> {
        let input = Self {
            name: tidy_required(&self.name),
            ..self
        };
        Validator::default()
            .text("name", &input.name, 40)
            .finish()?;
        input.settings.check(fields, viewer)?;
        Ok(input)
    }
}

impl TicketView {
    /// Checks that a person may change or remove this view.
    ///
    /// Shared views belong to everyone, so they need the permission for that.
    /// Another person's private view does not exist for anyone else.
    pub fn require_changeable(&self, actor: &Actor) -> Result<(), DomainError> {
        if self.is_shared {
            actor.require(tickets::SHARE_VIEWS)
        } else if self.owner_id == Some(actor.user_id) {
            Ok(())
        } else {
            Err(DomainError::NotFound("The view"))
        }
    }
}

//! One line in the change log.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::Changes;

/// Kind of record that changed.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    /// A user.
    User,
    /// A role.
    Role,
    /// A role set.
    RoleSet,
    /// A team, with its members.
    Team,
    /// A login on a device.
    Session,
    /// A project, with its contacts and billing profiles.
    Project,
    /// A location, with its contacts.
    Location,
    /// An internet provider, with its contacts.
    Isp,
    /// A link, with its contacts, equipment and logins.
    Link,
    /// A ticket, with its files.
    Ticket,
    /// A status, type, priority or other setting of the helpdesk.
    TicketSetting,
    /// A saved view of tickets.
    TicketView,
    /// A saved filter of the NOC wall.
    NocWallFilter,
    /// A choice in an editable list.
    ListOption,
    /// A field of a form.
    Field,
    /// A rule about who is told what.
    AlertRule,
    /// A report that goes out by email.
    EmailReport,
    /// A time without alerts.
    AlertPause,
    /// What a customer pays for a project, location or link. Has the id of that
    /// record, but a history of its own, because not everyone may see prices.
    Price,
    /// What an ISP costs, kept apart for the same reason.
    Cost,
    /// An invoice or credit note, with its payments.
    Invoice,
    /// A payment to an ISP, with its refunds and files.
    IspPayment,
    /// An expense, with its files. Which kind it is decides who may see it.
    Expense,
    /// One of our own registrations.
    Seller,
    /// A tax category with its rates.
    TaxCategory,
}

impl EntityType {
    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Role => "role",
            Self::RoleSet => "role_set",
            Self::Team => "team",
            Self::Session => "session",
            Self::Project => "project",
            Self::Location => "location",
            Self::Isp => "isp",
            Self::Link => "link",
            Self::Ticket => "ticket",
            Self::TicketSetting => "ticket_setting",
            Self::TicketView => "ticket_view",
            Self::NocWallFilter => "noc_wall_filter",
            Self::ListOption => "list_option",
            Self::Field => "field",
            Self::AlertRule => "alert_rule",
            Self::EmailReport => "email_report",
            Self::AlertPause => "alert_pause",
            Self::Price => "price",
            Self::Cost => "cost",
            Self::Invoice => "invoice",
            Self::IspPayment => "isp_payment",
            Self::Expense => "expense",
            Self::Seller => "seller",
            Self::TaxCategory => "tax_category",
        }
    }
}

/// What happened to it.
#[derive(Debug, Clone, Copy)]
pub enum ChangeAction {
    /// It was added.
    Created,
    /// Its fields changed.
    Updated,
    /// It was removed.
    Deleted,
    /// Its password was changed or reset.
    PasswordChanged,
    /// A stored password was shown to the person.
    PasswordRevealed,
    /// The login was ended by an administrator.
    Revoked,
    /// Two-step sign-in was turned on.
    TwoFactorEnabled,
    /// Two-step sign-in was turned off by its owner.
    TwoFactorDisabled,
    /// Two-step sign-in was removed by an administrator.
    TwoFactorReset,
    /// New backup codes replaced the old ones.
    BackupCodesReplaced,
}

impl ChangeAction {
    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Deleted => "deleted",
            Self::PasswordChanged => "password_changed",
            Self::PasswordRevealed => "password_revealed",
            Self::Revoked => "revoked",
            Self::TwoFactorEnabled => "two_factor_enabled",
            Self::TwoFactorDisabled => "two_factor_disabled",
            Self::TwoFactorReset => "two_factor_reset",
            Self::BackupCodesReplaced => "backup_codes_replaced",
        }
    }
}

/// One line in the change log.
#[derive(Debug)]
pub struct ChangeEntry {
    /// Who did it. Empty for command line tools.
    pub actor_id: Option<Uuid>,
    /// The ticket rule that did it, if it was no person.
    pub rule_name: Option<String>,
    /// Kind of record.
    pub entity_type: EntityType,
    /// Which record.
    pub entity_id: Uuid,
    /// What happened.
    pub action: ChangeAction,
    /// Field differences, where they apply.
    pub changes: Changes,
}

/// A line in the change log as people read it.
#[derive(Debug, Serialize, ToSchema)]
pub struct HistoryEntry {
    /// Line number.
    pub id: i64,
    /// Who did it. Empty if their account is gone.
    pub actor_name: Option<String>,
    /// What happened, such as `updated`.
    pub action: String,
    /// `{"field": {"from": old, "to": new}}`.
    pub changes: Value,
    /// When it happened.
    pub created_at: DateTime<Utc>,
}

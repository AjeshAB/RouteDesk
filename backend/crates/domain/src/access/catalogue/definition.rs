//! The shape of a module and its actions.

use serde::Serialize;
use utoipa::ToSchema;

use crate::access::{Permission, Portal};

/// Heading a module is listed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModuleGroup {
    /// Home screens.
    Overview,
    /// Organisations, links and monitoring.
    Network,
    /// Tickets.
    Work,
    /// Money in and out.
    Finance,
    /// Users, roles and accounts.
    Administration,
}

/// Which portals an action makes sense in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    /// Customers, for their own organisations, and staff.
    Both,
    /// Staff only.
    Operations,
    /// Customers only.
    Customer,
}

impl Audience {
    /// Whether a role of the given portal can hold the action.
    pub fn includes(self, portal: Portal) -> bool {
        match self {
            Self::Both => true,
            Self::Operations => portal == Portal::Operations,
            Self::Customer => portal == Portal::Customer,
        }
    }
}

/// One thing a person can be allowed to do in a module.
#[derive(Debug, Clone, Copy)]
pub struct Action {
    /// The permission that allows it.
    pub permission: Permission,
    /// Short name shown beside the checkbox.
    pub label: &'static str,
    /// What it allows, in one line.
    pub description: &'static str,
    /// The portals it applies to.
    pub audience: Audience,
}

/// One area of the product.
#[derive(Debug, Clone, Copy)]
pub struct Module {
    /// Stable identifier, used as the prefix of its permissions.
    pub key: &'static str,
    /// Name shown to people.
    pub label: &'static str,
    /// What the module covers.
    pub description: &'static str,
    /// Heading it is listed under.
    pub group: ModuleGroup,
    /// Its actions. The first one is always "view".
    pub actions: &'static [Action],
}

impl Module {
    /// The permission to open the module, which all its other actions need.
    pub fn view_permission(&self) -> Permission {
        self.actions[0].permission
    }
}

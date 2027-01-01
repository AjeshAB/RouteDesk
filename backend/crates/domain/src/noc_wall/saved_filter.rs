//! Saved filters of the NOC wall, so a screen can open straight on the
//! projects, states or ISPs that its team looks after.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{WallSort, WallStatus};
use crate::{
    access::{Actor, catalogue::noc_wall},
    monitoring::MonitorFilter,
    shared::{DomainError, Validator, tidy, tidy_required},
};

/// What a saved filter narrows the wall down to. Empty fields do not limit
/// anything.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct WallFilterSettings {
    /// Part of a code, circuit, IP address, location, city, project or ISP.
    #[serde(default)]
    pub search: Option<String>,
    /// Only links of this project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Only links at this location.
    #[serde(default)]
    pub location_id: Option<Uuid>,
    /// Only links in this state, as country and state code: IN-KL.
    #[serde(default)]
    pub region: Option<String>,
    /// Only links of this ISP.
    #[serde(default)]
    pub isp_id: Option<Uuid>,
    /// Only links with this role.
    #[serde(default)]
    pub role_id: Option<Uuid>,
    /// Only links of this connection type.
    #[serde(default)]
    pub connection_type_id: Option<Uuid>,
    /// Only down or only weak links. Empty for both.
    #[serde(default)]
    pub status: Option<WallStatus>,
    /// What comes first. Empty for the longest problem.
    #[serde(default)]
    pub sort: Option<WallSort>,
}

impl WallFilterSettings {
    /// The part that chooses links, as live monitoring takes it.
    pub fn link_filter(&self) -> MonitorFilter {
        MonitorFilter {
            search: self.search.clone(),
            project_id: self.project_id,
            location_id: self.location_id,
            isp_id: self.isp_id,
            role_id: self.role_id,
            connection_type_id: self.connection_type_id,
            region: self.region.clone(),
            visible_to: None,
        }
    }
}

/// A saved filter.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct WallFilter {
    /// Filter id.
    pub id: Uuid,
    /// Its name, such as "Kerala fibre".
    pub name: String,
    /// Who made it. Empty if that person is gone.
    pub owner_id: Option<Uuid>,
    /// Their name.
    pub owner_name: Option<String>,
    /// Whether everyone who sees the wall can use it. Otherwise only its owner can.
    pub is_shared: bool,
    /// What it chooses.
    pub settings: WallFilterSettings,
}

/// What a person enters for a saved filter.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WallFilterInput {
    /// Its name.
    pub name: String,
    /// Whether everyone who sees the wall can use it.
    pub is_shared: bool,
    /// What it chooses.
    pub settings: WallFilterSettings,
}

impl WallFilterInput {
    /// Cleans and checks the input.
    pub fn checked(self) -> Result<Self, DomainError> {
        let settings = WallFilterSettings {
            search: tidy(self.settings.search),
            region: tidy(self.settings.region),
            ..self.settings
        };
        let input = Self {
            name: tidy_required(&self.name),
            settings,
            ..self
        };
        Validator::default()
            .text("name", &input.name, 40)
            .optional_text("search", input.settings.search.as_ref(), 100)
            .optional_text("region", input.settings.region.as_ref(), 10)
            .finish()?;
        Ok(input)
    }
}

impl WallFilter {
    /// Checks that a person may change or remove this filter.
    ///
    /// Shared filters belong to everyone, so they need the permission for that.
    /// Another person's private filter does not exist for anyone else.
    pub fn require_changeable(&self, actor: &Actor) -> Result<(), DomainError> {
        if self.is_shared {
            actor.require(noc_wall::SHARE_FILTERS)
        } else if self.owner_id == Some(actor.user_id) {
            Ok(())
        } else {
            Err(DomainError::NotFound("The filter"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, search: Option<&str>) -> WallFilterInput {
        WallFilterInput {
            name: name.to_owned(),
            is_shared: false,
            settings: WallFilterSettings {
                search: search.map(str::to_owned),
                region: Some(" IN-KL ".to_owned()),
                status: Some(WallStatus::Down),
                ..WallFilterSettings::default()
            },
        }
    }

    #[test]
    fn input_is_trimmed_and_blank_search_means_none() {
        let checked = input("  Kerala  ", Some("   ")).checked().unwrap();
        assert_eq!(checked.name, "Kerala");
        assert_eq!(checked.settings.search, None);
        assert_eq!(checked.settings.region.as_deref(), Some("IN-KL"));
        let filter = checked.settings.link_filter();
        assert_eq!(filter.region.as_deref(), Some("IN-KL"));
        assert_eq!(filter.visible_to, None);
    }

    #[test]
    fn a_name_is_required_and_text_is_limited() {
        let Err(DomainError::Validation(errors)) = input(" ", Some(&"x".repeat(101))).checked()
        else {
            panic!("expected a validation error");
        };
        assert!(errors.contains_key("name"));
        assert!(errors.contains_key("search"));
    }
}

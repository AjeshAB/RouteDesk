//! The pages that search results open.

use crate::{
    access::{
        Actor,
        catalogue::{
            customer_invoices, isps, links, locations, projects, roles, teams, tickets, users,
        },
    },
    shared::stored_enum,
};

stored_enum! {
    /// A page about one record. What has no page of its own, such as a contact,
    /// opens the page of the record it belongs to.
    pub enum SearchPage {
        /// A project.
        Project = "project",
        /// A location.
        Location = "location",
        /// A link.
        Link = "link",
        /// An ISP.
        Isp = "isp",
        /// A ticket.
        Ticket = "ticket",
        /// An invoice or a credit note.
        Invoice = "invoice",
        /// A user.
        User = "user",
        /// A team.
        Team = "team",
        /// A role.
        Role = "role",
    }
}

impl SearchPage {
    /// Every page.
    const ALL: [Self; 9] = [
        Self::Project,
        Self::Location,
        Self::Link,
        Self::Isp,
        Self::Ticket,
        Self::Invoice,
        Self::User,
        Self::Team,
        Self::Role,
    ];

    /// Whether a person can open pages of this kind. Which of them is decided
    /// for each record.
    pub fn is_open_to(self, actor: &Actor) -> bool {
        let permission = match self {
            Self::Project => projects::VIEW,
            Self::Location => locations::VIEW,
            Self::Link => links::VIEW,
            Self::Isp => isps::VIEW,
            Self::Ticket => tickets::VIEW,
            Self::Invoice => customer_invoices::VIEW,
            Self::User => users::VIEW,
            Self::Team => teams::VIEW,
            Self::Role => roles::VIEW,
        };
        // The customer portal has no other pages, whatever a role says.
        let is_in_portal = !actor.is_customer()
            || matches!(
                self,
                Self::Location | Self::Link | Self::Ticket | Self::Invoice
            );
        is_in_portal && actor.require(permission).is_ok()
    }

    /// The pages that a person can open.
    pub fn open_to(actor: &Actor) -> Vec<Self> {
        Self::ALL
            .into_iter()
            .filter(|page| page.is_open_to(actor))
            .collect()
    }
}

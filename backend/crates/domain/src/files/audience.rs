//! Who gets to see a file.

use crate::{
    access::{Actor, catalogue::charges},
    shared::stored_enum,
};

stored_enum! {
    /// Who gets to see a file, out of everyone who sees its record.
    pub enum FileAudience {
        /// Customers and staff.
        Customer = "customer",
        /// Staff.
        Staff = "staff",
        /// Only staff who see what ISPs cost. For invoices of ISPs.
        Costs = "costs",
    }
}

impl FileAudience {
    /// Whether a person belongs to it. Whether they see the record that the file
    /// belongs to is checked separately.
    pub fn includes(self, actor: &Actor) -> bool {
        match self {
            Self::Customer => true,
            Self::Staff => !actor.is_customer(),
            Self::Costs => !actor.is_customer() && actor.require(charges::VIEW_COSTS).is_ok(),
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::access::{Permission, Portal};

    fn actor(portal: Portal, permissions: &[Permission]) -> Actor {
        Actor {
            user_id: Uuid::nil(),
            portal,
            is_admin: false,
            permissions: permissions.iter().copied().collect(),
        }
    }

    #[test]
    fn each_audience_is_smaller_than_the_one_before() {
        let customer = actor(Portal::Customer, &[]);
        let staff = actor(Portal::Operations, &[]);
        let accounts = actor(Portal::Operations, &[charges::VIEW_COSTS]);
        for (audience, expected) in [
            (FileAudience::Customer, [true, true, true]),
            (FileAudience::Staff, [false, true, true]),
            (FileAudience::Costs, [false, false, true]),
        ] {
            let seen = [&customer, &staff, &accounts].map(|person| audience.includes(person));
            assert_eq!(seen, expected, "{audience:?}");
        }
    }
}

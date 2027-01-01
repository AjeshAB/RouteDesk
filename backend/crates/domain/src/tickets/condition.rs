//! One line of a ticket filter, as a person puts it together.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::stored_enum;

stored_enum! {
    /// How a field is compared. Which ones fit depends on the kind of field.
    pub enum TicketOperator {
        /// Is one of the values.
        IsAnyOf = "is_any_of",
        /// Is none of the values. Includes tickets where the field is empty.
        IsNoneOf = "is_none_of",
        /// Is exactly the value, in any case of letters.
        Is = "is",
        /// Is something else, or empty.
        IsNot = "is_not",
        /// Has the value somewhere in it.
        Contains = "contains",
        /// Does not have the value in it.
        NotContains = "not_contains",
        /// Is the value or more.
        AtLeast = "at_least",
        /// Is the value or less.
        AtMost = "at_most",
        /// Is earlier than the day.
        Before = "before",
        /// Is later than the day.
        After = "after",
        /// Lies between two values, which count as well.
        Between = "between",
        /// Was in the last so many days, including today.
        LastDays = "last_days",
        /// Will be in the next so many days, including today.
        NextDays = "next_days",
        /// Is switched on.
        IsYes = "is_yes",
        /// Is not switched on.
        IsNo = "is_no",
        /// Has no value.
        IsEmpty = "is_empty",
        /// Has any value.
        IsFilled = "is_filled",
    }
}

/// One condition. A ticket has to meet all of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketCondition {
    /// Key of a [`TicketField`](super::TicketField).
    pub field: String,
    /// The comparison.
    pub operator: TicketOperator,
    /// What to compare with, as text: ids, numbers or days. `me` stands for
    /// whoever looks, `mine` for their teams and `today` for the current day.
    #[serde(default)]
    pub values: Vec<String>,
}

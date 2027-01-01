//! Which tickets a list, a board or a saved view shows.

use chrono::{DateTime, Duration, Utc};
use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    StatusGroup, TicketCondition, TicketField, TicketFieldSource, TicketFields, TicketOperator,
    TicketProperty, TimeState,
};
use crate::{
    fields::FieldType,
    links::Stage,
    shared::{DomainError, tidy},
};

/// Most conditions of one filter.
const MAX_CONDITIONS: usize = 20;
/// Most values of one condition.
const MAX_VALUES: usize = 100;
/// Longest value or search text.
const MAX_LENGTH: usize = 200;
/// Furthest that "last 7 days" and its like reach.
const MAX_DAYS: u64 = 3650;

/// The order of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketSort {
    /// Key of a [`TicketField`].
    pub field: String,
    /// Whether the largest or latest comes first.
    pub is_descending: bool,
}

/// Filters and order of a list. This is also what a saved view keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TicketQuery {
    /// Part of a code, subject, project, location, link code or circuit.
    #[serde(default)]
    pub search: Option<String>,
    /// What a ticket has to meet, all of it.
    #[serde(default)]
    pub conditions: Vec<TicketCondition>,
    /// The order. Empty for the newest first.
    #[serde(default)]
    pub sort: Option<TicketSort>,
}

/// Who looks at a list, and when. Decides what "me" and "today" mean.
#[derive(Debug, Clone)]
pub struct TicketViewer {
    /// The person.
    pub user_id: Uuid,
    /// Their teams.
    pub team_ids: Vec<Uuid>,
    /// Minutes that their clock is ahead of UTC.
    pub utc_offset_minutes: i32,
    /// The current moment.
    pub now: DateTime<Utc>,
}

impl TicketViewer {
    /// For a rule, at which nobody looks.
    pub fn nobody(utc_offset_minutes: i32) -> Self {
        Self {
            user_id: Uuid::nil(),
            team_ids: Vec::new(),
            utc_offset_minutes,
            now: Utc::now(),
        }
    }

    /// The current day where the person is.
    fn today(&self) -> NaiveDate {
        (self.now + Duration::minutes(self.utc_offset_minutes.into())).date_naive()
    }
}

/// A condition in a form that the database understands.
#[derive(Debug, Clone, PartialEq)]
pub enum TicketTest {
    /// Is one of these.
    AnyOf(Vec<String>),
    /// Is none of these, or empty.
    NoneOf(Vec<String>),
    /// Is this text.
    Is(String),
    /// Is not this text, or empty.
    IsNot(String),
    /// Has this text in it.
    Contains(String),
    /// Does not have this text in it.
    NotContains(String),
    /// Is a number in this range, ends included.
    NumberBetween(Option<f64>, Option<f64>),
    /// Is a day in this range, ends included.
    DayBetween(Option<NaiveDate>, Option<NaiveDate>),
    /// Is yes, or is not.
    IsYes(bool),
    /// Is empty, or is not.
    IsEmpty(bool),
}

/// The record whose tickets to list, for its page. Empty for all tickets.
#[derive(Debug, Clone, Copy, Default, Deserialize, ToSchema)]
pub struct TicketPlace {
    /// The customer.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The location.
    #[serde(default)]
    pub location_id: Option<Uuid>,
    /// The link.
    #[serde(default)]
    pub link_id: Option<Uuid>,
}

/// A checked [`TicketQuery`], ready for the database.
#[derive(Debug, Clone)]
pub struct TicketFilter {
    /// Text to search for.
    pub search: Option<String>,
    /// Fields and what each has to meet.
    pub tests: Vec<(TicketField, TicketTest)>,
    /// The field to sort by, and whether the largest comes first.
    pub sort: Option<(TicketField, bool)>,
    /// Minutes that the reader's clock is ahead of UTC.
    pub utc_offset_minutes: i32,
    /// Leaves out tickets that were done before this day.
    pub done_since: Option<NaiveDate>,
    /// Limits it to one record.
    pub place: TicketPlace,
    /// Limits it to one ticket, to find out whether that matches.
    pub only: Option<Uuid>,
}

impl TicketFilter {
    /// Leaves out tickets about anything else.
    #[must_use]
    pub fn about(mut self, place: TicketPlace) -> Self {
        self.place = place;
        self
    }

    /// Leaves out tickets that were done longer ago, so that the last column of
    /// a board stays short.
    #[must_use]
    pub fn done_within(mut self, days: Option<u16>, viewer: &TicketViewer) -> Self {
        self.done_since =
            days.and_then(|days| viewer.today().checked_sub_days(Days::new(u64::from(days))));
        self
    }
}

impl TicketQuery {
    /// Checks the query and works out what it means for this person.
    pub fn resolve(
        &self,
        fields: &TicketFields,
        viewer: &TicketViewer,
    ) -> Result<TicketFilter, DomainError> {
        let search = tidy(self.search.clone());
        if search
            .as_ref()
            .is_some_and(|text| text.chars().count() > MAX_LENGTH)
        {
            return Err(problem(format!(
                "Search for {MAX_LENGTH} characters or fewer."
            )));
        }
        if self.conditions.len() > MAX_CONDITIONS {
            return Err(problem(format!("Use {MAX_CONDITIONS} filters or fewer.")));
        }
        // A clock is never further from UTC than this.
        if viewer.utc_offset_minutes.abs() > 14 * 60 {
            return Err(problem("The time zone is not valid.".to_owned()));
        }
        let tests = self
            .conditions
            .iter()
            .map(|condition| {
                let field = find(fields, &condition.field)?;
                let test = test_of(field, condition, viewer).ok_or_else(|| {
                    problem(format!("The filter for {} is not complete.", field.label))
                })?;
                Ok((field.clone(), test))
            })
            .collect::<Result<_, DomainError>>()?;
        let sort = match &self.sort {
            Some(sort) => {
                let field = find(fields, &sort.field)?;
                if !field.can_sort {
                    return Err(problem(format!(
                        "Tickets cannot be sorted by {}.",
                        field.label
                    )));
                }
                Some((field.clone(), sort.is_descending))
            }
            None => None,
        };
        Ok(TicketFilter {
            search,
            tests,
            sort,
            utc_offset_minutes: viewer.utc_offset_minutes,
            done_since: None,
            place: TicketPlace::default(),
            only: None,
        })
    }
}

fn problem(message: String) -> DomainError {
    DomainError::field("query", message)
}

fn find<'a>(fields: &'a TicketFields, key: &str) -> Result<&'a TicketField, DomainError> {
    fields
        .find(key)
        .ok_or_else(|| problem(format!("Tickets have no field {key}.")))
}

/// Translates a condition. Returns `None` if it does not fit its field.
fn test_of(
    field: &TicketField,
    condition: &TicketCondition,
    viewer: &TicketViewer,
) -> Option<TicketTest> {
    use FieldType as Kind;
    use TicketOperator as Op;

    let values = &condition.values;
    if values.len() > MAX_VALUES
        || values
            .iter()
            .any(|value| value.trim().is_empty() || value.chars().count() > MAX_LENGTH)
    {
        return None;
    }
    let one = || match values.as_slice() {
        [value] => Some(value.trim()),
        _ => None,
    };
    let two = || match values.as_slice() {
        [from, to] => Some((from.trim(), to.trim())),
        _ => None,
    };
    let number = |text: &str| text.parse::<f64>().ok().filter(|number| number.is_finite());
    let today = viewer.today();
    let day = |text: &str| match text {
        "today" => Some(today),
        _ => text.parse::<NaiveDate>().ok(),
    };
    let days = || {
        one()?
            .parse::<u64>()
            .ok()
            .filter(|days| (1..=MAX_DAYS).contains(days))
            .map(|days| Days::new(days - 1))
    };
    Some(match (field.kind, condition.operator) {
        (_, Op::IsEmpty) => TicketTest::IsEmpty(true),
        (_, Op::IsFilled) => TicketTest::IsEmpty(false),
        (Kind::Choice, Op::IsAnyOf) => TicketTest::AnyOf(choices_of(field, values, viewer)?),
        (Kind::Choice, Op::IsNoneOf) => TicketTest::NoneOf(choices_of(field, values, viewer)?),
        (Kind::Text | Kind::LongText, Op::Is) => TicketTest::Is(one()?.to_owned()),
        (Kind::Text | Kind::LongText, Op::IsNot) => TicketTest::IsNot(one()?.to_owned()),
        (Kind::Text | Kind::LongText, Op::Contains) => TicketTest::Contains(one()?.to_owned()),
        (Kind::Text | Kind::LongText, Op::NotContains) => {
            TicketTest::NotContains(one()?.to_owned())
        }
        (Kind::Number, Op::Is) => {
            let value = Some(number(one()?)?);
            TicketTest::NumberBetween(value, value)
        }
        (Kind::Number, Op::AtLeast) => TicketTest::NumberBetween(Some(number(one()?)?), None),
        (Kind::Number, Op::AtMost) => TicketTest::NumberBetween(None, Some(number(one()?)?)),
        (Kind::Number, Op::Between) => {
            let (from, to) = two()?;
            TicketTest::NumberBetween(Some(number(from)?), Some(number(to)?))
        }
        (Kind::Date, Op::Is) => {
            let value = Some(day(one()?)?);
            TicketTest::DayBetween(value, value)
        }
        (Kind::Date, Op::Before) => TicketTest::DayBetween(None, Some(day(one()?)?.pred_opt()?)),
        (Kind::Date, Op::After) => TicketTest::DayBetween(Some(day(one()?)?.succ_opt()?), None),
        (Kind::Date, Op::Between) => {
            let (from, to) = two()?;
            TicketTest::DayBetween(Some(day(from)?), Some(day(to)?))
        }
        (Kind::Date, Op::LastDays) => {
            TicketTest::DayBetween(Some(today.checked_sub_days(days()?)?), Some(today))
        }
        (Kind::Date, Op::NextDays) => {
            TicketTest::DayBetween(Some(today), Some(today.checked_add_days(days()?)?))
        }
        (Kind::YesNo, Op::IsYes) => TicketTest::IsYes(true),
        (Kind::YesNo, Op::IsNo) => TicketTest::IsYes(false),
        _ => return None,
    })
}

/// Checks the values of a choice and puts ids in the place of "me" and "mine".
fn choices_of(
    field: &TicketField,
    values: &[String],
    viewer: &TicketViewer,
) -> Option<Vec<String>> {
    if values.is_empty() {
        return None;
    }
    let TicketFieldSource::Property(property) = field.source else {
        // An option may have been taken off the list since the view was saved.
        return Some(values.to_vec());
    };
    let mut choices = Vec::new();
    for value in values {
        match (property, value.as_str()) {
            (TicketProperty::Assignees | TicketProperty::Followers, "me") => {
                choices.push(viewer.user_id.to_string())
            }
            (TicketProperty::Team, "mine") => {
                choices.extend(viewer.team_ids.iter().map(Uuid::to_string));
            }
            (TicketProperty::Tags, tag) => choices.push(tag.to_owned()),
            (TicketProperty::StatusGroup, group) => {
                group.parse::<StatusGroup>().ok()?;
                choices.push(group.to_owned());
            }
            (TicketProperty::LinkStage, stage) => {
                stage.parse::<Stage>().ok()?;
                choices.push(stage.to_owned());
            }
            (TicketProperty::TimeState, state) => {
                state.parse::<TimeState>().ok()?;
                choices.push(state.to_owned());
            }
            (_, id) => choices.push(id.parse::<Uuid>().ok()?.to_string()),
        }
    }
    Some(choices)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::fields::{RecordFields, RecordKind};

    fn fields() -> TicketFields {
        TicketFields::new(&RecordFields::new(RecordKind::Ticket, &[], &[]))
    }

    /// Someone in India, where it is already 2 January.
    fn viewer() -> TicketViewer {
        TicketViewer {
            user_id: Uuid::from_u128(1),
            team_ids: vec![Uuid::from_u128(2), Uuid::from_u128(3)],
            utc_offset_minutes: 330,
            now: Utc.with_ymd_and_hms(2027, 1, 1, 20, 0, 0).unwrap(),
        }
    }

    fn test(field: &str, operator: TicketOperator, values: &[&str]) -> Option<TicketTest> {
        let query = TicketQuery {
            conditions: vec![TicketCondition {
                field: field.to_owned(),
                operator,
                values: values.iter().map(ToString::to_string).collect(),
            }],
            ..TicketQuery::default()
        };
        let filter = query.resolve(&fields(), &viewer()).ok()?;
        filter.tests.into_iter().next().map(|(_, test)| test)
    }

    fn day(text: &str) -> Option<NaiveDate> {
        text.parse().ok()
    }

    #[test]
    fn me_and_mine_stand_for_whoever_looks() {
        let me = Uuid::from_u128(1).to_string();
        assert_eq!(
            test("assignees", TicketOperator::IsAnyOf, &["me"]),
            Some(TicketTest::AnyOf(vec![me]))
        );
        let Some(TicketTest::NoneOf(teams)) = test("team", TicketOperator::IsNoneOf, &["mine"])
        else {
            panic!("expected teams");
        };
        assert_eq!(teams.len(), 2);
        assert_eq!(test("priority", TicketOperator::IsAnyOf, &["me"]), None);
    }

    #[test]
    fn days_follow_the_clock_of_the_reader() {
        assert_eq!(
            test("created_at", TicketOperator::LastDays, &["7"]),
            Some(TicketTest::DayBetween(day("2026-12-27"), day("2027-01-02")))
        );
        assert_eq!(
            test("details.follow_up_on", TicketOperator::Before, &["today"]),
            Some(TicketTest::DayBetween(None, day("2027-01-01")))
        );
    }

    #[test]
    fn refuses_what_does_not_fit_the_field() {
        assert_eq!(test("created_at", TicketOperator::Contains, &["a"]), None);
        assert_eq!(test("created_at", TicketOperator::LastDays, &["0"]), None);
        assert_eq!(test("subject", TicketOperator::Is, &[]), None);
        assert_eq!(test("status", TicketOperator::IsAnyOf, &[]), None);
        assert_eq!(test("status", TicketOperator::IsAnyOf, &["x"]), None);
        assert_eq!(test("tickets.id", TicketOperator::IsEmpty, &[]), None);
    }

    #[test]
    fn only_some_fields_give_an_order() {
        let sorted_by = |field: &str| {
            let sort = TicketSort {
                field: field.to_owned(),
                is_descending: false,
            };
            TicketQuery {
                sort: Some(sort),
                ..TicketQuery::default()
            }
            .resolve(&fields(), &viewer())
        };
        assert!(sorted_by("priority").is_ok());
        assert!(sorted_by("details.cause").is_ok());
        assert!(sorted_by("tags").is_err());
        assert!(sorted_by("1; DROP TABLE tickets").is_err());
    }
}

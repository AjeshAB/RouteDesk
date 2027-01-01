//! Finding tickets by filters that people put together themselves.
//!
//! Which conditions there are is only known when the request comes, so this is
//! the one place where a query is assembled while the program runs. Names of
//! columns come from the fixed lists below, never from the request, and every
//! value is bound.

use domain::{
    fields::FieldType,
    shared::PageRequest,
    tickets::{
        Ticket, TicketField, TicketFieldSource, TicketFilter, TicketGroup, TicketProperty,
        TicketTest,
    },
};
use sqlx::{PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::tickets;

/// Everything that filters and orders refer to.
const TABLES: &str = "
    FROM tickets
    JOIN ticket_statuses AS statuses ON statuses.id = tickets.status_id
    JOIN ticket_types AS types ON types.id = tickets.type_id
    JOIN ticket_priorities AS priorities ON priorities.id = tickets.priority_id
    LEFT JOIN teams ON teams.id = tickets.team_id
    LEFT JOIN projects ON projects.id = tickets.project_id
    LEFT JOIN locations ON locations.id = tickets.location_id
    LEFT JOIN links ON links.id = tickets.link_id
    LEFT JOIN isps ON isps.id = links.isp_id
    LEFT JOIN users AS creators ON creators.id = tickets.created_by";

/// Whether the location has a live link besides the one of the ticket, as far as
/// monitoring knows.
const OTHER_LINK_WORKS: &str = "(EXISTS (
    SELECT 1 FROM links AS others
    LEFT JOIN link_monitors ON link_monitors.link_id = others.id
    WHERE others.location_id = tickets.location_id
      AND others.id IS DISTINCT FROM tickets.link_id AND others.stage = 'live'
      AND link_monitors.status IS DISTINCT FROM 'down'))::text";

/// Lists the tickets on one page, and counts those on all pages.
pub async fn list(
    conn: &mut PgConnection,
    filter: &TicketFilter,
    page: PageRequest,
) -> sqlx::Result<(Vec<Ticket>, i64)> {
    let (ids, total) = list_ids(conn, filter, page.limit(), page.offset()).await?;
    Ok((tickets::find_many(conn, &ids).await?, total))
}

/// Lists the ids of tickets in order, and counts all that match.
pub async fn list_ids(
    conn: &mut PgConnection,
    filter: &TicketFilter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<(Vec<Uuid>, i64)> {
    let mut query = QueryBuilder::new("SELECT tickets.id, count(*) OVER ()");
    query.push(TABLES);
    push_conditions(&mut query, filter);
    query.push(" ORDER BY ");
    push_order(&mut query, filter);
    query.push(" LIMIT ").push_bind(limit);
    query.push(" OFFSET ").push_bind(offset);
    let rows: Vec<(Uuid, i64)> = query.build_query_as().fetch_all(conn).await?;
    let total = rows.first().map_or(0, |row| row.1);
    Ok((rows.into_iter().map(|row| row.0).collect(), total))
}

/// Whether a ticket meets everything that the filter asks for.
pub async fn matches(
    conn: &mut PgConnection,
    filter: &TicketFilter,
    ticket_id: Uuid,
) -> sqlx::Result<bool> {
    let filter = TicketFilter {
        only: Some(ticket_id),
        ..filter.clone()
    };
    let (ids, _) = list_ids(conn, &filter, 1, 0).await?;
    Ok(!ids.is_empty())
}

/// Puts tickets that have the same value in `field` together and lists the first
/// few of each. A ticket with two people or tags counts for both.
pub async fn list_groups(
    conn: &mut PgConnection,
    filter: &TicketFilter,
    field: &TicketField,
    per_group: i64,
) -> sqlx::Result<Vec<TicketGroup>> {
    let mut query = QueryBuilder::new("SELECT value, id, total FROM (SELECT ");
    push_group_value(&mut query, field);
    query.push(" AS value, tickets.id, count(*) OVER (PARTITION BY ");
    push_group_value(&mut query, field);
    query.push(") AS total, row_number() OVER (PARTITION BY ");
    push_group_value(&mut query, field);
    query.push(" ORDER BY ");
    push_order(&mut query, filter);
    query.push(") AS place").push(TABLES);
    match field.source {
        TicketFieldSource::Property(TicketProperty::Assignees) => {
            query.push(" LEFT JOIN ticket_assignees AS people ON people.ticket_id = tickets.id");
        }
        TicketFieldSource::Property(TicketProperty::Tags) => {
            query.push(" LEFT JOIN LATERAL unnest(tickets.tags) AS labels (tag) ON TRUE");
        }
        _ => {}
    }
    push_conditions(&mut query, filter);
    query
        .push(") AS ranked WHERE place <= ")
        .push_bind(per_group)
        .push(" ORDER BY value NULLS FIRST, place");
    let rows: Vec<(Option<String>, Uuid, i64)> =
        query.build_query_as().fetch_all(&mut *conn).await?;

    let ids: Vec<_> = rows.iter().map(|row| row.1).collect();
    let tickets = tickets::find_many(conn, &ids).await?;
    let mut groups: Vec<TicketGroup> = Vec::new();
    for (value, id, total) in rows {
        if groups.last().is_none_or(|group| group.value != value) {
            groups.push(TicketGroup {
                value,
                total,
                tickets: Vec::new(),
            });
        }
        let ticket = tickets.iter().find(|ticket| ticket.id == id);
        if let (Some(group), Some(ticket)) = (groups.last_mut(), ticket) {
            group.tickets.push(ticket.clone());
        }
    }
    Ok(groups)
}

/// Where a property is stored. The two lists of a ticket have no single column.
fn column(property: TicketProperty) -> &'static str {
    match property {
        TicketProperty::Code => "tickets.code",
        TicketProperty::Subject => "tickets.subject",
        TicketProperty::Description => "tickets.description",
        TicketProperty::Status => "tickets.status_id::text",
        TicketProperty::StatusGroup => "statuses.status_group",
        TicketProperty::Type => "tickets.type_id::text",
        TicketProperty::Priority => "tickets.priority_id::text",
        TicketProperty::Team => "tickets.team_id::text",
        TicketProperty::Assignees => "people.user_id::text",
        TicketProperty::Followers => "watchers.user_id::text",
        TicketProperty::Tags => "labels.tag",
        TicketProperty::Project => "projects.name",
        TicketProperty::Location => "locations.name",
        TicketProperty::Link => "links.code",
        TicketProperty::Isp => "isps.name",
        TicketProperty::LinkStage => "links.stage",
        TicketProperty::OtherLinkWorks => OTHER_LINK_WORKS,
        TicketProperty::TimeState => "tickets.time_state",
        TicketProperty::DueAt => "tickets.next_due_at",
        TicketProperty::IsForCustomer => "tickets.is_for_customer::text",
        TicketProperty::AwaitsReply => "tickets.awaits_reply::text",
        TicketProperty::CreatedBy => "creators.full_name",
        TicketProperty::CreatedAt => "tickets.created_at",
        TicketProperty::UpdatedAt => "tickets.updated_at",
        TicketProperty::ResolvedAt => "tickets.resolved_at",
    }
}

/// What a property is sorted by. Lists that people put in order keep that order.
fn sort_column(property: TicketProperty) -> &'static str {
    match property {
        TicketProperty::Code => "tickets.created_at",
        TicketProperty::Subject => "lower(tickets.subject)",
        TicketProperty::Status => "statuses.position",
        TicketProperty::StatusGroup => "statuses.status_group",
        TicketProperty::Type => "types.position",
        TicketProperty::Priority => "priorities.position",
        TicketProperty::Team => "lower(teams.name)",
        TicketProperty::Project => "lower(projects.name)",
        TicketProperty::Location => "lower(locations.name)",
        TicketProperty::Isp => "lower(isps.name)",
        TicketProperty::CreatedBy => "lower(creators.full_name)",
        other => column(other),
    }
}

/// Writes the value of a field.
fn push_value(query: &mut QueryBuilder<Postgres>, field: &TicketField) {
    match &field.source {
        TicketFieldSource::Property(property) => {
            query.push(column(*property));
        }
        TicketFieldSource::Detail(key) => {
            query
                .push("(tickets.details ->> ")
                .push_bind(key.clone())
                .push(")");
        }
    }
}

/// Writes the value of a field for grouping. What is not ticked counts as no.
fn push_group_value(query: &mut QueryBuilder<Postgres>, field: &TicketField) {
    if field.kind == FieldType::YesNo {
        query.push("coalesce(");
        push_value(query, field);
        query.push(", 'false')");
    } else {
        push_value(query, field);
    }
}

/// Writes the order. Empty values come last, and equal ones are newest first.
fn push_order(query: &mut QueryBuilder<Postgres>, filter: &TicketFilter) {
    if let Some((field, is_descending)) = &filter.sort {
        match (&field.source, field.kind) {
            (TicketFieldSource::Property(property), _) => {
                query.push(sort_column(*property));
            }
            (TicketFieldSource::Detail(_), FieldType::Number) => {
                push_value(query, field);
                query.push("::numeric");
            }
            (TicketFieldSource::Detail(_), _) => {
                query.push("lower(");
                push_value(query, field);
                query.push(")");
            }
        }
        query.push(if *is_descending { " DESC" } else { " ASC" });
        query.push(" NULLS LAST, ");
    }
    query.push("tickets.created_at DESC, tickets.id DESC");
}

/// Writes everything that a ticket has to meet.
fn push_conditions(query: &mut QueryBuilder<Postgres>, filter: &TicketFilter) {
    query.push(" WHERE TRUE");
    if let Some(search) = &filter.search {
        query
            .push(
                " AND strpos(lower(concat_ws(' ', tickets.code, tickets.subject, projects.name,
                  locations.name, links.code, links.circuit_id)), lower(",
            )
            .push_bind(search.clone())
            .push(")) > 0");
    }
    let place = &filter.place;
    for (column, id) in [
        ("tickets.project_id", place.project_id),
        ("tickets.location_id", place.location_id),
        ("tickets.link_id", place.link_id),
    ] {
        if let Some(id) = id {
            query.push(" AND ").push(column).push(" = ").push_bind(id);
        }
    }
    if let Some(id) = filter.only {
        query.push(" AND tickets.id = ").push_bind(id);
    }
    if let Some(day) = filter.done_since {
        query.push(" AND (tickets.resolved_at IS NULL OR ");
        push_day(query, "tickets.resolved_at", filter.utc_offset_minutes);
        query.push(" >= ").push_bind(day).push(")");
    }
    for (field, test) in &filter.tests {
        query.push(" AND ");
        match field.source {
            TicketFieldSource::Property(TicketProperty::Assignees) => {
                push_people_test(query, "ticket_assignees", test);
            }
            TicketFieldSource::Property(TicketProperty::Followers) => {
                push_people_test(query, "ticket_watchers", test);
            }
            TicketFieldSource::Property(TicketProperty::Tags) => push_tags_test(query, test),
            _ => push_test(query, field, test, filter.utc_offset_minutes),
        }
    }
}

/// Writes the day of a moment where the reader is.
fn push_day(query: &mut QueryBuilder<Postgres>, moment: &str, utc_offset_minutes: i32) {
    query
        .push("(")
        .push(moment)
        .push(" AT TIME ZONE 'UTC' + make_interval(mins => ")
        .push_bind(utc_offset_minutes)
        .push("))::date");
}

/// Writes a test of the people of a ticket, who are listed in `table`.
fn push_people_test(query: &mut QueryBuilder<Postgres>, table: &str, test: &TicketTest) {
    let is_wanted = matches!(test, TicketTest::AnyOf(_) | TicketTest::IsEmpty(false));
    query.push(if is_wanted { "EXISTS" } else { "NOT EXISTS" });
    query
        .push(" (SELECT 1 FROM ")
        .push(table)
        .push(" WHERE ticket_id = tickets.id");
    if let TicketTest::AnyOf(ids) | TicketTest::NoneOf(ids) = test {
        query
            .push(" AND user_id::text = ANY (")
            .push_bind(ids.clone())
            .push(")");
    }
    query.push(")");
}

/// Writes a test of the tags of a ticket.
fn push_tags_test(query: &mut QueryBuilder<Postgres>, test: &TicketTest) {
    match test {
        TicketTest::AnyOf(tags) => {
            query.push("tickets.tags && ").push_bind(tags.clone());
        }
        TicketTest::NoneOf(tags) => {
            query.push("NOT tickets.tags && ").push_bind(tags.clone());
        }
        TicketTest::IsEmpty(false) => {
            query.push("tickets.tags <> '{}'");
        }
        _ => {
            query.push("tickets.tags = '{}'");
        }
    }
}

/// Writes a test of a field with one value.
fn push_test(
    query: &mut QueryBuilder<Postgres>,
    field: &TicketField,
    test: &TicketTest,
    utc_offset_minutes: i32,
) {
    match test {
        TicketTest::AnyOf(values) => {
            push_value(query, field);
            query.push(" = ANY (").push_bind(values.clone()).push(")");
        }
        TicketTest::NoneOf(values) => {
            query.push("coalesce(");
            push_value(query, field);
            query
                .push(" <> ALL (")
                .push_bind(values.clone())
                .push("), TRUE)");
        }
        TicketTest::Is(text) => {
            query.push("lower(");
            push_value(query, field);
            query.push(") = lower(").push_bind(text.clone()).push(")");
        }
        TicketTest::IsNot(text) => {
            query.push("coalesce(lower(");
            push_value(query, field);
            query
                .push(") <> lower(")
                .push_bind(text.clone())
                .push("), TRUE)");
        }
        TicketTest::Contains(text) | TicketTest::NotContains(text) => {
            query.push("coalesce(strpos(lower(");
            push_value(query, field);
            query
                .push("), lower(")
                .push_bind(text.clone())
                .push(")), 0)")
                .push(if matches!(test, TicketTest::Contains(_)) {
                    " > 0"
                } else {
                    " = 0"
                });
        }
        TicketTest::NumberBetween(from, to) => {
            let number = |query: &mut QueryBuilder<Postgres>| {
                push_value(query, field);
                query.push("::double precision");
            };
            push_range(query, number, *from, *to);
        }
        TicketTest::DayBetween(from, to) => {
            let day = |query: &mut QueryBuilder<Postgres>| match field.source {
                TicketFieldSource::Property(property) => {
                    push_day(query, column(property), utc_offset_minutes);
                }
                TicketFieldSource::Detail(_) => {
                    push_value(query, field);
                    query.push("::date");
                }
            };
            push_range(query, day, *from, *to);
        }
        TicketTest::IsYes(is_yes) => {
            query.push("coalesce(");
            push_value(query, field);
            query
                .push(", 'false') = ")
                .push_bind(if *is_yes { "true" } else { "false" });
        }
        TicketTest::IsEmpty(is_empty) => {
            push_value(query, field);
            query.push(if *is_empty {
                " IS NULL"
            } else {
                " IS NOT NULL"
            });
        }
    }
}

/// Writes a test that a value lies in a range with its ends. An open end does
/// not limit anything.
fn push_range<Value>(
    query: &mut QueryBuilder<Postgres>,
    push: impl Fn(&mut QueryBuilder<Postgres>),
    from: Option<Value>,
    to: Option<Value>,
) where
    Value: for<'q> sqlx::Encode<'q, Postgres> + sqlx::Type<Postgres> + 'static,
{
    query.push("(TRUE");
    if let Some(from) = from {
        query.push(" AND ");
        push(query);
        query.push(" >= ").push_bind(from);
    }
    if let Some(to) = to {
        query.push(" AND ");
        push(query);
        query.push(" <= ").push_bind(to);
    }
    query.push(")");
}

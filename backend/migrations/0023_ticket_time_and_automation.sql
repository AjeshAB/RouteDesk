-- Time and automation for tickets: working hours and time targets, rules, sharing
-- new tickets out, saved replies, followers, tickets for links that go down, and
-- alerts about tickets.

-- When people work. Time outside it does not count towards a target.
CREATE TABLE work_calendars (
    id         UUID PRIMARY KEY,
    name       TEXT        NOT NULL,
    time_zone  TEXT        NOT NULL,
    -- Day and night, on every day. Hours and holidays do not matter then.
    is_always  BOOLEAN     NOT NULL DEFAULT FALSE,
    -- [{"weekday": 1, "from": "09:00:00", "to": "18:00:00"}], with Monday as 1.
    hours      JSONB       NOT NULL DEFAULT '[]',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX work_calendars_name_unique ON work_calendars (lower(name));

CREATE TABLE holidays (
    calendar_id UUID NOT NULL REFERENCES work_calendars (id) ON DELETE CASCADE,
    day         DATE NOT NULL,
    name        TEXT NOT NULL,
    PRIMARY KEY (calendar_id, day)
);

-- How long a first reply and the whole work may take. The closest row counts: that
-- of the project, then that of the type, then the company's.
CREATE TABLE ticket_targets (
    id                  UUID PRIMARY KEY,
    project_id          UUID REFERENCES projects (id) ON DELETE CASCADE,
    type_id             UUID REFERENCES ticket_types (id),
    priority_id         UUID REFERENCES ticket_priorities (id),
    calendar_id         UUID NOT NULL
        CONSTRAINT ticket_targets_calendar_fkey REFERENCES work_calendars (id),
    first_reply_minutes INTEGER CHECK (first_reply_minutes > 0),
    resolution_minutes  INTEGER CHECK (resolution_minutes > 0),
    CHECK (num_nonnulls(first_reply_minutes, resolution_minutes) > 0),
    CONSTRAINT ticket_targets_scope_unique
        UNIQUE NULLS NOT DISTINCT (project_id, type_id, priority_id)
);
CREATE INDEX ticket_targets_calendar_id ON ticket_targets (calendar_id);

ALTER TABLE tickets
    -- Working time that was used up before the clock last started.
    ADD COLUMN worked_seconds       BIGINT      NOT NULL DEFAULT 0,
    -- Since when the clock runs. Empty while the ticket is paused or done.
    ADD COLUMN clock_started_at     TIMESTAMPTZ DEFAULT now(),
    -- Worked out from the two above, so that lists can sort and filter by them.
    ADD COLUMN first_reply_warn_at  TIMESTAMPTZ,
    ADD COLUMN first_reply_due_at   TIMESTAMPTZ,
    ADD COLUMN resolution_warn_at   TIMESTAMPTZ,
    ADD COLUMN resolution_due_at    TIMESTAMPTZ,
    -- Targets or working hours changed, so the times have to be worked out again.
    ADD COLUMN clock_is_stale       BOOLEAN     NOT NULL DEFAULT TRUE,
    ADD COLUMN first_replied_at     TIMESTAMPTZ,
    -- When a person last did something, as opposed to a rule.
    ADD COLUMN active_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- The outage of its link that is going on, as far as the timeline says.
    ADD COLUMN link_down_since      TIMESTAMPTZ;

-- The clock of older tickets starts now. Otherwise they would all be late at once.
UPDATE tickets
SET active_at = updated_at,
    clock_started_at = CASE ticket_statuses.status_group WHEN 'open' THEN now() END,
    clock_is_stale = tickets.resolved_at IS NULL,
    first_replied_at = (
        SELECT min(created_at) FROM ticket_entries
        WHERE ticket_id = tickets.id AND is_public AND NOT is_from_customer)
FROM ticket_statuses
WHERE ticket_statuses.id = tickets.status_id;

CREATE INDEX tickets_clock_is_stale ON tickets (id) WHERE clock_is_stale;
CREATE INDEX tickets_link_down_since ON tickets (link_id) WHERE link_down_since IS NOT NULL;

-- The next time that somebody waits for. Empty while the clock stands still.
CREATE FUNCTION next_due_at(ticket tickets) RETURNS TIMESTAMPTZ
LANGUAGE sql STABLE AS $$
    SELECT CASE WHEN ticket.clock_started_at IS NOT NULL THEN least(
        CASE WHEN ticket.first_replied_at IS NULL THEN ticket.first_reply_due_at END,
        ticket.resolution_due_at) END
$$;

-- Whether a ticket is on time, due soon or late. Empty without a running target.
CREATE FUNCTION time_state(ticket tickets) RETURNS TEXT
LANGUAGE sql STABLE AS $$
    SELECT CASE
        WHEN ticket.next_due_at IS NULL THEN NULL
        WHEN ticket.next_due_at <= now() THEN 'late'
        WHEN ticket.first_replied_at IS NULL AND ticket.first_reply_warn_at <= now()
            OR ticket.resolution_warn_at <= now() THEN 'soon'
        ELSE 'on_time'
    END
$$;

ALTER TABLE ticket_settings
    -- Share of a target after which a ticket counts as due soon.
    ADD COLUMN warn_percent       INTEGER NOT NULL DEFAULT 80
        CHECK (warn_percent BETWEEN 10 AND 99),
    -- The type of the ticket that monitoring raises for a link that is down.
    -- Empty for no ticket.
    ADD COLUMN link_down_type_id  UUID REFERENCES ticket_types (id),
    ADD COLUMN link_down_minutes  INTEGER NOT NULL DEFAULT 5
        CHECK (link_down_minutes BETWEEN 0 AND 1440);
UPDATE ticket_settings
SET link_down_type_id = (SELECT id FROM ticket_types WHERE name = 'Link down' AND is_active);

-- Who gets the new tickets of a team.
ALTER TABLE teams
    ADD COLUMN sharing           TEXT    NOT NULL DEFAULT 'by_hand'
        CHECK (sharing IN ('by_hand', 'in_turn', 'fewest_open')),
    ADD COLUMN shares_with_leads BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN skips_away        BOOLEAN NOT NULL DEFAULT TRUE;
ALTER TABLE team_members ADD COLUMN last_given_at TIMESTAMPTZ;

-- People who are away. A row that has ended counts as nothing.
CREATE TABLE staff_absences (
    user_id UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    -- Empty until the person says that they are back.
    back_at TIMESTAMPTZ
);

-- People who follow a ticket without working on it.
CREATE TABLE ticket_watchers (
    ticket_id UUID NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    user_id   UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (ticket_id, user_id)
);
CREATE INDEX ticket_watchers_user_id ON ticket_watchers (user_id);

CREATE TABLE saved_replies (
    id        UUID PRIMARY KEY,
    name      TEXT    NOT NULL,
    body      TEXT    NOT NULL
);
CREATE UNIQUE INDEX saved_replies_name_unique ON saved_replies (lower(name));

-- "When this happens, if this is true, do that."
CREATE TABLE ticket_rules (
    id         UUID PRIMARY KEY,
    name       TEXT    NOT NULL,
    position   INTEGER NOT NULL,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    -- Described by domain::ticket_rules::RuleTrigger.
    trigger    TEXT    NOT NULL,
    -- The rest of domain::ticket_rules::TicketRuleInput.
    settings   JSONB   NOT NULL
);
CREATE UNIQUE INDEX ticket_rules_name_unique ON ticket_rules (lower(name));

-- What rules that go by the time have done already, so that each acts once.
CREATE TABLE ticket_rule_runs (
    rule_id   UUID        NOT NULL REFERENCES ticket_rules (id) ON DELETE CASCADE,
    ticket_id UUID        NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    -- Names what happened, such as the silence since a moment.
    reason    TEXT        NOT NULL,
    ran_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (rule_id, ticket_id, reason)
);
CREATE INDEX ticket_rule_runs_ticket_id ON ticket_rule_runs (ticket_id);

-- The name is kept as it was, like everything in the change log.
ALTER TABLE change_log ADD COLUMN rule_name TEXT;
ALTER TABLE ticket_entries ADD COLUMN rule_name TEXT;

-- Alerts about tickets. A ticket may be about no project.
ALTER TABLE alerts ALTER COLUMN project_id DROP NOT NULL;
ALTER TABLE alerts
    ADD COLUMN ticket_id UUID REFERENCES tickets (id) ON DELETE CASCADE,
    -- People who are told whatever the rule says, such as the one assigned.
    ADD COLUMN user_ids  UUID[] NOT NULL DEFAULT '{}';
CREATE INDEX alerts_ticket_id ON alerts (ticket_id);

-- What there is at the start. All of it can be changed on screen.
INSERT INTO work_calendars (id, name, time_zone, is_always, hours)
SELECT gen_random_uuid(), 'Office hours', 'Asia/Kolkata', FALSE,
       jsonb_agg(jsonb_build_object('weekday', day, 'from', '09:00:00', 'to', '18:00:00')
                 ORDER BY day)
FROM generate_series(1, 6) AS day
UNION ALL
SELECT gen_random_uuid(), 'Day and night', 'Asia/Kolkata', TRUE, '[]';

INSERT INTO ticket_targets
    (id, type_id, priority_id, calendar_id, first_reply_minutes, resolution_minutes)
SELECT gen_random_uuid(), ticket_types.id, ticket_priorities.id, work_calendars.id,
       preset.first_reply, preset.resolution
FROM (VALUES
    -- A working day has 9 hours.
    (NULL, 'High', 'Office hours', 60, 9 * 60),
    (NULL, 'Medium', 'Office hours', 4 * 60, 3 * 9 * 60),
    (NULL, 'Low', 'Office hours', 9 * 60, 6 * 9 * 60),
    ('Link down', NULL, 'Day and night', 30, 4 * 60),
    ('New connection', NULL, 'Office hours', 9 * 60, 15 * 9 * 60)
) AS preset (type, priority, calendar, first_reply, resolution)
JOIN work_calendars ON work_calendars.name = preset.calendar
LEFT JOIN ticket_types ON ticket_types.name = preset.type
LEFT JOIN ticket_priorities ON ticket_priorities.name = preset.priority
-- A type or priority that was renamed gets no target of its own.
WHERE (preset.type IS NULL OR ticket_types.id IS NOT NULL)
  AND (preset.priority IS NULL OR ticket_priorities.id IS NOT NULL);

INSERT INTO saved_replies (id, name, body) VALUES
    (gen_random_uuid(), 'We are looking into it',
     E'Hello,\n\nThank you for telling us. We are looking into it and will write to you here.\n\nLocation: {location}\nCircuit number: {circuit}'),
    (gen_random_uuid(), 'Please check the power',
     E'Hello,\n\nPlease check that the router at {location} has power and that its cables are plugged in, and tell us which lights are on.'),
    (gen_random_uuid(), 'Works again',
     E'Hello,\n\nThe connection at {location} works again. Please tell us here if you still notice a problem.');

INSERT INTO ticket_rules (id, name, position, trigger, settings)
SELECT gen_random_uuid(), 'Location without internet', 1, 'created', jsonb_build_object(
    'conditions', jsonb_build_array(
        jsonb_build_object('field', 'type', 'operator', 'is_any_of',
                           'values', jsonb_build_array(ticket_types.id)),
        jsonb_build_object('field', 'other_link_works', 'operator', 'is_no',
                           'values', '[]'::jsonb)),
    'actions', jsonb_build_array(
        jsonb_build_object('kind', 'priority', 'priority_id', ticket_priorities.id),
        jsonb_build_object('kind', 'notify', 'leads_of', teams.id, 'user_ids', '[]'::jsonb,
                           'assignees', FALSE,
                           'text', 'The location has no other link that works.')))
FROM ticket_types, ticket_priorities, teams
WHERE ticket_types.name = 'Link down' AND ticket_priorities.name = 'High'
  AND teams.name = 'Network Warriors';

INSERT INTO alert_rules (event, settings)
SELECT preset.event, jsonb_build_object(
    'is_on', TRUE, 'on_screen', TRUE, 'by_email', FALSE,
    'conditions', '{}'::jsonb, 'recipients', preset.recipients::jsonb)
FROM (VALUES
    ('ticket_assigned', '{}'),
    ('ticket_status', '{}'),
    ('ticket_notice', '{}'),
    ('ticket_replied', '{"ticket_assignees": true, "ticket_followers": true}'),
    ('ticket_due_soon', '{"ticket_assignees": true}'),
    ('ticket_late', '{"ticket_assignees": true, "ticket_leads": true}')
) AS preset (event, recipients);

INSERT INTO ticket_views (id, name, is_shared, position, settings)
VALUES (gen_random_uuid(), 'Due soon and late', TRUE, 9,
    '{"layout": "list",
      "query": {"conditions": [{"field": "time_state", "operator": "is_any_of",
                                "values": ["soon", "late"]}],
                "sort": {"field": "due_at", "is_descending": false}},
      "columns": ["time_state", "status", "priority", "type", "project", "location", "team",
                  "assignees"],
      "card_fields": ["time_state", "priority", "type", "project", "assignees"]}');

-- Lists of open tickets show the time that is left. Tickets that wait or are
-- done have none.
UPDATE ticket_views
SET settings = jsonb_set(jsonb_set(settings,
        '{columns}', jsonb_insert(settings -> 'columns', '{0}', '"time_state"', TRUE)),
        '{card_fields}', settings -> 'card_fields' || '"time_state"')
WHERE is_shared AND NOT settings -> 'columns' ? 'time_state'
  AND name IN ('Not done', 'Board', 'My tickets', 'My teams', 'Unassigned', 'Customer waits');

-- A rule does several things at once, and the timeline shows them in order.
ALTER TABLE change_log ALTER COLUMN created_at SET DEFAULT clock_timestamp();
ALTER TABLE ticket_entries ALTER COLUMN created_at SET DEFAULT clock_timestamp();

-- The helpdesk: tickets, their timeline, and the lists that shape them. People
-- edit these lists on screen. What is in one is switched off, never deleted, so
-- that old tickets stay readable.

CREATE TABLE ticket_statuses (
    id              UUID PRIMARY KEY,
    name            TEXT    NOT NULL,
    -- What customers read instead. Empty for the same name.
    customer_name   TEXT,
    colour          TEXT    NOT NULL,
    -- What the name means to RouteDesk: being worked on, waiting, or done.
    status_group    TEXT    NOT NULL CHECK (status_group IN ('open', 'paused', 'resolved')),
    position        INTEGER NOT NULL,
    requires_note   BOOLEAN NOT NULL DEFAULT FALSE,
    -- Keys of the ticket's details that have to be filled in.
    required_fields TEXT[]  NOT NULL DEFAULT '{}',
    is_active       BOOLEAN NOT NULL DEFAULT TRUE
);
CREATE UNIQUE INDEX ticket_statuses_name_unique ON ticket_statuses (lower(name));

CREATE TABLE ticket_priorities (
    id        UUID PRIMARY KEY,
    name      TEXT    NOT NULL,
    colour    TEXT    NOT NULL,
    position  INTEGER NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE
);
CREATE UNIQUE INDEX ticket_priorities_name_unique ON ticket_priorities (lower(name));

CREATE TABLE ticket_types (
    id                  UUID PRIMARY KEY,
    name                TEXT    NOT NULL,
    description         TEXT    NOT NULL DEFAULT '',
    icon                TEXT    NOT NULL,
    position            INTEGER NOT NULL,
    default_team_id     UUID REFERENCES teams (id),
    default_priority_id UUID    NOT NULL REFERENCES ticket_priorities (id),
    -- The statuses it uses. Empty for all. Statuses are never deleted.
    status_ids          UUID[]  NOT NULL DEFAULT '{}',
    -- The moves it allows, as [{"from": id, "to": id}]. Empty for all.
    moves               JSONB   NOT NULL DEFAULT '[]',
    -- Keys of the details it does not ask for. New fields appear everywhere.
    hidden_fields       TEXT[]  NOT NULL DEFAULT '{}',
    is_active           BOOLEAN NOT NULL DEFAULT TRUE
);
CREATE UNIQUE INDEX ticket_types_name_unique ON ticket_types (lower(name));

CREATE TABLE ticket_entry_types (
    id           UUID PRIMARY KEY,
    name         TEXT    NOT NULL,
    position     INTEGER NOT NULL,
    -- Whether it asks how long it took.
    has_duration BOOLEAN NOT NULL DEFAULT FALSE,
    is_active    BOOLEAN NOT NULL DEFAULT TRUE
);
CREATE UNIQUE INDEX ticket_entry_types_name_unique ON ticket_entry_types (lower(name));

-- One row for the whole company. Changes to any of the lists lock it first.
CREATE TABLE ticket_settings (
    id               UUID PRIMARY KEY,
    is_only_row      BOOLEAN NOT NULL DEFAULT TRUE UNIQUE CHECK (is_only_row),
    code_prefix      TEXT    NOT NULL,
    new_status_id    UUID    NOT NULL REFERENCES ticket_statuses (id),
    reopen_status_id UUID    NOT NULL REFERENCES ticket_statuses (id)
);

CREATE SEQUENCE ticket_numbers START 1001;

CREATE TABLE tickets (
    id          UUID PRIMARY KEY,
    -- Keeps its prefix when the setting changes, because people quote it.
    code        TEXT        NOT NULL UNIQUE,
    subject     TEXT        NOT NULL,
    description TEXT,
    type_id     UUID        NOT NULL REFERENCES ticket_types (id),
    status_id   UUID        NOT NULL REFERENCES ticket_statuses (id),
    priority_id UUID        NOT NULL REFERENCES ticket_priorities (id),
    team_id     UUID REFERENCES teams (id),
    -- A location brings its project along, and a link its location.
    project_id  UUID CONSTRAINT tickets_project_fkey REFERENCES projects (id),
    location_id UUID CONSTRAINT tickets_location_fkey REFERENCES locations (id),
    link_id     UUID CONSTRAINT tickets_link_fkey REFERENCES links (id),
    details     JSONB       NOT NULL DEFAULT '{}',
    created_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- When it got a resolved status. Empty while it is not done.
    resolved_at TIMESTAMPTZ
);
CREATE INDEX tickets_created_at ON tickets (created_at DESC);
CREATE INDEX tickets_status_id ON tickets (status_id);
CREATE INDEX tickets_team_id ON tickets (team_id);
CREATE INDEX tickets_project_id ON tickets (project_id);
CREATE INDEX tickets_location_id ON tickets (location_id);
CREATE INDEX tickets_link_id ON tickets (link_id);

CREATE TABLE ticket_assignees (
    ticket_id UUID NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    user_id   UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (ticket_id, user_id)
);
CREATE INDEX ticket_assignees_user_id ON ticket_assignees (user_id);

-- What people write in the timeline. Changes come from `change_log`.
CREATE TABLE ticket_entries (
    id               UUID PRIMARY KEY,
    ticket_id        UUID        NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    -- Empty for a plain note.
    type_id          UUID REFERENCES ticket_entry_types (id),
    body             TEXT        NOT NULL,
    duration_minutes INTEGER CHECK (duration_minutes > 0),
    author_id        UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    edited_at        TIMESTAMPTZ
);
CREATE INDEX ticket_entries_ticket_id ON ticket_entries (ticket_id, created_at DESC);

-- Tickets have files and fields like other records.
ALTER TABLE files ADD COLUMN ticket_id UUID REFERENCES tickets (id) ON DELETE CASCADE;
ALTER TABLE files DROP CONSTRAINT files_one_owner;
ALTER TABLE files ADD CONSTRAINT files_one_owner
    CHECK (num_nonnulls(project_id, location_id, isp_id, link_id, ticket_id) = 1);
CREATE INDEX files_ticket_id ON files (ticket_id);

ALTER TABLE custom_fields DROP CONSTRAINT custom_fields_record_check;
ALTER TABLE custom_fields ADD CONSTRAINT custom_fields_record_check CHECK (record IN
    ('project', 'billing_profile', 'location', 'isp', 'link', 'equipment', 'ticket'));

-- What the lists hold at the start.
INSERT INTO ticket_statuses
    (id, name, colour, status_group, position, requires_note, required_fields) VALUES
    (gen_random_uuid(), 'Open', 'blue', 'open', 1, FALSE, '{}'),
    (gen_random_uuid(), 'In progress', 'purple', 'open', 2, FALSE, '{}'),
    (gen_random_uuid(), 'Reopened', 'red', 'open', 3, FALSE, '{}'),
    (gen_random_uuid(), 'Postponed', 'amber', 'paused', 4, TRUE, '{}'),
    (gen_random_uuid(), 'Quarantined', 'grey', 'paused', 5, TRUE, '{}'),
    (gen_random_uuid(), 'Closed', 'green', 'resolved', 6, FALSE, '{cause}');

INSERT INTO ticket_priorities (id, name, colour, position) VALUES
    (gen_random_uuid(), 'High', 'red', 1),
    (gen_random_uuid(), 'Medium', 'amber', 2),
    (gen_random_uuid(), 'Low', 'grey', 3);

-- Only a fault has a cause that is worth recording.
INSERT INTO ticket_types
    (id, name, description, icon, position, default_team_id, default_priority_id, hidden_fields)
SELECT gen_random_uuid(), preset.name, preset.description, preset.icon, preset.position,
       teams.id, ticket_priorities.id, preset.hidden_fields
FROM (VALUES
    ('New connection', 'A new link has to be installed', 'cable', 1,
     'Feasibility Challengers', 'Medium', '{cause}'::TEXT[]),
    ('Link down', 'A link does not work', 'unplug', 2, 'Network Warriors', 'High', '{}'),
    ('Recurring payment', 'A payment to an ISP is due', 'receipt', 3,
     'Network Warriors', 'Medium', '{cause}'),
    ('General request', 'Everything else', 'message', 4, 'Sales Team', 'Medium', '{cause}')
) AS preset (name, description, icon, position, team, priority, hidden_fields)
JOIN ticket_priorities ON ticket_priorities.name = preset.priority
LEFT JOIN teams ON teams.name = preset.team AND teams.is_active;

INSERT INTO ticket_entry_types (id, name, position, has_duration) VALUES
    (gen_random_uuid(), 'Called the ISP', 1, TRUE),
    (gen_random_uuid(), 'Called the customer', 2, TRUE),
    (gen_random_uuid(), 'Site visit', 3, TRUE);

INSERT INTO ticket_settings (id, code_prefix, new_status_id, reopen_status_id)
SELECT gen_random_uuid(), 'TKT',
       (SELECT id FROM ticket_statuses WHERE name = 'Open'),
       (SELECT id FROM ticket_statuses WHERE name = 'Reopened');

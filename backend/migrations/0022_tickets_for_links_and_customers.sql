-- Tickets that follow a new link through its stages, and tickets that customers
-- see, raise and answer.

-- Customers only see tickets that are marked for them. Those from before this
-- migration stay hidden: nobody wrote them with a customer in mind.
ALTER TABLE tickets
    ADD COLUMN is_for_customer BOOLEAN NOT NULL DEFAULT FALSE,
    -- A customer wrote last, and nobody answered yet.
    ADD COLUMN awaits_reply    BOOLEAN NOT NULL DEFAULT FALSE,
    -- Its team and its end come from the stages of its link.
    ADD COLUMN follows_link    BOOLEAN NOT NULL DEFAULT FALSE;
CREATE INDEX tickets_follows_link ON tickets (link_id) WHERE follows_link;

ALTER TABLE ticket_entries
    -- A reply, which the customer sees. Everything else is for staff.
    ADD COLUMN is_public        BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN is_from_customer BOOLEAN NOT NULL DEFAULT FALSE;

-- Whether customers can raise this type, and see new tickets of it.
ALTER TABLE ticket_types ADD COLUMN is_for_customers BOOLEAN NOT NULL DEFAULT FALSE;
UPDATE ticket_types SET is_for_customers = TRUE
WHERE name IN ('New connection', 'Link down', 'General request');

ALTER TABLE ticket_settings
    -- The type of the ticket that comes with a new link. Empty for no ticket.
    ADD COLUMN connection_type_id UUID REFERENCES ticket_types (id),
    -- How long a reply of the customer opens a closed ticket again.
    ADD COLUMN reopen_days        INTEGER NOT NULL DEFAULT 7 CHECK (reopen_days BETWEEN 0 AND 365);
UPDATE ticket_settings
SET connection_type_id = (SELECT id FROM ticket_types WHERE name = 'New connection');

-- The team that takes over when a link reaches a stage. A stage without a row
-- leaves the ticket where it is.
CREATE TABLE ticket_stage_teams (
    stage   TEXT PRIMARY KEY,
    team_id UUID NOT NULL REFERENCES teams (id)
);
INSERT INTO ticket_stage_teams (stage, team_id)
SELECT preset.stage, teams.id
FROM (VALUES
    ('requested', 'Feasibility Challengers'),
    ('feasibility', 'Feasibility Challengers'),
    ('installation', 'Delivery Masters'),
    ('noc_check', 'Network Warriors')
) AS preset (stage, team)
JOIN teams ON teams.name = preset.team;

-- Customers who see tickets can raise and answer them. A role can switch it off.
INSERT INTO role_permissions (role_id, permission)
SELECT role_permissions.role_id, 'tickets.create'
FROM role_permissions
JOIN roles ON roles.id = role_permissions.role_id AND roles.portal = 'customer'
WHERE role_permissions.permission = 'tickets.view'
ON CONFLICT DO NOTHING;

INSERT INTO ticket_views (id, name, is_shared, position, settings)
VALUES (gen_random_uuid(), 'Customer waits', TRUE, 8,
    '{"layout": "list",
      "query": {"conditions": [{"field": "awaits_reply", "operator": "is_yes", "values": []}],
                "sort": {"field": "updated_at", "is_descending": false}},
      "columns": ["status", "priority", "type", "project", "location", "team", "assignees",
                  "updated_at"],
      "card_fields": ["priority", "type", "project", "assignees"]}');

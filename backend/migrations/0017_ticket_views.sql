-- Working with many tickets: tags, merging, and saved views of the list and board.

ALTER TABLE tickets
    ADD COLUMN tags           TEXT[] NOT NULL DEFAULT '{}',
    -- The ticket that goes on in place of this one.
    ADD COLUMN merged_into_id UUID REFERENCES tickets (id) ON DELETE SET NULL,
    ADD CONSTRAINT tickets_not_merged_into_itself CHECK (merged_into_id <> id);
CREATE INDEX tickets_tags ON tickets USING GIN (tags);
CREATE INDEX tickets_merged_into_id ON tickets (merged_into_id);

-- A saved choice of filters, columns and layout.
CREATE TABLE ticket_views (
    id         UUID PRIMARY KEY,
    name       TEXT        NOT NULL,
    -- Empty for views that came with RouteDesk or whose maker is gone.
    owner_id   UUID REFERENCES users (id) ON DELETE SET NULL,
    is_shared  BOOLEAN     NOT NULL,
    -- Place among the shared views, lowest first. New ones go last.
    position   INTEGER     NOT NULL DEFAULT 100,
    settings   JSONB       NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ticket_views_owner_id ON ticket_views (owner_id);

-- Views that a person keeps in the sidebar.
CREATE TABLE ticket_view_pins (
    view_id UUID NOT NULL REFERENCES ticket_views (id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (view_id, user_id)
);
CREATE INDEX ticket_view_pins_user_id ON ticket_view_pins (user_id);

-- Leads share views with everyone.
INSERT INTO role_permissions (role_id, permission)
SELECT role_permissions.role_id, 'tickets.share_views'
FROM role_permissions
JOIN roles ON roles.id = role_permissions.role_id AND roles.portal = 'operations'
WHERE role_permissions.permission = 'tickets.assign'
ON CONFLICT DO NOTHING;

-- Views at the start. They ask for groups of statuses, so they keep working
-- when statuses are renamed or added.
INSERT INTO ticket_views (id, name, is_shared, position, settings)
SELECT gen_random_uuid(), preset.name, TRUE, preset.position,
       jsonb_build_object(
           'layout', preset.layout,
           'query', jsonb_build_object('conditions', preset.conditions::jsonb,
                                       'sort', preset.sort::jsonb),
           'columns', '["status","priority","type","location","team","assignees","created_at"]'::jsonb,
           'card_fields', '["priority","type","location","assignees"]'::jsonb)
FROM (VALUES
    ('Not done', 1, 'list', NULL,
     '[{"field":"status_group","operator":"is_none_of","values":["resolved"]}]'),
    ('Board', 2, 'board', NULL, '[]'),
    ('My tickets', 3, 'list', NULL,
     '[{"field":"assignees","operator":"is_any_of","values":["me"]},
       {"field":"status_group","operator":"is_none_of","values":["resolved"]}]'),
    ('My teams', 4, 'list', NULL,
     '[{"field":"team","operator":"is_any_of","values":["mine"]},
       {"field":"status_group","operator":"is_none_of","values":["resolved"]}]'),
    ('Unassigned', 5, 'list', '{"field":"created_at","is_descending":false}',
     '[{"field":"assignees","operator":"is_empty","values":[]},
       {"field":"status_group","operator":"is_none_of","values":["resolved"]}]'),
    ('Waiting', 6, 'list', NULL,
     '[{"field":"status_group","operator":"is_any_of","values":["paused"]}]'),
    ('Recently done', 7, 'list', '{"field":"resolved_at","is_descending":true}',
     '[{"field":"resolved_at","operator":"last_days","values":["14"]}]')
) AS preset (name, position, layout, sort, conditions);

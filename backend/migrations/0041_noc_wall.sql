-- Saved filters of the NOC wall, so a screen can open straight on what its team
-- looks after.
CREATE TABLE noc_wall_filters (
    id         UUID PRIMARY KEY,
    name       TEXT        NOT NULL,
    -- Empty once its maker is gone. A shared filter stays for the others.
    owner_id   UUID REFERENCES users (id) ON DELETE SET NULL,
    is_shared  BOOLEAN     NOT NULL,
    settings   JSONB       NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX noc_wall_filters_owner_id ON noc_wall_filters (owner_id);

-- Leads who see the wall share filters with their team, as they share views of
-- tickets.
INSERT INTO role_permissions (role_id, permission)
SELECT wall.role_id, 'noc_wall.share_filters'
FROM role_permissions AS wall
JOIN role_permissions AS lead ON lead.role_id = wall.role_id
                             AND lead.permission = 'tickets.assign'
JOIN roles ON roles.id = wall.role_id AND roles.portal = 'operations'
WHERE wall.permission = 'noc_wall.view'
ON CONFLICT DO NOTHING;

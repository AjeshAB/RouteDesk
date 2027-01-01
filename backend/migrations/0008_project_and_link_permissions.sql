-- "Organisations" are called projects in the product, so their permissions are too.
UPDATE role_permissions
SET permission = 'projects.' || split_part(permission, '.', 2)
WHERE permission LIKE 'organisations.%';

UPDATE roles
SET description = replace(description, 'Organisations, ', 'Projects, ')
WHERE description LIKE 'Organisations, %';

-- Gives `added` to every ordinary role that holds `held`, so that existing roles
-- keep working the way their owners expect.
INSERT INTO role_permissions (role_id, permission)
SELECT DISTINCT role_permissions.role_id, grants.added
FROM role_permissions
JOIN roles ON roles.id = role_permissions.role_id AND roles.portal = 'operations'
JOIN (VALUES
    -- Wi-Fi passwords got a permission of their own.
    ('links.reveal_passwords', 'links.reveal_wifi_passwords'),
    -- Whoever works with links needs the list of ISPs and the editable lists.
    ('links.view', 'isps.view'),
    ('links.view', 'settings.view'),
    ('links.create', 'isps.create'),
    ('links.edit', 'isps.edit'),
    -- The network team decides whether a new link is accepted.
    ('noc_wall.view', 'links.accept')
) AS grants (held, added) ON grants.held = role_permissions.permission
ON CONFLICT DO NOTHING;

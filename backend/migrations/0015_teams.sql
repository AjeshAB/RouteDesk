-- Teams of staff. A person is a lead or an employee in each of their teams, and
-- gets the role that the team gives to that position.

CREATE TABLE teams (
    id               UUID PRIMARY KEY,
    name             TEXT        NOT NULL,
    description      TEXT        NOT NULL DEFAULT '',
    -- What leads and employees may do. Empty if the team itself gives no access.
    -- RESTRICT: a role that a team gives cannot be removed.
    lead_role_id     UUID REFERENCES roles (id) ON DELETE RESTRICT,
    employee_role_id UUID REFERENCES roles (id) ON DELETE RESTRICT,
    -- Teams are switched off, not deleted, so that old records stay readable.
    is_active        BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX teams_name_unique ON teams (lower(name));
CREATE INDEX teams_lead_role_id ON teams (lead_role_id);
CREATE INDEX teams_employee_role_id ON teams (employee_role_id);

CREATE TABLE team_members (
    team_id  UUID NOT NULL REFERENCES teams (id) ON DELETE CASCADE,
    user_id  UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    position TEXT NOT NULL CHECK (position IN ('lead', 'employee')),
    PRIMARY KEY (team_id, user_id)
);
CREATE INDEX team_members_user_id ON team_members (user_id);

-- Every role that a person has, given directly or through a team. Whatever
-- decides about access reads this. `user_roles` holds only the direct ones.
CREATE VIEW user_access_roles AS
SELECT user_id, role_id FROM user_roles
UNION
SELECT team_members.user_id, given.role_id
FROM team_members
JOIN teams ON teams.id = team_members.team_id AND teams.is_active
CROSS JOIN LATERAL (
    SELECT CASE team_members.position
        WHEN 'lead' THEN teams.lead_role_id
        ELSE teams.employee_role_id
    END AS role_id
) AS given
WHERE given.role_id IS NOT NULL;

-- People in a team are called employees. Roles that were renamed stay as they are.
UPDATE roles
SET name = replace(name, ' member', ' employee')
WHERE name IN ('Accounts member', 'Delivery member', 'Feasibility member', 'Network member')
  AND NOT EXISTS (
      SELECT 1 FROM roles AS other
      WHERE lower(other.name) = lower(replace(roles.name, ' member', ' employee')));

-- The sales team is new, so it needs roles. One that exists already is kept.
WITH added AS (
    INSERT INTO roles (id, name, description, portal) VALUES
        (gen_random_uuid(), 'Sales lead', 'Requests from customers, and assigning tickets', 'operations'),
        (gen_random_uuid(), 'Sales employee', 'Requests from customers', 'operations')
    ON CONFLICT DO NOTHING
    RETURNING id, name
)
INSERT INTO role_permissions (role_id, permission)
SELECT added.id, preset.permission
FROM added
JOIN (VALUES
    ('dashboard.view', FALSE),
    ('projects.view', FALSE),
    ('locations.view', FALSE),
    ('links.view', FALSE),
    ('isps.view', FALSE),
    ('settings.view', FALSE),
    ('tickets.view', FALSE),
    ('tickets.create', FALSE),
    ('tickets.edit', FALSE),
    ('tickets.assign', TRUE)
) AS preset (permission, is_for_leads) ON added.name = 'Sales lead' OR NOT preset.is_for_leads;

-- Whoever manages users or assigns tickets has to see who is in which team.
INSERT INTO role_permissions (role_id, permission)
SELECT DISTINCT role_permissions.role_id, 'teams.view'
FROM role_permissions
JOIN roles ON roles.id = role_permissions.role_id AND roles.portal = 'operations'
WHERE role_permissions.permission IN ('users.view', 'tickets.assign')
ON CONFLICT DO NOTHING;

-- If a role was renamed or removed, its team starts without one.
INSERT INTO teams (id, name, description, lead_role_id, employee_role_id)
SELECT gen_random_uuid(), preset.name, preset.description, leads.id, employees.id
FROM (VALUES
    ('Delivery Masters', 'Installing links', 'Delivery lead', 'Delivery employee'),
    ('Feasibility Challengers', 'Checking new connections', 'Feasibility lead', 'Feasibility employee'),
    ('Network Warriors', 'Links that are down, and network checks', 'Network lead', 'Network employee'),
    ('Sales Team', 'Requests from customers', 'Sales lead', 'Sales employee')
) AS preset (name, description, lead_role, employee_role)
LEFT JOIN roles AS leads
    ON leads.name = preset.lead_role AND leads.portal = 'operations' AND NOT leads.is_protected
LEFT JOIN roles AS employees
    ON employees.name = preset.employee_role AND employees.portal = 'operations'
    AND NOT employees.is_protected;

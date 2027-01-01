-- Alerts: rules about who is told what, pauses, and the alerts themselves.

-- A rule replaces the one further up as a whole. With no owner it is the
-- company's. Its settings are described by domain::alerts::AlertRuleInput.
CREATE TABLE alert_rules (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event       TEXT        NOT NULL,
    project_id  UUID REFERENCES projects (id) ON DELETE CASCADE,
    location_id UUID REFERENCES locations (id) ON DELETE CASCADE,
    link_id     UUID REFERENCES links (id) ON DELETE CASCADE,
    settings    JSONB       NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (num_nonnulls(project_id, location_id, link_id) <= 1),
    UNIQUE NULLS NOT DISTINCT (event, project_id, location_id, link_id)
);
CREATE INDEX alert_rules_project_id ON alert_rules (project_id);
CREATE INDEX alert_rules_location_id ON alert_rules (location_id);
CREATE INDEX alert_rules_link_id ON alert_rules (link_id);

CREATE TABLE alert_pauses (
    id          UUID PRIMARY KEY,
    project_id  UUID REFERENCES projects (id) ON DELETE CASCADE,
    location_id UUID REFERENCES locations (id) ON DELETE CASCADE,
    link_id     UUID REFERENCES links (id) ON DELETE CASCADE,
    ends_at     TIMESTAMPTZ NOT NULL,
    reason      TEXT,
    actor_id    UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (num_nonnulls(project_id, location_id, link_id) <= 1)
);

CREATE TABLE alerts (
    id            UUID PRIMARY KEY,
    event         TEXT        NOT NULL,
    -- Names what it is about, so that it is raised only once.
    key           TEXT        NOT NULL UNIQUE,
    project_id    UUID        NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    location_id   UUID REFERENCES locations (id) ON DELETE CASCADE,
    link_id       UUID REFERENCES links (id) ON DELETE CASCADE,
    invoice_id    UUID REFERENCES invoices (id) ON DELETE CASCADE,
    time_zone     TEXT        NOT NULL,
    subject       TEXT        NOT NULL,
    message       TEXT        NOT NULL,
    opened_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- When it stopped being true.
    closed_at     TIMESTAMPTZ,
    -- Who takes care of it, which stops reminders.
    taken_by      UUID REFERENCES users (id) ON DELETE SET NULL,
    taken_at      TIMESTAMPTZ,
    first_sent_at TIMESTAMPTZ,
    last_sent_at  TIMESTAMPTZ,
    escalated_at  TIMESTAMPTZ
);
CREATE INDEX alerts_open ON alerts (event) WHERE closed_at IS NULL;
CREATE INDEX alerts_project_id ON alerts (project_id);
CREATE INDEX alerts_location_id ON alerts (location_id);
CREATE INDEX alerts_link_id ON alerts (link_id);
CREATE INDEX alerts_invoice_id ON alerts (invoice_id);

-- Who sees an alert on screen.
CREATE TABLE alert_users (
    alert_id UUID        NOT NULL REFERENCES alerts (id) ON DELETE CASCADE,
    user_id  UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    read_at  TIMESTAMPTZ,
    PRIMARY KEY (alert_id, user_id)
);
CREATE INDEX alert_users_user_id ON alert_users (user_id);

-- Emails on their way. They are written together with the alert and sent
-- afterwards, so none is lost if the mail server is away for a while.
CREATE TABLE alert_emails (
    id         UUID PRIMARY KEY,
    alert_id   UUID        NOT NULL REFERENCES alerts (id) ON DELETE CASCADE,
    address    TEXT        NOT NULL,
    tries      INTEGER     NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    sent_at    TIMESTAMPTZ
);
CREATE INDEX alert_emails_waiting ON alert_emails (created_at) WHERE sent_at IS NULL;

-- Starting rules of the company. Only staff are told, and only on screen, until
-- an administrator decides otherwise: nobody should email customers by surprise.
INSERT INTO alert_rules (event, settings)
SELECT preset.event, jsonb_build_object(
    'is_on', TRUE, 'on_screen', TRUE, 'by_email', FALSE,
    'conditions', preset.conditions::jsonb,
    'recipients', jsonb_build_object('role_ids', (
        SELECT coalesce(jsonb_agg(roles.id), '[]') FROM roles
        WHERE portal = 'operations' AND (is_protected OR name = ANY (preset.roles))
    ))
)
FROM (VALUES
    ('link_down', '{"checks": 3}', ARRAY['Network lead', 'Network member']),
    ('link_up', '{}', ARRAY['Network lead', 'Network member']),
    ('site_down', '{"minutes": 0}', ARRAY['Network lead', 'Network member']),
    ('on_backup', '{"minutes": 5}', ARRAY['Network lead', 'Network member']),
    ('link_weak', '{"loss_percent": 5, "checks": 3}', ARRAY['Network lead', 'Network member']),
    ('link_unstable', '{"drops": 5, "minutes": 60}', ARRAY['Network lead', 'Network member']),
    ('installation_late', '{"days_late": 1}', ARRAY['Delivery lead', 'Delivery member']),
    ('date_ending', '{"days_before": [30, 7]}', ARRAY['Feasibility lead']),
    ('isp_payment_due', '{"days_before": [7, 1]}', ARRAY['Accounts lead', 'Accounts member']),
    ('invoice_due', '{"days_before": [3], "days_after": [1, 7, 15]}',
        ARRAY['Accounts lead', 'Accounts member'])
) AS preset (event, conditions, roles);

-- Whoever can change settings can change alert rules.
INSERT INTO role_permissions (role_id, permission)
SELECT role_permissions.role_id, grants.added
FROM role_permissions
JOIN (VALUES
    ('settings.view', 'alerts.view'),
    ('settings.edit', 'alerts.edit')
) AS grants (held, added) ON grants.held = role_permissions.permission
ON CONFLICT DO NOTHING;

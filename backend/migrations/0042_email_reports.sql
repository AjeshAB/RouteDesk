-- Email reports: lists that go out by themselves every day, week or month. And
-- tickets for payments to ISPs that fall due.

CREATE TABLE email_reports (
    id            UUID PRIMARY KEY,
    name          TEXT      NOT NULL,
    -- Described by domain::email_reports::ReportKind.
    kind          TEXT      NOT NULL,
    is_on         BOOLEAN   NOT NULL,
    -- Only tickets of this team. A report about a team that is gone goes with it.
    team_id       UUID REFERENCES teams (id) ON DELETE CASCADE,
    -- The rest of domain::email_reports::EmailReportInput.
    settings      JSONB     NOT NULL,
    -- Up to when its times were dealt with, as the clock shows it where our company
    -- is. So a report that was just switched on does not make up for this morning.
    handled_until TIMESTAMP NOT NULL
);
CREATE UNIQUE INDEX email_reports_name_unique ON email_reports (lower(name));
CREATE INDEX email_reports_team_id ON email_reports (team_id);

-- What was written. It is removed after a while, because it holds amounts and names.
CREATE TABLE email_report_runs (
    id         UUID PRIMARY KEY,
    report_id  UUID        NOT NULL REFERENCES email_reports (id) ON DELETE CASCADE,
    subject    TEXT        NOT NULL,
    plain      TEXT        NOT NULL,
    html       TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX email_report_runs_report_id ON email_report_runs (report_id, created_at DESC);

-- One email for each address, so that nobody sees the others.
CREATE TABLE email_report_emails (
    id          UUID PRIMARY KEY,
    run_id      UUID        NOT NULL REFERENCES email_report_runs (id) ON DELETE CASCADE,
    address     TEXT        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    tries       INTEGER     NOT NULL DEFAULT 0,
    next_try_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- What the mail server said about the last try.
    problem     TEXT,
    sent_at     TIMESTAMPTZ,
    -- Given up.
    failed_at   TIMESTAMPTZ
);
CREATE INDEX email_report_emails_run_id ON email_report_emails (run_id);
CREATE INDEX email_report_emails_waiting ON email_report_emails (next_try_at)
    WHERE sent_at IS NULL AND failed_at IS NULL;

-- Reports to start from. They are off: nobody should get emails by surprise after an
-- update, and there may be no mail server yet.
INSERT INTO email_reports (id, name, kind, is_on, team_id, settings, handled_until)
SELECT gen_random_uuid(), preset.name, preset.kind, FALSE,
       (SELECT id FROM teams WHERE teams.name = ANY (preset.teams) LIMIT 1),
       jsonb_build_object(
           'schedule', jsonb_build_object(
               'frequency', preset.frequency, 'weekdays', preset.weekdays::jsonb,
               'month_day', 1, 'at', '09:00:00'),
           'recipients', jsonb_build_object('role_ids', (
               SELECT coalesce(jsonb_agg(roles.id), '[]') FROM roles
               WHERE portal = 'operations' AND (name = ANY (preset.roles)
                                                OR preset.for_admins AND is_protected))),
           'days_ahead', preset.days_ahead,
           'skips_empty', TRUE),
       now()
FROM (VALUES
    ('Network tickets', 'team_tickets', ARRAY['Network', 'Network Warriors'],
     'daily', '[1, 2, 3, 4, 5, 6]', ARRAY['Network lead'], FALSE, 0),
    ('Feasibility tickets', 'team_tickets', ARRAY['Feasibility', 'Feasibility Challengers'],
     'daily', '[1, 2, 3, 4, 5, 6]', ARRAY['Feasibility lead'], FALSE, 0),
    ('Ticket activity, daily', 'ticket_activity', '{}',
     'daily', '[1, 2, 3, 4, 5, 6]', '{}', TRUE, 0),
    ('Ticket activity, weekly', 'ticket_activity', '{}', 'weekly', '[1]', '{}', TRUE, 0),
    ('Ticket activity, monthly', 'ticket_activity', '{}', 'monthly', '[1]', '{}', TRUE, 0),
    ('Overdue customer invoices', 'unpaid_invoices', '{}', 'daily', '[1, 2, 3, 4, 5, 6]',
     ARRAY['Accounts lead', 'Accounts member'], FALSE, 0),
    ('ISP payments to make', 'isp_payments_due', '{}', 'daily', '[1, 2, 3, 4, 5, 6]',
     ARRAY['Accounts lead', 'Accounts member'], FALSE, 7),
    ('Missing ISP invoices', 'missing_isp_bills', '{}', 'daily', '[1, 2, 3, 4, 5, 6]',
     ARRAY['Accounts lead', 'Accounts member'], FALSE, 0)
) AS preset (name, kind, teams, frequency, weekdays, roles, for_admins, days_ahead)
-- A team that was renamed has no report to start from.
WHERE preset.kind <> 'team_tickets'
   OR EXISTS (SELECT 1 FROM teams WHERE teams.name = ANY (preset.teams));

ALTER TABLE ticket_settings
    -- The type of the ticket for an ISP payment that falls due. Empty for no ticket.
    ADD COLUMN payment_type_id UUID REFERENCES ticket_types (id),
    -- How many days before it is due the ticket is raised.
    ADD COLUMN payment_days    INTEGER NOT NULL DEFAULT 7
        CHECK (payment_days BETWEEN 0 AND 60),
    -- What fell due before this day gets no ticket. Otherwise switching this on would
    -- raise one for every old cost that nobody recorded a payment for.
    ADD COLUMN payment_since   DATE    NOT NULL DEFAULT CURRENT_DATE;
UPDATE ticket_settings SET payment_type_id =
    (SELECT id FROM ticket_types WHERE name = 'Recurring payment' AND is_active);

-- The payments that a ticket is about, so that each gets one ticket.
CREATE TABLE ticket_isp_dues (
    ticket_id    UUID NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    -- A cost that was deleted is simply not due any more, so it may be gone.
    charge_id    UUID NOT NULL,
    period_start DATE NOT NULL,
    period_end   DATE NOT NULL,
    due_on       DATE NOT NULL,
    PRIMARY KEY (ticket_id, charge_id, period_start)
);
CREATE INDEX ticket_isp_dues_charge_id ON ticket_isp_dues (charge_id);

-- One line for every email that RouteDesk sends or reads, so that administrators can
-- see what went out, what came in and what failed, in one place.
--
-- Only the envelope is kept: addresses, subject and what became of it. Bodies stay
-- out, because some hold secrets, such as the link of a password reset. Lines are
-- removed after 90 days.
CREATE TABLE mail_logs (
    -- The id of the email in its own table, where it has one, so that later tries
    -- find their line.
    id           UUID PRIMARY KEY,
    direction    TEXT        NOT NULL CHECK (direction IN ('sent', 'received')),
    kind         TEXT        NOT NULL CHECK (kind IN (
        'ticket', 'alert', 'report', 'password_reset', 'test_email', 'report_test')),
    -- What it was about, such as the event of a ticket email or what became of one
    -- that came in.
    detail       TEXT,
    -- Empty for sent emails while no mail server is set up: they only went to the
    -- program's log.
    from_address TEXT,
    to_address   TEXT,
    subject      TEXT        NOT NULL DEFAULT '',
    status       TEXT        NOT NULL CHECK (status IN (
        'queued', 'sent', 'failed', 'cancelled', 'received')),
    tries        INTEGER     NOT NULL DEFAULT 0,
    -- What the mail server said about the last try, or why it was not sent.
    problem      TEXT,
    ticket_id    UUID REFERENCES tickets (id) ON DELETE SET NULL,
    project_id   UUID REFERENCES projects (id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    sent_at      TIMESTAMPTZ
);
CREATE INDEX mail_logs_created_at ON mail_logs (created_at DESC, id);
CREATE INDEX mail_logs_status ON mail_logs (status, created_at DESC);
CREATE INDEX mail_logs_ticket_id ON mail_logs (ticket_id);
CREATE INDEX mail_logs_project_id ON mail_logs (project_id);

-- What the tables of each kind already hold, so that the log does not start empty.
INSERT INTO mail_logs (id, direction, kind, detail, to_address, subject, status, tries,
                       problem, ticket_id, project_id, created_at, updated_at, sent_at)
SELECT ticket_emails.id, 'sent', 'ticket', event, address, ticket_emails.subject,
       CASE WHEN sent_at IS NOT NULL THEN 'sent'
            WHEN failed_at IS NOT NULL THEN 'failed'
            ELSE 'queued' END,
       tries, problem, ticket_id, tickets.project_id, ticket_emails.created_at,
       coalesce(sent_at, failed_at, ticket_emails.created_at), sent_at
FROM ticket_emails
JOIN tickets ON tickets.id = ticket_emails.ticket_id
WHERE ticket_emails.created_at > now() - INTERVAL '90 days';

INSERT INTO mail_logs (id, direction, kind, detail, to_address, subject, status, tries,
                       ticket_id, project_id, created_at, updated_at, sent_at)
SELECT alert_emails.id, 'sent', 'alert', alerts.event, address, alerts.subject,
       CASE WHEN sent_at IS NOT NULL THEN 'sent'
            WHEN tries >= 10 THEN 'failed'
            ELSE 'queued' END,
       tries, alerts.ticket_id, alerts.project_id, alert_emails.created_at,
       coalesce(sent_at, alert_emails.created_at), sent_at
FROM alert_emails
JOIN alerts ON alerts.id = alert_emails.alert_id
WHERE alert_emails.created_at > now() - INTERVAL '90 days';

INSERT INTO mail_logs (id, direction, kind, detail, to_address, subject, status, tries,
                       problem, created_at, updated_at, sent_at)
SELECT email_report_emails.id, 'sent', 'report', email_reports.name, address,
       email_report_runs.subject,
       CASE WHEN sent_at IS NOT NULL THEN 'sent'
            WHEN failed_at IS NOT NULL THEN 'failed'
            ELSE 'queued' END,
       tries, problem, email_report_emails.created_at,
       coalesce(sent_at, failed_at, email_report_emails.created_at), sent_at
FROM email_report_emails
JOIN email_report_runs ON email_report_runs.id = email_report_emails.run_id
JOIN email_reports ON email_reports.id = email_report_runs.report_id
WHERE email_report_emails.created_at > now() - INTERVAL '90 days';

INSERT INTO mail_logs (id, direction, kind, detail, from_address, subject, status,
                       ticket_id, project_id, created_at, updated_at)
SELECT received_emails.id, 'received', 'ticket', outcome, address,
       coalesce(received_emails.subject, ''), 'received', ticket_id, tickets.project_id,
       received_at, received_at
FROM received_emails
LEFT JOIN tickets ON tickets.id = received_emails.ticket_id
WHERE received_at > now() - INTERVAL '90 days';

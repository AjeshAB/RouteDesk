-- Emails between customers and the helpdesk.

-- One row for the whole company.
CREATE TABLE ticket_email_settings (
    id             UUID PRIMARY KEY,
    is_only_row    BOOLEAN NOT NULL DEFAULT TRUE UNIQUE CHECK (is_only_row),
    -- The type of a ticket that somebody raises by email.
    type_id        UUID    NOT NULL REFERENCES ticket_types (id),
    -- Otherwise only people with a login, and contacts.
    accepts_anyone BOOLEAN NOT NULL DEFAULT TRUE
);
INSERT INTO ticket_email_settings (id, type_id)
SELECT gen_random_uuid(), id FROM ticket_types
ORDER BY name = 'General request' DESC, is_active DESC, position DESC LIMIT 1;

-- What customers are emailed. All of it is off: nobody should email customers by
-- surprise after an update.
CREATE TABLE ticket_email_messages (
    event TEXT PRIMARY KEY CHECK (event IN ('received', 'added', 'replied', 'closed')),
    is_on BOOLEAN NOT NULL DEFAULT FALSE,
    text  TEXT    NOT NULL
);
INSERT INTO ticket_email_messages (event, text) VALUES
    ('received',
     E'Hello,\n\nThank you for your message. It has the number {ticket}, and we will write to you as soon as we know more.\n\nSubject: {subject}\nLocation: {location}'),
    ('added',
     E'Hello,\n\nWe are working on this for you. It has the number {ticket}, and you will get our answers by email.\n\nSubject: {subject}\nLocation: {location}'),
    ('replied', '{message}'),
    ('closed',
     E'Hello,\n\nTicket {ticket} is done. Please tell us if you still notice a problem.\n\nSubject: {subject}\nLocation: {location}');

ALTER TABLE tickets
    -- Who gets the emails about it, in small letters.
    ADD COLUMN email_addresses TEXT[] NOT NULL DEFAULT '{}',
    -- Name and address of whoever raised it by email.
    ADD COLUMN sender          TEXT;
-- Customers who raised a ticket get its emails once those are switched on.
UPDATE tickets SET email_addresses = ARRAY[users.email]
FROM users
WHERE users.id = tickets.created_by AND tickets.is_for_customer
  AND EXISTS (SELECT 1 FROM user_projects
              WHERE user_id = users.id AND project_id = tickets.project_id);

-- Name and address of whoever wrote by email, also if they have a login.
ALTER TABLE ticket_entries ADD COLUMN sender TEXT;

-- Emails about tickets, those that wait and those that are sent. The id is part of
-- the Message-ID, so an answer leads back to the ticket.
CREATE TABLE ticket_emails (
    id          UUID PRIMARY KEY,
    ticket_id   UUID        NOT NULL REFERENCES tickets (id) ON DELETE CASCADE,
    -- The answer that it carries.
    entry_id    UUID REFERENCES ticket_entries (id) ON DELETE SET NULL,
    event       TEXT        NOT NULL,
    address     TEXT        NOT NULL,
    subject     TEXT        NOT NULL,
    body        TEXT        NOT NULL,
    -- Whether the person can open the ticket in the customer portal.
    has_page    BOOLEAN     NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    tries       INTEGER     NOT NULL DEFAULT 0,
    next_try_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- What the mail server said about the last try.
    problem     TEXT,
    sent_at     TIMESTAMPTZ,
    -- Given up.
    failed_at   TIMESTAMPTZ
);
CREATE INDEX ticket_emails_ticket_id ON ticket_emails (ticket_id);
CREATE INDEX ticket_emails_entry_id ON ticket_emails (entry_id);
CREATE INDEX ticket_emails_waiting ON ticket_emails (next_try_at)
    WHERE sent_at IS NULL AND failed_at IS NULL;

-- Emails that came in, without their text. They show what became of each, and keep
-- one that is read twice from becoming two tickets.
CREATE TABLE received_emails (
    id          UUID PRIMARY KEY,
    message_id  TEXT UNIQUE,
    address     TEXT,
    subject     TEXT,
    received_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    outcome     TEXT        NOT NULL,
    ticket_id   UUID REFERENCES tickets (id) ON DELETE SET NULL
);
CREATE INDEX received_emails_received_at ON received_emails (received_at DESC);
CREATE INDEX received_emails_ticket_id ON received_emails (ticket_id);

-- How far each mailbox was read.
CREATE TABLE mailboxes (
    name         TEXT PRIMARY KEY,
    -- Numbers of the mail server. Empty until it was reached once.
    uid_validity BIGINT,
    last_uid     BIGINT,
    read_at      TIMESTAMPTZ,
    problem      TEXT,
    -- Since when the next message cannot be handled.
    stuck_since  TIMESTAMPTZ
);

-- A mail server can be away for hours, so the time between two tries grows.
ALTER TABLE alert_emails ADD COLUMN next_try_at TIMESTAMPTZ NOT NULL DEFAULT now();

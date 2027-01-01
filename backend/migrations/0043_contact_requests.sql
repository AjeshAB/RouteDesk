-- Messages sent with the contact form of the public website.
--
-- Each one becomes a ticket, which holds what the visitor wrote. This table only
-- remembers when an address wrote, so that nobody can fill the helpdesk by
-- sending the form again and again.
CREATE TABLE contact_requests (
    id         UUID PRIMARY KEY,
    email      TEXT        NOT NULL,
    -- SET NULL: deleting the ticket must not bring back the right to write.
    ticket_id  UUID REFERENCES tickets (id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX contact_requests_email ON contact_requests (email, created_at DESC);
CREATE INDEX contact_requests_created_at ON contact_requests (created_at DESC);

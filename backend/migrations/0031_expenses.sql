-- What the office spends, and one-off payments for a location.

ALTER TABLE list_options DROP CONSTRAINT list_options_list_check;
ALTER TABLE list_options ADD CONSTRAINT list_options_list_check CHECK (list IN
    ('location_type', 'product', 'link_role', 'connection_type', 'equipment_type', 'charge_type',
     'file_type', 'office_expense_type', 'location_expense_type'));
INSERT INTO list_options (list, label, position) VALUES
    ('office_expense_type', 'Rent', 1),
    ('office_expense_type', 'Salaries', 2),
    ('office_expense_type', 'Electricity and water', 3),
    ('office_expense_type', 'Phone and internet', 4),
    ('office_expense_type', 'Software', 5),
    ('office_expense_type', 'Travel', 6),
    ('office_expense_type', 'Food and drinks', 7),
    ('office_expense_type', 'Office supplies', 8),
    ('office_expense_type', 'Repairs', 9),
    ('office_expense_type', 'Other', 10),
    ('location_expense_type', 'Installation', 1),
    ('location_expense_type', 'Cabling', 2),
    ('location_expense_type', 'Equipment', 3),
    ('location_expense_type', 'Technician visit', 4),
    ('location_expense_type', 'Travel', 5),
    ('location_expense_type', 'Repair', 6),
    ('location_expense_type', 'Courier', 7),
    ('location_expense_type', 'Permission or access fee', 8),
    ('location_expense_type', 'Other', 9);

CREATE TABLE expenses (
    id          UUID PRIMARY KEY,
    kind        TEXT        NOT NULL CHECK (kind IN ('office', 'location')),
    location_id UUID CONSTRAINT expenses_location_fkey REFERENCES locations (id),
    type_id     UUID        NOT NULL REFERENCES list_options (id),
    spent_on    DATE        NOT NULL,
    description TEXT        NOT NULL,
    currency    TEXT        NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    -- With tax, in hundredths (paise).
    amount      BIGINT      NOT NULL CHECK (amount BETWEEN 1 AND 100000000000),
    paid_to     TEXT,
    method      TEXT        NOT NULL CHECK (method IN
        ('bank_transfer', 'upi', 'cheque', 'card', 'cash', 'other')),
    reference   TEXT,
    created_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK ((kind = 'location') = (location_id IS NOT NULL))
);
CREATE INDEX expenses_spent_on ON expenses (kind, spent_on);
CREATE INDEX expenses_location_id ON expenses (location_id);

ALTER TABLE files ADD COLUMN expense_id UUID REFERENCES expenses (id) ON DELETE CASCADE;
ALTER TABLE files DROP CONSTRAINT files_one_owner;
ALTER TABLE files ADD CONSTRAINT files_one_owner CHECK
    (num_nonnulls(project_id, location_id, isp_id, link_id, ticket_id, isp_payment_id,
                  expense_id) = 1);
CREATE INDEX files_expense_id ON files (expense_id);

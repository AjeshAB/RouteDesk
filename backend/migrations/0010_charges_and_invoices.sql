-- Prices, the invoices made from them, and what was paid. Amounts are whole
-- hundredths (paise), so that nothing is lost to rounding.

-- Lets the database refuse overlapping periods for the same charge.
CREATE EXTENSION IF NOT EXISTS btree_gist;

ALTER TABLE list_options DROP CONSTRAINT list_options_list_check;
ALTER TABLE list_options ADD CONSTRAINT list_options_list_check CHECK (list IN
    ('location_type', 'product', 'link_role', 'connection_type', 'equipment_type', 'charge_type'));
INSERT INTO list_options (list, label, position) VALUES
    ('charge_type', 'Internet plan', 1),
    ('charge_type', 'Static IP', 2),
    ('charge_type', 'Managed service fee', 3),
    ('charge_type', 'Router rent', 4),
    ('charge_type', 'Installation', 5),
    ('charge_type', 'Equipment', 6),
    ('charge_type', 'Site visit', 7),
    ('charge_type', 'Deposit', 8),
    ('charge_type', 'Other', 9);

-- How the customer behind a billing profile is invoiced.
ALTER TABLE billing_profiles
    -- Used for everything whose location has no profile of its own.
    ADD COLUMN is_default    BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN seller_id     UUID CONSTRAINT billing_profiles_seller_fkey REFERENCES sellers (id),
    -- Exports and special economic zones.
    ADD COLUMN is_zero_rated BOOLEAN NOT NULL DEFAULT FALSE,
    -- Empty: the day on which the charge started. 31: the last day of the month.
    ADD COLUMN invoice_day   INTEGER CHECK (invoice_day BETWEEN 1 AND 31),
    ADD COLUMN part_period   TEXT    NOT NULL DEFAULT 'by_day'
        CHECK (part_period IN ('by_day', 'full', 'free')),
    ADD COLUMN due_days      INTEGER NOT NULL DEFAULT 15 CHECK (due_days BETWEEN 0 AND 365),
    ADD COLUMN grouping      TEXT    NOT NULL DEFAULT 'profile'
        CHECK (grouping IN ('profile', 'location', 'link')),
    ADD COLUMN is_auto_issue BOOLEAN NOT NULL DEFAULT FALSE;
UPDATE billing_profiles SET is_default = TRUE
WHERE id IN (SELECT DISTINCT ON (project_id) id FROM billing_profiles ORDER BY project_id, created_at, id);
CREATE UNIQUE INDEX billing_profiles_one_default ON billing_profiles (project_id) WHERE is_default;

CREATE TABLE charges (
    id              UUID PRIMARY KEY,
    project_id      UUID REFERENCES projects (id) ON DELETE CASCADE,
    location_id     UUID REFERENCES locations (id) ON DELETE CASCADE,
    link_id         UUID REFERENCES links (id) ON DELETE CASCADE,
    -- What the customer pays us, or what we pay the ISP.
    side            TEXT    NOT NULL CHECK (side IN ('customer', 'isp')),
    type_id         UUID    NOT NULL REFERENCES list_options (id),
    tax_category_id UUID REFERENCES tax_categories (id),
    description     TEXT,
    currency        TEXT    NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    amount          BIGINT  NOT NULL CHECK (amount BETWEEN 0 AND 100000000000),
    quantity        INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 100000),
    discount_bp     INTEGER NOT NULL DEFAULT 0 CHECK (discount_bp BETWEEN 0 AND 10000),
    unit            TEXT    NOT NULL CHECK (unit IN ('once', 'day', 'month')),
    -- The amount is for this many days or months...
    price_every     INTEGER NOT NULL CHECK (price_every BETWEEN 1 AND 1000),
    -- ...and is invoiced after this many, a multiple of it.
    bill_every      INTEGER NOT NULL CHECK (bill_every BETWEEN 1 AND 1000),
    timing          TEXT    NOT NULL CHECK (timing IN ('advance', 'arrears')),
    starts_on       DATE    NOT NULL,
    ends_on         DATE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (num_nonnulls(project_id, location_id, link_id) = 1),
    CHECK (ends_on >= starts_on),
    CHECK (bill_every % price_every = 0),
    CHECK (side = 'isp' OR tax_category_id IS NOT NULL)
);
CREATE INDEX charges_project_id ON charges (project_id);
CREATE INDEX charges_location_id ON charges (location_id);
CREATE INDEX charges_link_id ON charges (link_id);

-- Invoices and credit notes. What is printed is copied here, so that later
-- changes to a customer or a rate do not touch it.
CREATE TABLE invoices (
    id                 UUID PRIMARY KEY,
    kind               TEXT        NOT NULL CHECK (kind IN ('invoice', 'credit_note')),
    -- For a credit note: the invoice it corrects.
    corrects_id        UUID REFERENCES invoices (id),
    project_id         UUID        NOT NULL,
    billing_profile_id UUID        NOT NULL,
    seller_id          UUID        NOT NULL CONSTRAINT invoices_seller_fkey REFERENCES sellers (id),
    -- Empty while it is a draft.
    number             TEXT,
    issued_on          DATE,
    due_on             DATE,
    currency           TEXT        NOT NULL,
    seller             JSONB       NOT NULL,
    buyer              JSONB       NOT NULL,
    place_country      TEXT        NOT NULL,
    place_region       TEXT,
    place_name         TEXT        NOT NULL,
    is_zero_rated      BOOLEAN     NOT NULL,
    note               TEXT,
    net                BIGINT      NOT NULL,
    tax                BIGINT      NOT NULL,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT invoices_billing_profile_fkey FOREIGN KEY (billing_profile_id, project_id)
        REFERENCES billing_profiles (id, project_id) ON DELETE RESTRICT,
    UNIQUE (seller_id, number),
    CHECK ((kind = 'credit_note') = (corrects_id IS NOT NULL)),
    CHECK ((number IS NULL) = (issued_on IS NULL))
);
CREATE INDEX invoices_project_id ON invoices (project_id);
CREATE INDEX invoices_corrects_id ON invoices (corrects_id);

CREATE TABLE invoice_lines (
    id              UUID PRIMARY KEY,
    invoice_id      UUID    NOT NULL REFERENCES invoices (id) ON DELETE CASCADE,
    position        INTEGER NOT NULL,
    charge_id       UUID CONSTRAINT invoice_lines_charge_fkey REFERENCES charges (id) ON DELETE RESTRICT,
    -- For a credit note: the line it corrects.
    corrects_id     UUID REFERENCES invoice_lines (id),
    tax_category_id UUID REFERENCES tax_categories (id),
    description     TEXT    NOT NULL,
    -- Which site and link it is for.
    place           TEXT    NOT NULL,
    service_code    TEXT,
    period_start    DATE    NOT NULL,
    period_end      DATE    NOT NULL,
    unit_price      BIGINT  NOT NULL,
    -- Thousandths, because part of a month can be billed.
    quantity_milli  BIGINT  NOT NULL,
    discount_bp     INTEGER NOT NULL,
    net             BIGINT  NOT NULL,
    -- Whether this line stands for its period. FALSE on credit notes, and when a
    -- credit note gave the period back to be invoiced again.
    holds_period    BOOLEAN NOT NULL,
    CHECK (period_end >= period_start),
    -- No day can be invoiced twice, even if two people press the button at once.
    CONSTRAINT invoice_lines_no_double_billing EXCLUDE USING gist
        (charge_id WITH =, daterange(period_start, period_end, '[]') WITH &&) WHERE (holds_period)
);
CREATE INDEX invoice_lines_invoice_id ON invoice_lines (invoice_id);
CREATE INDEX invoice_lines_corrects_id ON invoice_lines (corrects_id);

CREATE TABLE invoice_line_taxes (
    line_id  UUID    NOT NULL REFERENCES invoice_lines (id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    name     TEXT    NOT NULL,
    rate_bp  INTEGER NOT NULL,
    amount   BIGINT  NOT NULL,
    PRIMARY KEY (line_id, position)
);

CREATE TABLE payments (
    id          UUID PRIMARY KEY,
    invoice_id  UUID        NOT NULL REFERENCES invoices (id) ON DELETE RESTRICT,
    paid_on     DATE        NOT NULL,
    method      TEXT        NOT NULL CHECK (method IN
        ('bank_transfer', 'upi', 'cheque', 'card', 'cash', 'other')),
    reference   TEXT,
    amount      BIGINT      NOT NULL CHECK (amount >= 0),
    -- Income tax that the customer held back and pays for us (TDS).
    withheld    BIGINT      NOT NULL DEFAULT 0 CHECK (withheld >= 0),
    note        TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (amount + withheld > 0)
);
CREATE INDEX payments_invoice_id ON payments (invoice_id);

-- Who sells, and which tax applies. Nothing about India is in the code: another
-- country is added as rows here.

ALTER TABLE countries
    -- Decides which day it is when an invoice is issued.
    ADD COLUMN time_zone TEXT NOT NULL DEFAULT 'UTC',
    -- Invoice numbers start again with every financial year.
    ADD COLUMN fiscal_year_start_month INTEGER NOT NULL DEFAULT 1
        CHECK (fiscal_year_start_month BETWEEN 1 AND 12);
UPDATE countries SET time_zone = 'Asia/Kolkata', fiscal_year_start_month = 4 WHERE code = 'IN';

-- Union territories without a legislature of their own. Sales within one carry
-- UTGST in place of SGST.
ALTER TABLE regions ADD COLUMN is_territory BOOLEAN NOT NULL DEFAULT FALSE;
UPDATE regions SET is_territory = TRUE
WHERE country_code = 'IN' AND code IN ('AN', 'CH', 'DH', 'LA', 'LD');

-- What is sold, as far as tax is concerned.
CREATE TABLE tax_categories (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    country_code TEXT    NOT NULL REFERENCES countries (code),
    name         TEXT    NOT NULL,
    -- SAC or HSN code in India. Printed on invoices.
    service_code TEXT,
    -- Whose state counts: that of the site, or that of the customer.
    place_rule   TEXT    NOT NULL CHECK (place_rule IN ('site', 'customer')),
    is_active    BOOLEAN NOT NULL DEFAULT TRUE
);
CREATE UNIQUE INDEX tax_categories_name_unique ON tax_categories (country_code, lower(name));

-- Rates in sets that start on a day and last until the next set starts. Old
-- sets stay, so an invoice always uses the rates of its own date.
CREATE TABLE tax_rates (
    category_id UUID    NOT NULL REFERENCES tax_categories (id) ON DELETE CASCADE,
    valid_from  DATE    NOT NULL,
    situation   TEXT    NOT NULL CHECK (situation IN
        ('same_region', 'same_territory', 'other_region', 'zero_rated')),
    position    INTEGER NOT NULL,
    -- Name of the tax, such as CGST.
    name        TEXT    NOT NULL,
    -- Hundredths of a percent: 900 is 9%.
    rate_bp     INTEGER NOT NULL CHECK (rate_bp BETWEEN 0 AND 10000),
    PRIMARY KEY (category_id, valid_from, situation, position)
);

WITH category AS (
    INSERT INTO tax_categories (country_code, name, service_code, place_rule)
    VALUES ('IN', 'Internet service', '998422', 'site')
    RETURNING id
)
INSERT INTO tax_rates (category_id, valid_from, situation, position, name, rate_bp)
SELECT id, DATE '2017-07-01', situation, position, rate.name, rate_bp
FROM category, (VALUES
    ('same_region', 1, 'CGST', 900),
    ('same_region', 2, 'SGST', 900),
    ('same_territory', 1, 'CGST', 900),
    ('same_territory', 2, 'UTGST', 900),
    ('other_region', 1, 'IGST', 1800),
    ('zero_rated', 1, 'IGST', 0)
) AS rate (situation, position, name, rate_bp);

-- For deposits and other amounts that are not a sale.
INSERT INTO tax_categories (country_code, name, place_rule) VALUES ('IN', 'Not taxed', 'site');

-- Our own legal names and registrations.
CREATE TABLE sellers (
    id              UUID PRIMARY KEY,
    legal_name      TEXT    NOT NULL,
    tax_number      TEXT,
    address         TEXT    NOT NULL,
    city            TEXT,
    country_code    TEXT    NOT NULL REFERENCES countries (code),
    region_code     TEXT,
    postal_code     TEXT,
    email           TEXT,
    phone           TEXT,
    -- Bank account or UPI address, printed on invoices.
    payment_details TEXT,
    -- Sentence that the law asks for on sales without tax to an SEZ or abroad.
    zero_rated_note TEXT,
    footer          TEXT,
    invoice_prefix  TEXT    NOT NULL CHECK (invoice_prefix ~ '^[A-Z0-9]{1,4}$'),
    credit_prefix   TEXT    NOT NULL CHECK (credit_prefix ~ '^[A-Z0-9]{1,4}$'),
    is_default      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (country_code, region_code) REFERENCES regions (country_code, code),
    CHECK (invoice_prefix <> credit_prefix)
);
CREATE UNIQUE INDEX sellers_one_default ON sellers (is_default) WHERE is_default;

-- The last number given out, per seller, kind and financial year.
CREATE TABLE number_series (
    seller_id   UUID    NOT NULL REFERENCES sellers (id),
    kind        TEXT    NOT NULL CHECK (kind IN ('invoice', 'credit_note')),
    fiscal_year TEXT    NOT NULL,
    last_number INTEGER NOT NULL,
    PRIMARY KEY (seller_id, kind, fiscal_year)
);

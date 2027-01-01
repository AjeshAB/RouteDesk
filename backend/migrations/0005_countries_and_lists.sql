-- Reference data that screens offer as choices: countries, their states, and
-- the lists that an administrator can extend.

CREATE TABLE countries (
    -- ISO 3166-1 alpha-2.
    code               TEXT PRIMARY KEY CHECK (code ~ '^[A-Z]{2}$'),
    name               TEXT NOT NULL,
    -- ISO 4217.
    currency           TEXT NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    -- What the country calls a business's tax number, such as "GST number".
    tax_number_label   TEXT NOT NULL,
    -- Regular expression that a tax number must match. Empty if not checked.
    tax_number_pattern TEXT
);

CREATE TABLE regions (
    country_code TEXT NOT NULL REFERENCES countries (code),
    code         TEXT NOT NULL,
    name         TEXT NOT NULL,
    -- What tax numbers issued in this region start with, if that is fixed.
    tax_prefix   TEXT,
    PRIMARY KEY (country_code, code)
);

INSERT INTO countries (code, name, currency, tax_number_label, tax_number_pattern) VALUES
    ('IN', 'India', 'INR', 'GST number', '^[0-9]{2}[A-Z]{5}[0-9]{4}[A-Z][0-9A-Z]Z[0-9A-Z]$');

INSERT INTO regions (country_code, code, name, tax_prefix) VALUES
    ('IN', 'AN', 'Andaman and Nicobar Islands', '35'),
    ('IN', 'AP', 'Andhra Pradesh', '37'),
    ('IN', 'AR', 'Arunachal Pradesh', '12'),
    ('IN', 'AS', 'Assam', '18'),
    ('IN', 'BR', 'Bihar', '10'),
    ('IN', 'CH', 'Chandigarh', '04'),
    ('IN', 'CG', 'Chhattisgarh', '22'),
    ('IN', 'DH', 'Dadra and Nagar Haveli and Daman and Diu', '26'),
    ('IN', 'DL', 'Delhi', '07'),
    ('IN', 'GA', 'Goa', '30'),
    ('IN', 'GJ', 'Gujarat', '24'),
    ('IN', 'HR', 'Haryana', '06'),
    ('IN', 'HP', 'Himachal Pradesh', '02'),
    ('IN', 'JK', 'Jammu and Kashmir', '01'),
    ('IN', 'JH', 'Jharkhand', '20'),
    ('IN', 'KA', 'Karnataka', '29'),
    ('IN', 'KL', 'Kerala', '32'),
    ('IN', 'LA', 'Ladakh', '38'),
    ('IN', 'LD', 'Lakshadweep', '31'),
    ('IN', 'MP', 'Madhya Pradesh', '23'),
    ('IN', 'MH', 'Maharashtra', '27'),
    ('IN', 'MN', 'Manipur', '14'),
    ('IN', 'ML', 'Meghalaya', '17'),
    ('IN', 'MZ', 'Mizoram', '15'),
    ('IN', 'NL', 'Nagaland', '13'),
    ('IN', 'OD', 'Odisha', '21'),
    ('IN', 'PY', 'Puducherry', '34'),
    ('IN', 'PB', 'Punjab', '03'),
    ('IN', 'RJ', 'Rajasthan', '08'),
    ('IN', 'SK', 'Sikkim', '11'),
    ('IN', 'TN', 'Tamil Nadu', '33'),
    ('IN', 'TS', 'Telangana', '36'),
    ('IN', 'TR', 'Tripura', '16'),
    ('IN', 'UP', 'Uttar Pradesh', '09'),
    ('IN', 'UK', 'Uttarakhand', '05'),
    ('IN', 'WB', 'West Bengal', '19');

-- Choices that an administrator can add to, rename or switch off. Nothing is
-- deleted, so that old records stay readable.
CREATE TABLE list_options (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    list       TEXT    NOT NULL CHECK (list IN
        ('location_type', 'product', 'link_role', 'connection_type', 'equipment_type')),
    label      TEXT    NOT NULL,
    position   INTEGER NOT NULL DEFAULT 0,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    -- For link roles: whether a location can have only one link in this role.
    is_single  BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX list_options_label_unique ON list_options (list, lower(label));

INSERT INTO list_options (list, label, position, is_single) VALUES
    ('location_type', 'Branch', 1, FALSE),
    ('location_type', 'Sub Branch', 2, FALSE),
    ('location_type', 'Head Office', 3, FALSE),
    ('location_type', 'Corporate Office', 4, FALSE),
    ('product', 'Internet Leased Line', 1, FALSE),
    ('product', 'Broadband', 2, FALSE),
    ('link_role', 'Primary', 1, TRUE),
    ('link_role', 'Secondary', 2, TRUE),
    ('link_role', 'Tertiary', 3, TRUE),
    ('link_role', 'Backup', 4, FALSE),
    ('connection_type', 'Internet leased line', 1, FALSE),
    ('connection_type', 'Fibre broadband', 2, FALSE),
    ('connection_type', 'Copper broadband', 3, FALSE),
    ('connection_type', 'Wireless (RF)', 4, FALSE),
    ('connection_type', '4G / 5G', 5, FALSE),
    ('connection_type', 'Satellite', 6, FALSE),
    ('equipment_type', 'Router', 1, FALSE),
    ('equipment_type', 'ONT / fibre modem', 2, FALSE),
    ('equipment_type', 'Modem', 3, FALSE),
    ('equipment_type', 'Firewall', 4, FALSE),
    ('equipment_type', 'Wi-Fi access point', 5, FALSE),
    ('equipment_type', 'SIM card', 6, FALSE),
    ('equipment_type', 'UPS', 7, FALSE);

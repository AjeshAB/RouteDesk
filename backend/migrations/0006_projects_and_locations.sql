-- Customers and their sites. Optional facts live in `details`, described by the
-- field catalogue in code (domain::fields). Columns are kept for what the
-- database searches, joins or checks.

-- Readable codes such as P-0001. They grow past four digits by themselves.
CREATE FUNCTION record_code(prefix TEXT, sequence REGCLASS) RETURNS TEXT
LANGUAGE sql VOLATILE AS $$
    SELECT prefix || '-' || lpad(number, greatest(4, length(number)), '0')
    FROM (SELECT nextval(sequence)::text AS number) AS next
$$;
CREATE SEQUENCE project_codes;
CREATE SEQUENCE location_codes;

-- A project is one customer.
CREATE TABLE projects (
    id         UUID PRIMARY KEY,
    code       TEXT        NOT NULL UNIQUE DEFAULT record_code('P', 'project_codes'),
    name       TEXT        NOT NULL,
    status     TEXT        NOT NULL CHECK (status IN ('active', 'on_hold', 'closed')),
    details    JSONB       NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX projects_name_unique ON projects (lower(name));

-- The projects a customer login can see.
CREATE TABLE user_projects (
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    project_id UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, project_id)
);
CREATE INDEX user_projects_project_id ON user_projects (project_id);

-- Who invoices are addressed to. A customer registered in several states has
-- one for each.
CREATE TABLE billing_profiles (
    id             UUID PRIMARY KEY,
    project_id     UUID        NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    legal_name     TEXT        NOT NULL,
    tax_number     TEXT,
    address        TEXT,
    city           TEXT,
    country_code   TEXT        NOT NULL REFERENCES countries (code),
    region_code    TEXT,
    postal_code    TEXT,
    currency       TEXT        NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    invoice_emails TEXT[]      NOT NULL DEFAULT '{}',
    details        JSONB       NOT NULL DEFAULT '{}',
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (country_code, region_code) REFERENCES regions (country_code, code),
    -- Lets a location prove that its profile belongs to the same project.
    UNIQUE (id, project_id)
);
CREATE INDEX billing_profiles_project_id ON billing_profiles (project_id);

CREATE TABLE locations (
    id                 UUID PRIMARY KEY,
    code               TEXT        NOT NULL UNIQUE DEFAULT record_code('L', 'location_codes'),
    project_id         UUID        NOT NULL,
    billing_profile_id UUID,
    name               TEXT        NOT NULL,
    type_id            UUID REFERENCES list_options (id),
    product_id         UUID REFERENCES list_options (id),
    status             TEXT        NOT NULL CHECK (status IN ('planned', 'active', 'closed')),
    address            TEXT,
    city               TEXT,
    country_code       TEXT        NOT NULL REFERENCES countries (code),
    region_code        TEXT,
    postal_code        TEXT,
    latitude           DOUBLE PRECISION CHECK (latitude BETWEEN -90 AND 90),
    longitude          DOUBLE PRECISION CHECK (longitude BETWEEN -180 AND 180),
    details            JSONB       NOT NULL DEFAULT '{}',
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- RESTRICT: a project with locations cannot be removed by accident.
    CONSTRAINT locations_project_fkey FOREIGN KEY (project_id)
        REFERENCES projects (id) ON DELETE RESTRICT,
    CONSTRAINT locations_billing_profile_fkey FOREIGN KEY (billing_profile_id, project_id)
        REFERENCES billing_profiles (id, project_id) ON DELETE RESTRICT,
    FOREIGN KEY (country_code, region_code) REFERENCES regions (country_code, code)
);
CREATE UNIQUE INDEX locations_name_unique ON locations (project_id, lower(name));
CREATE INDEX locations_billing_profile_id ON locations (billing_profile_id);

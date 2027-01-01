-- Internet providers, the links they supply, and everything that belongs to one
-- link.

CREATE SEQUENCE link_codes;

CREATE TABLE isps (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name       TEXT        NOT NULL,
    is_active  BOOLEAN     NOT NULL DEFAULT TRUE,
    details    JSONB       NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX isps_name_unique ON isps (lower(name));
INSERT INTO isps (name) VALUES
    ('Jio'), ('Airtel'), ('BSNL'), ('Tata Communications'), ('ACT Fibernet'),
    ('Asianet Broadband'), ('RailTel');

CREATE TABLE links (
    id                 UUID PRIMARY KEY,
    code               TEXT        NOT NULL UNIQUE DEFAULT record_code('K', 'link_codes'),
    location_id        UUID        NOT NULL,
    isp_id             UUID        NOT NULL,
    role_id            UUID REFERENCES list_options (id),
    connection_type_id UUID REFERENCES list_options (id),
    circuit_id         TEXT,
    download_mbps      INTEGER CHECK (download_mbps > 0),
    upload_mbps        INTEGER CHECK (upload_mbps > 0),
    stage              TEXT        NOT NULL CHECK (stage IN
        ('requested', 'feasibility', 'ordered', 'installation', 'noc_check',
         'live', 'blocked', 'not_feasible', 'terminated')),
    live_on            DATE,
    terminated_on      DATE,
    details            JSONB       NOT NULL DEFAULT '{}',
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT links_location_fkey FOREIGN KEY (location_id)
        REFERENCES locations (id) ON DELETE RESTRICT,
    CONSTRAINT links_isp_fkey FOREIGN KEY (isp_id) REFERENCES isps (id) ON DELETE RESTRICT
);
CREATE INDEX links_location_id ON links (location_id);
CREATE INDEX links_isp_id ON links (isp_id);
CREATE INDEX links_stage ON links (stage);

-- Every step from request to termination.
CREATE TABLE link_stage_events (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    link_id     UUID        NOT NULL REFERENCES links (id) ON DELETE CASCADE,
    -- Empty for the first event of a link.
    from_stage  TEXT,
    to_stage    TEXT        NOT NULL,
    note        TEXT,
    -- The day it happened, which can be earlier than the day it was entered.
    happened_on DATE        NOT NULL,
    actor_id    UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX link_stage_events_link_id ON link_stage_events (link_id, id);

CREATE TABLE link_equipment (
    id         UUID PRIMARY KEY,
    link_id    UUID        NOT NULL REFERENCES links (id) ON DELETE CASCADE,
    type_id    UUID        NOT NULL REFERENCES list_options (id),
    details    JSONB       NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX link_equipment_link_id ON link_equipment (link_id);

-- Logins that belong to a link: Wi-Fi networks, router, ISP portal, PPPoE.
CREATE TABLE link_credentials (
    id         UUID PRIMARY KEY,
    link_id    UUID        NOT NULL REFERENCES links (id) ON DELETE CASCADE,
    kind       TEXT        NOT NULL CHECK (kind IN
        ('wifi', 'router', 'isp_portal', 'connection', 'other')),
    -- Network name, or what the login is for.
    name       TEXT        NOT NULL,
    address    TEXT,
    username   TEXT,
    notes      TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX link_credentials_link_id ON link_credentials (link_id);

-- Passwords, newest last. Earlier ones are kept for devices that were reset to
-- an old backup.
CREATE TABLE link_credential_passwords (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    credential_id UUID        NOT NULL REFERENCES link_credentials (id) ON DELETE CASCADE,
    -- Encrypted with SECRETS_KEY. Empty when the password was removed.
    ciphertext    BYTEA,
    -- Names the key that was used, so that keys can be replaced one day.
    key_id        TEXT        NOT NULL,
    actor_id      UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX link_credential_passwords_latest
    ON link_credential_passwords (credential_id, id DESC);

-- People to call, for a project, a location, an ISP or one link.
CREATE TABLE contacts (
    id          UUID PRIMARY KEY,
    project_id  UUID REFERENCES projects (id) ON DELETE CASCADE,
    location_id UUID REFERENCES locations (id) ON DELETE CASCADE,
    isp_id      UUID REFERENCES isps (id) ON DELETE CASCADE,
    link_id     UUID REFERENCES links (id) ON DELETE CASCADE,
    name        TEXT        NOT NULL,
    purpose     TEXT,
    job_title   TEXT,
    phone       TEXT,
    whatsapp    TEXT,
    email       TEXT,
    available   TEXT,
    notes       TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT contacts_one_owner
        CHECK (num_nonnulls(project_id, location_id, isp_id, link_id) = 1)
);
CREATE INDEX contacts_project_id ON contacts (project_id);
CREATE INDEX contacts_location_id ON contacts (location_id);
CREATE INDEX contacts_isp_id ON contacts (isp_id);
CREATE INDEX contacts_link_id ON contacts (link_id);

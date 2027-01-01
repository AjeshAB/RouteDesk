-- People, and the roles that decide what they can do.

CREATE TABLE users (
    id                   UUID PRIMARY KEY,
    -- Stored in lower case, so one person cannot end up with two logins.
    email                TEXT        NOT NULL CHECK (email = lower(email)),
    full_name            TEXT        NOT NULL,
    password_hash        TEXT        NOT NULL,
    is_active            BOOLEAN     NOT NULL DEFAULT TRUE,
    must_change_password BOOLEAN     NOT NULL DEFAULT TRUE,
    last_login_at        TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT users_email_unique UNIQUE (email)
);

CREATE TABLE roles (
    id           UUID PRIMARY KEY,
    name         TEXT        NOT NULL,
    description  TEXT        NOT NULL DEFAULT '',
    portal       TEXT        NOT NULL CHECK (portal IN ('customer', 'operations')),
    -- True only for Admin, which always holds every permission.
    is_protected BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX roles_name_unique ON roles (lower(name));

-- Permission keys are defined in code (domain::access::catalogue), which checks
-- them before they are stored here.
CREATE TABLE role_permissions (
    role_id    UUID NOT NULL REFERENCES roles (id) ON DELETE CASCADE,
    permission TEXT NOT NULL,
    PRIMARY KEY (role_id, permission)
);

CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- RESTRICT: a role that someone still holds cannot be removed.
    role_id UUID NOT NULL REFERENCES roles (id) ON DELETE RESTRICT,
    PRIMARY KEY (user_id, role_id)
);
CREATE INDEX user_roles_role_id ON user_roles (role_id);

-- Named bundles of roles that can be applied to a user in one step.
CREATE TABLE role_sets (
    id          UUID PRIMARY KEY,
    name        TEXT        NOT NULL,
    description TEXT        NOT NULL DEFAULT '',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX role_sets_name_unique ON role_sets (lower(name));

CREATE TABLE role_set_roles (
    role_set_id UUID NOT NULL REFERENCES role_sets (id) ON DELETE CASCADE,
    role_id     UUID NOT NULL REFERENCES roles (id) ON DELETE CASCADE,
    PRIMARY KEY (role_set_id, role_id)
);
CREATE INDEX role_set_roles_role_id ON role_set_roles (role_id);

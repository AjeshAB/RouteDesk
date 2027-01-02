-- Two-step sign-in: a code from an authenticator app after the password.
--
-- The app and RouteDesk share a secret, from which both work out a new
-- six-digit code every 30 seconds (TOTP, RFC 6238). Backup codes stand in for
-- the app when the phone is lost. Each works once.

-- One row per person who has started or finished setting it up.
CREATE TABLE user_two_factor (
    user_id        UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    -- The shared secret, encrypted with SECRETS_KEY and tied to this user.
    ciphertext     BYTEA       NOT NULL,
    key_id         TEXT        NOT NULL,
    -- Empty while the person is still setting it up: it is on once a first
    -- code from the app proved that the app has the secret.
    enabled_at     TIMESTAMPTZ,
    -- The last 30-second step whose code was accepted. A code is taken only
    -- for a later step, so a code that somebody watched being typed is useless.
    last_used_step BIGINT,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- One-time codes for when the app is not at hand.
CREATE TABLE two_factor_backup_codes (
    id        UUID PRIMARY KEY,
    user_id   UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- SHA-256 of the user's id and the code. The code itself is never stored.
    code_hash BYTEA       NOT NULL UNIQUE,
    used_at   TIMESTAMPTZ
);
CREATE INDEX two_factor_backup_codes_unused ON two_factor_backup_codes (user_id)
    WHERE used_at IS NULL;

-- A password that was right, waiting for its code. The browser holds the
-- secret in a cookie of its own; the session only starts after the code.
CREATE TABLE login_challenges (
    id         UUID PRIMARY KEY,
    user_id    UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- SHA-256 of the cookie's secret.
    token_hash BYTEA       NOT NULL UNIQUE,
    ip         TEXT        NOT NULL,
    user_agent TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX login_challenges_user ON login_challenges (user_id);

-- Wrong codes, counted per person to stop guessing. Six digits are quickly
-- guessed without a limit.
CREATE TABLE failed_two_factor_codes (
    id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id      UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    attempted_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX failed_two_factor_codes_user ON failed_two_factor_codes (user_id, attempted_at);

-- Whether a device signed in with a code, for the list of devices.
ALTER TABLE sessions ADD COLUMN used_two_factor BOOLEAN NOT NULL DEFAULT FALSE;

-- People with such a role must set up two-step sign-in before they can work.
ALTER TABLE roles ADD COLUMN requires_two_factor BOOLEAN NOT NULL DEFAULT FALSE;

-- Whoever may reset passwords may also reset two-step sign-in, which is what
-- somebody with a lost phone needs.
INSERT INTO role_permissions (role_id, permission)
SELECT role_id, 'users.reset_two_factor'
FROM role_permissions
WHERE permission = 'users.reset_password'
ON CONFLICT DO NOTHING;

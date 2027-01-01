-- What an administrator changes about the optional details of records, without
-- code: fields of their own, and which of the built-in fields a form asks for.

-- Fields that an administrator added. Their values live in the `details` of a
-- record under the key `extra_<id>`, next to those of built-in fields.
CREATE TABLE custom_fields (
    id            UUID PRIMARY KEY,
    record        TEXT        NOT NULL CHECK (record IN
        ('project', 'billing_profile', 'location', 'isp', 'link', 'equipment')),
    -- The heading it stands under: one of the code's, or `extra`.
    group_key     TEXT        NOT NULL,
    label         TEXT        NOT NULL,
    field_type    TEXT        NOT NULL CHECK (field_type IN
        ('text', 'long_text', 'number', 'date', 'choice', 'yes_no')),
    unit          TEXT        NOT NULL DEFAULT '',
    options       TEXT[]      NOT NULL DEFAULT '{}',
    is_internal   BOOLEAN     NOT NULL DEFAULT FALSE,
    -- Hidden fields keep their values. Nothing is deleted.
    is_shown      BOOLEAN     NOT NULL DEFAULT TRUE,
    required_from TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX custom_fields_label_unique ON custom_fields (record, lower(label));

-- Built-in fields that differ from the default, which is shown and optional.
CREATE TABLE field_settings (
    id            UUID PRIMARY KEY,
    record        TEXT    NOT NULL,
    key           TEXT    NOT NULL,
    is_shown      BOOLEAN NOT NULL,
    required_from TEXT,
    UNIQUE (record, key)
);

INSERT INTO role_permissions (role_id, permission)
SELECT role_id, 'settings.edit_fields' FROM role_permissions
WHERE permission = 'settings.edit'
ON CONFLICT DO NOTHING;

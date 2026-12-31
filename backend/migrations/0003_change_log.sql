-- Who changed what, and when. Written in the same transaction as the change.

CREATE TABLE change_log (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- Empty when a command line tool made the change.
    actor_id    UUID REFERENCES users (id) ON DELETE SET NULL,
    entity_type TEXT        NOT NULL,
    entity_id   UUID        NOT NULL,
    action      TEXT        NOT NULL,
    -- {"field": {"from": old, "to": new}}. Never holds passwords or tokens.
    changes     JSONB       NOT NULL DEFAULT '{}',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX change_log_entity ON change_log (entity_type, entity_id, created_at DESC);

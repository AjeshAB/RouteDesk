-- Files of projects, locations, ISPs and links. The content is in file storage,
-- which is either an S3-compatible bucket or, for development, a folder.

ALTER TABLE list_options DROP CONSTRAINT list_options_list_check;
ALTER TABLE list_options ADD CONSTRAINT list_options_list_check CHECK (list IN
    ('location_type', 'product', 'link_role', 'connection_type', 'equipment_type', 'charge_type',
     'file_type'));

INSERT INTO list_options (list, label, position) VALUES
    ('file_type', 'Installation photo', 1),
    ('file_type', 'Site photo', 2),
    ('file_type', 'ISP invoice', 3),
    ('file_type', 'Purchase order', 4),
    ('file_type', 'Contract', 5),
    ('file_type', 'Completion form', 6),
    ('file_type', 'Speed test', 7),
    ('file_type', 'Floor plan', 8),
    ('file_type', 'Network diagram', 9),
    ('file_type', 'Identity or address proof', 10),
    ('file_type', 'Other', 11);

CREATE TABLE files (
    id          UUID PRIMARY KEY,
    project_id  UUID REFERENCES projects (id) ON DELETE CASCADE,
    location_id UUID REFERENCES locations (id) ON DELETE CASCADE,
    isp_id      UUID REFERENCES isps (id) ON DELETE CASCADE,
    link_id     UUID REFERENCES links (id) ON DELETE CASCADE,
    name        TEXT        NOT NULL,
    type_id     UUID REFERENCES list_options (id),
    -- Who gets to see it: the customer too, staff, or only staff who see costs.
    audience    TEXT        NOT NULL CHECK (audience IN ('customer', 'staff', 'costs')),
    note        TEXT,
    format      TEXT        NOT NULL,
    size_bytes  BIGINT      NOT NULL CHECK (size_bytes > 0),
    uploaded_by UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT files_one_owner
        CHECK (num_nonnulls(project_id, location_id, isp_id, link_id) = 1)
);
CREATE INDEX files_project_id ON files (project_id);
CREATE INDEX files_location_id ON files (location_id);
CREATE INDEX files_isp_id ON files (isp_id);
CREATE INDEX files_link_id ON files (link_id);

-- Content that has to go from the storage. The storage cannot take part in a
-- transaction, so what to remove is noted here and removed afterwards.
CREATE TABLE file_removals (
    file_id      UUID PRIMARY KEY,
    remove_after TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- A trigger, because files also disappear together with their record.
CREATE FUNCTION note_file_removal() RETURNS TRIGGER
LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO file_removals (file_id) VALUES (OLD.id) ON CONFLICT (file_id) DO NOTHING;
    RETURN NULL;
END
$$;
CREATE TRIGGER files_note_removal AFTER DELETE ON files
    FOR EACH ROW EXECUTE FUNCTION note_file_removal();

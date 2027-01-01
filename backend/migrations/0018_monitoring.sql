-- Live monitoring: where each link stands, every check, summaries of them, and
-- the times a link was up, weak or down.

-- One row per link that was ever checked or set up. A link without a row is
-- checked with the standard settings.
CREATE TABLE link_monitors (
    link_id         UUID PRIMARY KEY REFERENCES links (id) ON DELETE CASCADE,
    is_on           BOOLEAN     NOT NULL DEFAULT TRUE,
    -- Pinged instead of the link's first static IP address.
    address         INET,
    -- Empty until the first check, and while the link is not monitored.
    status          TEXT CHECK (status IN ('up', 'weak', 'down')),
    status_since    TIMESTAMPTZ,
    -- Checks in a row with the same result, which decide about the next status.
    streak_result   TEXT CHECK (streak_result IN ('good', 'bad', 'failed')),
    streak_count    INTEGER     NOT NULL DEFAULT 0,
    streak_since    TIMESTAMPTZ,
    last_checked_at TIMESTAMPTZ,
    last_replied_at TIMESTAMPTZ
);

-- Every check, with each of its pings. Kept for 30 days.
CREATE TABLE link_checks (
    link_id     UUID        NOT NULL REFERENCES links (id) ON DELETE CASCADE,
    checked_at  TIMESTAMPTZ NOT NULL,
    address     INET        NOT NULL,
    -- Milliseconds until each ping was answered, in order. NULL for a lost one.
    round_trips REAL[]      NOT NULL,
    sent        SMALLINT    NOT NULL,
    received    SMALLINT    NOT NULL,
    -- Empty if no ping was answered.
    min_ms      REAL,
    avg_ms      REAL,
    max_ms      REAL,
    -- Average difference between one answer and the next.
    jitter_ms   REAL,
    PRIMARY KEY (link_id, checked_at)
);
-- Checks arrive in order of time, so this tiny index finds the old ones.
CREATE INDEX link_checks_checked_at ON link_checks USING brin (checked_at);

-- Sums for every half hour, kept for good. Half hours, because a day in India
-- starts at 18:30 UTC, which full hours could not show.
CREATE TABLE link_check_slots (
    link_id        UUID        NOT NULL REFERENCES links (id) ON DELETE CASCADE,
    slot_start     TIMESTAMPTZ NOT NULL,
    checks         INTEGER     NOT NULL,
    failed_checks  INTEGER     NOT NULL,
    sent           INTEGER     NOT NULL,
    received       INTEGER     NOT NULL,
    latency_sum_ms DOUBLE PRECISION NOT NULL,
    min_ms         REAL,
    max_ms         REAL,
    jitter_sum_ms  DOUBLE PRECISION NOT NULL,
    jitter_checks  INTEGER     NOT NULL,
    PRIMARY KEY (link_id, slot_start)
);

-- From when to when a link was up, weak or down. Times without checks are not
-- covered, so they count neither for nor against a link.
CREATE TABLE link_status_periods (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    link_id    UUID        NOT NULL REFERENCES links (id) ON DELETE CASCADE,
    status     TEXT        NOT NULL CHECK (status IN ('up', 'weak', 'down')),
    started_at TIMESTAMPTZ NOT NULL,
    -- Empty while it lasts.
    ended_at   TIMESTAMPTZ,
    CHECK (ended_at >= started_at)
);
CREATE INDEX link_status_periods_link_id ON link_status_periods (link_id, started_at);
CREATE UNIQUE INDEX link_status_periods_open ON link_status_periods (link_id)
    WHERE ended_at IS NULL;

-- Every link with its monitoring, also those without a row in link_monitors.
-- Only live links that are switched on and have an address are checked. The
-- pattern is a rough version of domain::monitoring::first_static_address.
CREATE VIEW link_monitoring AS
SELECT links.id AS link_id,
       coalesce(link_monitors.is_on, TRUE) AS is_on,
       host(link_monitors.address) AS own_address,
       links.details ->> 'static_ipv4' AS static_ipv4,
       CASE
           WHEN links.stage <> 'live' OR link_monitors.is_on IS FALSE
               OR (link_monitors.address IS NULL AND NOT
                   coalesce(links.details ->> 'static_ipv4' ~ '\d{1,3}(\.\d{1,3}){3}', FALSE))
               THEN 'unmonitored'
           ELSE coalesce(link_monitors.status, 'waiting')
       END AS status,
       link_monitors.status_since,
       link_monitors.last_checked_at,
       link_monitors.last_replied_at
FROM links
LEFT JOIN link_monitors ON link_monitors.link_id = links.id;

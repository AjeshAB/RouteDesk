-- Parts that several monitoring queries share, so that the live view, the counts
-- and the reports always agree on which links they are about.

-- The links that fit all filters. An empty filter does not limit anything.
CREATE FUNCTION find_monitored_links(
    search TEXT, project UUID, location UUID, isp UUID, role UUID, connection_type UUID,
    -- Country and state, such as IN-KL.
    region TEXT,
    -- A customer login, which only finds links of its own projects.
    visible_to UUID
) RETURNS SETOF UUID LANGUAGE sql STABLE AS $$
    SELECT links.id
    FROM links
    JOIN link_monitoring ON link_monitoring.link_id = links.id
    JOIN locations ON locations.id = links.location_id
    JOIN projects ON projects.id = locations.project_id
    JOIN isps ON isps.id = links.isp_id
    WHERE (find_monitored_links.search IS NULL OR strpos(
               lower(concat_ws(' ', links.code, links.circuit_id, isps.name, locations.name,
                               locations.city, projects.name, own_address, static_ipv4)),
               lower(find_monitored_links.search)) > 0)
      AND (find_monitored_links.project IS NULL
           OR locations.project_id = find_monitored_links.project)
      AND (find_monitored_links.location IS NULL
           OR links.location_id = find_monitored_links.location)
      AND (find_monitored_links.isp IS NULL OR links.isp_id = find_monitored_links.isp)
      AND (find_monitored_links.role IS NULL OR links.role_id = find_monitored_links.role)
      AND (find_monitored_links.connection_type IS NULL
           OR links.connection_type_id = find_monitored_links.connection_type)
      AND (find_monitored_links.region IS NULL
           OR locations.country_code || '-' || locations.region_code
              = find_monitored_links.region)
      AND (find_monitored_links.visible_to IS NULL OR EXISTS (
           SELECT 1 FROM user_projects
           WHERE user_id = find_monitored_links.visible_to
             AND project_id = locations.project_id))
$$;

-- What the checks since a time add up to, for each of these links that has any.
CREATE FUNCTION link_figures(since TIMESTAMPTZ, link_ids UUID[]) RETURNS TABLE (
    link_id UUID, checks BIGINT, failed_checks BIGINT, sent BIGINT, received BIGINT,
    latency_sum_ms DOUBLE PRECISION, min_ms REAL, max_ms REAL,
    jitter_sum_ms DOUBLE PRECISION, jitter_checks BIGINT,
    -- Seconds.
    monitored BIGINT, down BIGINT, weak BIGINT,
    outages BIGINT, longest BIGINT
) LANGUAGE sql STABLE AS $$
    WITH sums AS (
        SELECT slot.link_id, sum(slot.checks) AS checks, sum(slot.failed_checks) AS failed_checks,
               sum(slot.sent) AS sent, sum(slot.received) AS received,
               sum(slot.latency_sum_ms) AS latency_sum_ms, min(slot.min_ms) AS min_ms,
               max(slot.max_ms) AS max_ms, sum(slot.jitter_sum_ms) AS jitter_sum_ms,
               sum(slot.jitter_checks) AS jitter_checks
        FROM link_check_slots AS slot
        WHERE slot.slot_start >= since AND slot.link_id = ANY (link_ids)
        GROUP BY slot.link_id
    ), periods AS (
        SELECT period.link_id, period.status,
               greatest(0, extract(epoch FROM coalesce(ended_at, last_checked_at)
                   - greatest(started_at, since)))::bigint AS seconds
        FROM link_status_periods AS period
        JOIN link_monitors ON link_monitors.link_id = period.link_id
        WHERE period.link_id = ANY (link_ids) AND (ended_at IS NULL OR ended_at > since)
    ), times AS (
        SELECT periods.link_id, sum(seconds)::bigint AS monitored,
               coalesce(sum(seconds) FILTER (WHERE status = 'down'), 0)::bigint AS down,
               coalesce(sum(seconds) FILTER (WHERE status = 'weak'), 0)::bigint AS weak,
               count(*) FILTER (WHERE status = 'down') AS outages,
               coalesce(max(seconds) FILTER (WHERE status = 'down'), 0) AS longest
        FROM periods GROUP BY periods.link_id
    )
    SELECT sums.*, coalesce(times.monitored, 0), coalesce(times.down, 0),
           coalesce(times.weak, 0), coalesce(times.outages, 0), coalesce(times.longest, 0)
    FROM sums LEFT JOIN times ON times.link_id = sums.link_id
$$;

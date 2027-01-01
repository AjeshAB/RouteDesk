import type {
  CustomerDashboard,
  CustomerPerformance,
  CustomerTicket,
  Insight,
  LinkPerformance,
  MonitoringStatus,
} from "@/lib/api/generated";

import { SAMPLE_NETWORK, type SampleLink } from "./sample-network";

const MINUTE = 60_000;
const MONTH_SECONDS = 30 * 24 * 60 * 60;

/** What the demo shows, in the form in which the API answers. */
export interface SampleDashboard {
  dashboard: CustomerDashboard;
  performance: CustomerPerformance;
  tickets: CustomerTicket[];
}

const siteId = (site: number) => `site-${site}`;
const linkId = (site: number, link: number) => `link-${site}-${link}`;

/** Figures of a month that fit a sample link. */
function totals(link: Pick<SampleLink, "uptime" | "ms" | "loss">) {
  const downSeconds = Math.round((MONTH_SECONDS * (100 - link.uptime)) / 100);
  return {
    uptime_percent: link.uptime,
    monitored_seconds: MONTH_SECONDS,
    down_seconds: downSeconds,
    weak_seconds: 0,
    outages: downSeconds > 0 ? 1 : 0,
    longest_outage_seconds: downSeconds,
    checks: 43_200,
    failed_checks: Math.round(downSeconds / 60),
    sent: 432_000,
    received: 432_000 - Math.round(downSeconds / 6),
    avg_ms: link.ms,
    loss_percent: link.loss,
  };
}

/** Everything the demo shows, as if it were `now`. */
export function sampleDashboard(now: Date): SampleDashboard {
  const ago = (minutes: number) =>
    new Date(now.getTime() - minutes * MINUTE).toISOString();
  const count = (status: MonitoringStatus) =>
    SAMPLE_NETWORK.flatMap((site) => site.links).filter(
      (link) => link.status === status,
    ).length;

  const sites = SAMPLE_NETWORK.map((site, index) => {
    const statuses = site.links.map((link) => link.status);
    const works = statuses.some((status) => status !== "down");
    const hasProblem = statuses.some((status) => status !== "up");
    const status: MonitoringStatus = !works
      ? "down"
      : hasProblem
        ? "weak"
        : "up";
    return {
      id: siteId(index),
      code: `L-${String(index + 1).padStart(4, "0")}`,
      name: site.name,
      project_name: "Sample Stores",
      address: site.address,
      city: site.city,
      region_name: site.state,
      country_code: "IN",
      latitude: site.at[0],
      longitude: site.at[1],
      status,
      links: site.links.map((link, place) => {
        const isDown = link.status === "down";
        return {
          id: linkId(index, place),
          code: `K-${String(index * 2 + place + 1).padStart(4, "0")}`,
          isp_name: link.isp,
          role_name: link.role,
          status: link.status,
          status_since: ago(isDown ? 24 + index * 9 : 3000),
          last_replied_at: ago(isDown ? 24 + index * 9 : 0),
          // An address range that is reserved for examples.
          address: `203.0.113.${index * 4 + place + 2}`,
          download_mbps: link.mbps,
          upload_mbps: link.mbps,
          avg_ms: isDown ? null : link.ms,
          loss_percent: link.loss,
        };
      }),
    };
  });

  const links: LinkPerformance[] = SAMPLE_NETWORK.flatMap((site, index) =>
    site.links.map((link, place) => ({
      link_id: linkId(index, place),
      quality_percent: link.quality,
      ...totals(link),
    })),
  );
  const sitePerformance = SAMPLE_NETWORK.map((site, index) => {
    const mean = (of: (link: SampleLink) => number) =>
      site.links.reduce((sum, link) => sum + of(link), 0) / site.links.length;
    return {
      location_id: siteId(index),
      quality_percent: mean((link) => link.quality),
      ...totals({
        uptime: mean((link) => link.uptime),
        ms: mean((link) => link.ms),
        loss: mean((link) => link.loss),
      }),
    };
  });
  const byQuality = <Item extends { quality_percent?: number | null }>(
    items: Item[],
  ) =>
    [...items].sort(
      (a, b) => (b.quality_percent ?? 0) - (a.quality_percent ?? 0),
    );
  const rank = (ids: string[]) => ({
    best: ids.slice(0, 3),
    worst: ids.slice(-3).reverse(),
  });

  return {
    dashboard: {
      summary: {
        up: count("up"),
        weak: count("weak"),
        down: count("down"),
        waiting: 0,
        unmonitored: 0,
        last_checked_at: ago(0),
        is_stopped: false,
      },
      sites,
    },
    performance: {
      links,
      sites: sitePerformance,
      link_ranking: rank(byQuality(links).map((link) => link.link_id)),
      site_ranking: rank(
        byQuality(sitePerformance).map((site) => site.location_id),
      ),
      insights: SAMPLE_INSIGHTS,
    },
    tickets: sampleTickets(ago),
  };
}

const SAMPLE_INSIGHTS: Insight[] = [
  {
    link_id: linkId(2, 0),
    outlook: "at_risk",
    reason: "downtime",
    before: 0.4,
    now: 4.6,
    outages: 5,
    expected_down_seconds: 27_800,
  },
  {
    link_id: linkId(7, 0),
    outlook: "at_risk",
    reason: "loss",
    before: 0.3,
    now: 3.8,
    outages: 0,
  },
  {
    link_id: linkId(3, 1),
    outlook: "at_risk",
    reason: "latency",
    before: 21,
    now: 88,
    outages: 0,
  },
  {
    link_id: linkId(10, 0),
    outlook: "improving",
    reason: "downtime",
    before: 2.1,
    now: 0.2,
    outages: 1,
  },
  { link_id: linkId(0, 0), outlook: "steady", outages: 0 },
  { link_id: linkId(5, 0), outlook: "steady", outages: 0 },
];

function sampleTickets(ago: (minutes: number) => string): CustomerTicket[] {
  const ticket = (
    number: number,
    subject: string,
    place: string,
    minutes: number,
    values: Pick<
      CustomerTicket,
      | "type_name"
      | "type_icon"
      | "status_name"
      | "status_colour"
      | "status_group"
    >,
  ): CustomerTicket => ({
    id: `ticket-${number}`,
    code: `T-${String(number).padStart(4, "0")}`,
    subject,
    details: {},
    is_answered: values.status_group === "open",
    project_name: "Sample Stores",
    location_name: place,
    created_at: ago(minutes),
    updated_at: ago(minutes / 2),
    ...values,
  });
  const fault = { type_name: "Link down", type_icon: "unplug" } as const;
  const open = {
    status_name: "In progress",
    status_colour: "blue",
    status_group: "open",
  } as const;
  const closed = {
    status_name: "Closed",
    status_colour: "grey",
    status_group: "resolved",
  } as const;
  return [
    ticket(128, "Link down: Bluewave at Kochi flagship", "Kochi flagship", 30, {
      ...fault,
      ...open,
    }),
    ticket(127, "Link down: Metrolink at Pune branch", "Pune branch", 40, {
      ...fault,
      ...open,
    }),
    ticket(119, "Second link for Jaipur", "Jaipur store", 4000, {
      type_name: "New connection",
      type_icon: "cable",
      status_name: "Waiting for the ISP",
      status_colour: "amber",
      status_group: "paused",
    }),
    ticket(
      112,
      "Link down: Coastline at Lucknow store",
      "Lucknow store",
      15_000,
      {
        ...fault,
        ...closed,
      },
    ),
  ];
}

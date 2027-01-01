import { StatTile } from "@/components/ui/stat-tile";
import type { CustomerDashboard } from "@/lib/api/generated";

/** The size of the network, and how much of it has trouble. */
export function NetworkTotals({ dashboard }: { dashboard: CustomerDashboard }) {
  const { summary, sites } = dashboard;
  const links = sites.flatMap((site) => site.links);
  const affected = sites.filter((site) =>
    site.links.some((link) => link.status === "down"),
  );
  const offline = affected.filter((site) => site.status === "down");
  const unmonitored = summary.unmonitored + summary.waiting;
  return (
    <dl className="[&>div]:border-line [&>div]:bg-panel [&>div]:rounded-panel grid grid-cols-2 gap-3 xl:grid-cols-5 [&>div]:border">
      <StatTile label="Locations" value={sites.length} />
      <StatTile
        label="Links"
        value={links.length}
        note={
          unmonitored > 0 ? `${unmonitored} not monitored` : "All monitored"
        }
      />
      <StatTile
        label="Links down"
        value={summary.down}
        note={summary.down > 0 ? "No answer" : "None"}
      />
      <StatTile
        label="Weak links"
        value={summary.weak}
        note={summary.weak > 0 ? "Slow or losing packets" : "None"}
      />
      <StatTile
        label="Affected locations"
        value={affected.length}
        note={`${offline.length} offline, ${affected.length - offline.length} on backup`}
      />
    </dl>
  );
}

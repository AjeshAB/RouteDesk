import { Panel } from "@/components/ui/panel";
import type { DashboardSite, Insight } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { InsightRow } from "./insight-row";

/** How many of each kind are named. */
const MOST = 4;

interface InsightsPanelProps {
  sites: DashboardSite[];
  insights: Insight[];
}

/** What to expect from the links, by how they changed lately. */
export function InsightsPanel({ sites, insights }: InsightsPanelProps) {
  const places = new Map(
    sites.flatMap((site) =>
      site.links.map((link) => [link.id, { site, link }] as const),
    ),
  );
  const known = insights.filter((insight) => places.has(insight.link_id));
  const atRisk = known.filter((insight) => insight.outlook === "at_risk");
  const healthy = known.filter((insight) => insight.outlook !== "at_risk");

  const list = (title: string, items: Insight[], emptyMessage: string) => (
    <div className="min-w-0">
      <h3 className="text-ink-muted mb-1 text-sm font-medium">{title}</h3>
      {items.length === 0 && <p className="py-2">{emptyMessage}</p>}
      <ul>
        {items.slice(0, MOST).map((insight) => (
          <InsightRow
            key={insight.link_id}
            insight={insight}
            {...places.get(insight.link_id)!}
          />
        ))}
      </ul>
      {items.length > MOST && (
        <p className="text-ink-muted pt-2 text-sm">
          And {plural(items.length - MOST, "more link")}.
        </p>
      )}
    </div>
  );
  return (
    <Panel
      title="What to expect"
      description="A forecast from how each link did in the last 7 days, compared with the 3 weeks before."
    >
      {known.length === 0 ? (
        <p className="text-ink-muted py-4">
          Nothing stands out. A forecast needs about 10 days of monitoring.
        </p>
      ) : (
        <div className="grid gap-x-8 gap-y-5 lg:grid-cols-2">
          {list("May need attention", atRisk, "No link is getting worse.")}
          {list("Looking healthy", healthy, "None yet.")}
        </div>
      )}
    </Panel>
  );
}

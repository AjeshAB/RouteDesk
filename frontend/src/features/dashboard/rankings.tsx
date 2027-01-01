import { Panel } from "@/components/ui/panel";
import type {
  CustomerPerformance,
  DashboardSite,
  Ranking,
} from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { linkName } from "./link-name";
import { RankingList, type RankedItem } from "./ranking-list";
import { RecordLink } from "./record-link";

interface RankingsProps {
  sites: DashboardSite[];
  performance: CustomerPerformance;
}

const DESCRIPTION = "Last 30 days, by the share of time neither down nor weak.";

/** The best and worst links and locations of the last month. */
export function Rankings({ sites, performance }: RankingsProps) {
  const links = new Map<string, RankedItem>();
  const places = new Map<string, RankedItem>();
  for (const site of sites) {
    const figures = performance.sites.find(
      (item) => item.location_id === site.id,
    );
    places.set(site.id, {
      id: site.id,
      name: <RecordLink path={`/locations/${site.id}`}>{site.name}</RecordLink>,
      note: [site.city, plural(site.links.length, "link")]
        .filter(Boolean)
        .join(", "),
      quality: figures?.quality_percent,
      uptime: figures?.uptime_percent,
    });
    for (const link of site.links) {
      const figures = performance.links.find(
        (item) => item.link_id === link.id,
      );
      links.set(link.id, {
        id: link.id,
        name: (
          <RecordLink path={`/links/${link.id}/monitoring`}>
            {linkName(link)}
          </RecordLink>
        ),
        note: site.name,
        quality: figures?.quality_percent,
        uptime: figures?.uptime_percent,
      });
    }
  }
  return (
    <div className="grid gap-4 xl:grid-cols-2">
      <RankingPanel
        title="Links"
        ranking={performance.link_ranking}
        items={links}
      />
      <RankingPanel
        title="Locations"
        ranking={performance.site_ranking}
        items={places}
      />
    </div>
  );
}

function RankingPanel({
  title,
  ranking,
  items,
}: {
  title: string;
  ranking: Ranking;
  items: Map<string, RankedItem>;
}) {
  // The figures are older than the sites, which may have changed since.
  const pick = (ids: string[]) => ids.flatMap((id) => items.get(id) ?? []);
  const isEmpty = ranking.best.length === 0;
  return (
    <Panel
      title={`Best and worst ${title.toLowerCase()}`}
      description={DESCRIPTION}
    >
      {isEmpty ? (
        <p className="text-ink-muted py-4">
          Shown once a link was monitored for a day.
        </p>
      ) : (
        <div className="grid gap-x-8 gap-y-5 sm:grid-cols-2">
          <RankingList
            title="Best"
            items={pick(ranking.best)}
            emptyMessage="None"
          />
          <RankingList
            title="Worst"
            items={pick(ranking.worst)}
            emptyMessage="No others had any trouble."
          />
        </div>
      )}
    </Panel>
  );
}

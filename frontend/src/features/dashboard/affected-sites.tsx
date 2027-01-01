import { Badge } from "@/components/ui/badge";
import { DataTable } from "@/components/ui/data-table";
import { Panel } from "@/components/ui/panel";
import type { DashboardSite } from "@/lib/api/generated";
import { formatDateTime } from "@/lib/format/date-time";

import { formatSpeed } from "./format-speed";
import { linkName } from "./link-name";
import { RecordLink } from "./record-link";
import { siteState } from "./site-state";

/** Every link that is down, those of sites without any connection first. */
export function AffectedSites({ sites }: { sites: DashboardSite[] }) {
  const rows = [...sites]
    .sort((a, b) => Number(b.status === "down") - Number(a.status === "down"))
    .flatMap((site) =>
      site.links
        .filter((link) => link.status === "down")
        .map((link) => ({ site, link })),
    );
  return (
    <Panel
      title="Affected locations"
      description="Where a link does not answer right now."
    >
      <DataTable
        caption="Links that are down"
        rows={rows}
        rowKey={({ link }) => link.id}
        emptyMessage="Every monitored link answers."
        columns={[
          {
            header: "Location",
            render: ({ site }) => (
              <>
                <RecordLink path={`/locations/${site.id}`}>
                  {site.name}
                </RecordLink>
                <span className="text-ink-muted block text-sm">
                  {site.city ?? site.project_name}
                </span>
              </>
            ),
          },
          {
            header: "Status",
            render: ({ site }) => {
              const state = siteState(site);
              return <Badge tone={state.tone}>{state.label}</Badge>;
            },
          },
          {
            header: "Link that is down",
            render: ({ link }) => (
              <RecordLink path={`/links/${link.id}/monitoring`}>
                {linkName(link)}
              </RecordLink>
            ),
          },
          {
            header: "Last answer",
            render: ({ link }) => formatDateTime(link.last_replied_at),
          },
          { header: "Bandwidth", render: ({ link }) => formatSpeed(link) },
          { header: "Static IP", render: ({ link }) => link.address ?? "–" },
        ]}
      />
    </Panel>
  );
}

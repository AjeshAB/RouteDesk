import { Badge } from "@/components/ui/badge";
import type { DashboardSite } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

import { siteState } from "./site-state";

/** More would only make the page slow. The search finds the others. */
const MOST = 100;

interface SiteListProps {
  sites: DashboardSite[];
  onSelect: (id: string) => void;
}

/** Sites to choose from. */
export function SiteList({ sites, onSelect }: SiteListProps) {
  if (sites.length === 0) {
    return <p className="text-ink-muted py-4">No locations match.</p>;
  }
  return (
    <>
      <ul className="-mx-2 flex max-h-72 flex-col overflow-y-auto xl:max-h-[26rem]">
        {sites.slice(0, MOST).map((site) => {
          const state = siteState(site);
          return (
            <li key={site.id}>
              <button
                type="button"
                onClick={() => onSelect(site.id)}
                className="hover:bg-well rounded-control flex w-full items-center justify-between gap-3 px-2 py-2 text-left"
              >
                <span className="min-w-0">
                  <span className="block truncate font-medium">
                    {site.name}
                  </span>
                  <span className="text-ink-muted block truncate text-sm">
                    {site.city ?? site.project_name}
                  </span>
                </span>
                <Badge tone={state.tone}>{state.label}</Badge>
              </button>
            </li>
          );
        })}
      </ul>
      {sites.length > MOST && (
        <p className="text-ink-muted text-sm">
          And {plural(sites.length - MOST, "more location")}. Search to find
          them.
        </p>
      )}
    </>
  );
}

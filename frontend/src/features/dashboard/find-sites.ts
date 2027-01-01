import { STATUS_ORDER } from "@/features/monitoring/statuses";
import type { DashboardSite } from "@/lib/api/generated";

/**
 * Sites that have every word somewhere in their name, city, address or state,
 * those with problems first.
 */
export function findSites(
  sites: DashboardSite[],
  search: string,
): DashboardSite[] {
  const words = search.toLowerCase().split(/\s+/).filter(Boolean);
  return sites
    .filter((site) => {
      const text = [
        site.name,
        site.code,
        site.city,
        site.address,
        site.region_name,
        site.project_name,
      ]
        .join(" ")
        .toLowerCase();
      return words.every((word) => text.includes(word));
    })
    .sort(
      (a, b) => STATUS_ORDER.indexOf(a.status) - STATUS_ORDER.indexOf(b.status),
    );
}

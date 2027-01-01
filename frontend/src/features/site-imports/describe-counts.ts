import type { ImportCounts } from "@/lib/api/generated";
import { plural } from "@/lib/format/plural";

/** Says what an import adds: "2 locations and 1 link". */
export function describeCounts({ locations, links }: ImportCounts): string {
  const parts = [];
  if (locations > 0) parts.push(plural(locations, "location"));
  if (links > 0) parts.push(plural(links, "link"));
  return parts.join(" and ") || "nothing";
}

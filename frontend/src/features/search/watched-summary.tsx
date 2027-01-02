import { StatusBadge } from "@/features/monitoring/status-badge";
import type { WallLink } from "@/lib/api/generated";

import { Highlight } from "./highlight";

/** A link that is down or weak, and whether its location still works. */
export function WatchedSummary({
  link: { link, location_works },
  search,
}: {
  link: WallLink;
  search: string;
}) {
  const title = [link.isp_name, link.role_name].filter(Boolean).join(", ");
  return (
    <>
      <span className="min-w-0 flex-1">
        <span className="block font-medium break-words">
          <Highlight text={title} search={search} />
          <span className="ml-2 text-sm font-normal">
            <Highlight text={link.code} search={search} />
          </span>
        </span>
        <span className="block text-sm break-words">
          <Highlight
            text={`${link.project_name}, ${link.location_name}`}
            search={search}
          />
        </span>
        {link.status === "down" && (
          <span className="block text-sm">
            {location_works
              ? "The location runs on another link."
              : "The location is cut off."}
          </span>
        )}
      </span>
      <StatusBadge status={link.status} />
    </>
  );
}

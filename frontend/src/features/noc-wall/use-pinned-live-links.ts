import { useQueries } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listMonitoredLinks,
  type MonitoredLink,
  type PageMonitoredLink,
} from "@/lib/api/generated";

import type { PinnedLink } from "./pinned-links";
import { WALL_REFRESH_EVERY } from "./use-noc-wall";

/**
 * The live status of each pinned link, also while it works, which the wall
 * leaves out. Each is found by its code among the live links, as often as the
 * wall refreshes. A link that was deleted or can no longer be seen is left out.
 */
export function usePinnedLiveLinks(pins: PinnedLink[]): {
  links: MonitoredLink[];
  isLoading: boolean;
} {
  return useQueries({
    queries: pins.map((pin) => {
      const query = { search: pin.code, page_size: 10 };
      return {
        queryKey: ["monitoring", "links", query],
        queryFn: () => unwrap(listMonitoredLinks({ query })),
        refetchInterval: WALL_REFRESH_EVERY,
        select: (page: PageMonitoredLink): MonitoredLink | undefined =>
          page.items.find((link) => link.link_id === pin.id),
      };
    }),
    combine: (results) => ({
      links: results
        .map((result) => result.data)
        .filter((link): link is MonitoredLink => link !== undefined),
      isLoading: results.some((result) => result.isPending),
    }),
  });
}

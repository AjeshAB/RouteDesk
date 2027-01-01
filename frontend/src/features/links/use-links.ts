import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listLinks, type ListLinksData } from "@/lib/api/generated";

/** Search text, filters and page of the link list. */
export type LinkQuery = NonNullable<ListLinksData["query"]>;

/** One page of links. */
export function useLinks(query: LinkQuery, isEnabled = true) {
  return useQuery({
    queryKey: ["links", "list", query],
    queryFn: () => unwrap(listLinks({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
    enabled: isEnabled,
  });
}

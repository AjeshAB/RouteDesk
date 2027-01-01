import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listMonitoredLinks,
  type ListMonitoredLinksData,
} from "@/lib/api/generated";

import { REFRESH_EVERY } from "./refresh";

/** Search text, filters and page of the live view. */
export type MonitoredLinkQuery = NonNullable<ListMonitoredLinksData["query"]>;

/** One page of links with their live status. */
export function useMonitoredLinks(query: MonitoredLinkQuery) {
  return useQuery({
    queryKey: ["monitoring", "links", query],
    queryFn: () => unwrap(listMonitoredLinks({ query })),
    placeholderData: keepPreviousData,
    refetchInterval: REFRESH_EVERY,
  });
}

import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listLinkGroups, type ListLinkGroupsData } from "@/lib/api/generated";

import { REFRESH_EVERY } from "./refresh";

/** Filters, time, order and page of a list of groups. */
export type LinkGroupQuery = ListLinkGroupsData["query"];

/** One page of projects, locations or ISPs with their live status and figures. */
export function useLinkGroups(query: LinkGroupQuery) {
  return useQuery({
    queryKey: ["monitoring", "groups", query],
    queryFn: () => unwrap(listLinkGroups({ query })),
    placeholderData: keepPreviousData,
    refetchInterval: REFRESH_EVERY,
  });
}

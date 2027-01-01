import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  getMonitorSummary,
  type GetMonitorSummaryData,
} from "@/lib/api/generated";

import { REFRESH_EVERY } from "./refresh";

/** How many links there are of each status, among those that fit the filters. */
export function useMonitorSummary(filter: GetMonitorSummaryData["query"] = {}) {
  return useQuery({
    queryKey: ["monitoring", "summary", filter],
    queryFn: () => unwrap(getMonitorSummary({ query: filter })),
    placeholderData: keepPreviousData,
    refetchInterval: REFRESH_EVERY,
  });
}

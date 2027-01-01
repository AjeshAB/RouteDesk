import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getMonitorSummary } from "@/lib/api/generated";

import { REFRESH_EVERY } from "./refresh";

/** How many links there are of each status. */
export function useMonitorSummary() {
  return useQuery({
    queryKey: ["monitoring", "summary"],
    queryFn: () => unwrap(getMonitorSummary()),
    refetchInterval: REFRESH_EVERY,
  });
}

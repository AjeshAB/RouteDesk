import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listAlerts, type ListAlertsData } from "@/lib/api/generated";

/** Filter and page of the list of alerts. */
export type AlertQuery = NonNullable<ListAlertsData["query"]>;

/** The alerts that you were told about. Looks for new ones every minute. */
export function useAlerts(query: AlertQuery) {
  return useQuery({
    queryKey: ["alerts", query],
    queryFn: () => unwrap(listAlerts({ query })),
    placeholderData: keepPreviousData,
    refetchInterval: 60_000,
  });
}

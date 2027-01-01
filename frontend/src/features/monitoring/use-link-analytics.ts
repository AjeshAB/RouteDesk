import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getLinkAnalytics, type AnalyticsRange } from "@/lib/api/generated";

/** Figures about the past of a link. Looks for new ones every minute. */
export function useLinkAnalytics(linkId: string, range: AnalyticsRange) {
  return useQuery({
    queryKey: ["monitoring", "analytics", linkId, range],
    queryFn: () =>
      unwrap(getLinkAnalytics({ path: { id: linkId }, query: { range } })),
    placeholderData: keepPreviousData,
    refetchInterval: 60_000,
  });
}

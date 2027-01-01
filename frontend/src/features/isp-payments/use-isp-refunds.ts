import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listIspRefunds, type ListIspRefundsData } from "@/lib/api/generated";

/** One page of refunds from ISPs, newest first. */
export function useIspRefunds(query: NonNullable<ListIspRefundsData["query"]>) {
  return useQuery({
    queryKey: ["isp-refunds", query],
    queryFn: () => unwrap(listIspRefunds({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
  });
}

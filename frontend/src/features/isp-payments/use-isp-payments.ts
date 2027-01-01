import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listIspPayments, type ListIspPaymentsData } from "@/lib/api/generated";

/** One page of payments to ISPs, newest first. */
export function useIspPayments(
  query: NonNullable<ListIspPaymentsData["query"]>,
) {
  return useQuery({
    queryKey: ["isp-payments", "list", query],
    queryFn: () => unwrap(listIspPayments({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
  });
}

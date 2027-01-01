import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listReportEntries,
  type ListReportEntriesData,
} from "@/lib/api/generated";

/** One page of what is behind the sums, newest first. */
export function useReportEntries(
  query: NonNullable<ListReportEntriesData["query"]>,
) {
  return useQuery({
    queryKey: ["reports", "entries", query],
    queryFn: () => unwrap(listReportEntries({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
  });
}

import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listUptimeReport,
  type ListUptimeReportData,
} from "@/lib/api/generated";

/** One page of links with their figures, the worst first. */
export function useUptimeReport(query: ListUptimeReportData["query"]) {
  return useQuery({
    queryKey: ["monitoring", "report", query],
    queryFn: () => unwrap(listUptimeReport({ query })),
    placeholderData: keepPreviousData,
  });
}

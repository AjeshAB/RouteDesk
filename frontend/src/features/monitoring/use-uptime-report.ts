import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listUptimeReport,
  type ListUptimeReportData,
} from "@/lib/api/generated";

/** Filters, time, order and page of the report. */
export type UptimeReportQuery = ListUptimeReportData["query"];

/** One page of links with their figures, the worst first. */
export function useUptimeReport(query: UptimeReportQuery) {
  return useQuery({
    queryKey: ["monitoring", "report", query],
    queryFn: () => unwrap(listUptimeReport({ query })),
    placeholderData: keepPreviousData,
  });
}

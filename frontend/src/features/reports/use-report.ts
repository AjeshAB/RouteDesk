import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getReport, type GetReportData } from "@/lib/api/generated";

/** What a report is about, and what it is added up by. */
export type ReportQuery = NonNullable<GetReportData["query"]>;

/** The sums of a report. */
export function useReport(query: ReportQuery) {
  return useQuery({
    queryKey: ["reports", "sums", query],
    queryFn: () => unwrap(getReport({ query })),
    placeholderData: keepPreviousData,
  });
}

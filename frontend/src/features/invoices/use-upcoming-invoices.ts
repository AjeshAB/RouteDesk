import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { previewInvoices } from "@/lib/api/generated";

/** The invoices of a project that are coming in the next days. */
export function useUpcomingInvoices(projectId: string, days: number) {
  return useQuery({
    queryKey: ["invoices", "upcoming", projectId, days],
    queryFn: () =>
      unwrap(previewInvoices({ path: { id: projectId }, query: { days } })),
  });
}

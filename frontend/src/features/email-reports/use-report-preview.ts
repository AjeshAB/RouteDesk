import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { previewEmailReport, type EmailReportInput } from "@/lib/api/generated";

/** The email as it would be now. */
export function useReportPreview(report: EmailReportInput) {
  return useQuery({
    queryKey: ["email-report-preview", report],
    queryFn: () => unwrap(previewEmailReport({ body: report })),
    // It is written anew each time the window opens.
    gcTime: 0,
  });
}

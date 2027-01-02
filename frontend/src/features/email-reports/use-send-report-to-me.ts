import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { sendReportToMe, type EmailReportInput } from "@/lib/api/generated";

/** Emails a report to the person who asks for it, and to nobody else. */
export function useSendReportToMe() {
  return useMutation({
    mutationFn: (report: EmailReportInput) =>
      unwrap(sendReportToMe({ body: report })),
    meta: { sound: "save" },
  });
}

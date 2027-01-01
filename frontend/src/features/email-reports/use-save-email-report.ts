import { unwrap } from "@/lib/api/client";
import {
  createEmailReport,
  updateEmailReport,
  type EmailReportInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a report, or changes the one with this id. */
export function useSaveEmailReport(id?: string) {
  return useChange((body: EmailReportInput) =>
    unwrap(
      id
        ? updateEmailReport({ path: { id }, body })
        : createEmailReport({ body }),
    ),
  );
}

import { unwrap } from "@/lib/api/client";
import { deleteEmailReport } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a report. */
export function useDeleteEmailReport(id: string) {
  return useChange(() => unwrap(deleteEmailReport({ path: { id } })), "delete");
}

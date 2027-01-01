import { unwrap } from "@/lib/api/client";
import { issueInvoice } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Gives a draft its number. */
export function useIssueInvoice(id: string) {
  return useChange(() => unwrap(issueInvoice({ path: { id } })));
}

import { unwrap } from "@/lib/api/client";
import { createDueInvoices } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Makes the invoices of a project that are due today. */
export function useCreateDueInvoices(projectId: string) {
  return useChange(() =>
    unwrap(createDueInvoices({ path: { id: projectId } })),
  );
}

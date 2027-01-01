import { unwrap } from "@/lib/api/client";
import { creditInvoice, type CreditInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Takes back an invoice or a part of it. */
export function useCreditInvoice(id: string) {
  return useChange((body: CreditInput) =>
    unwrap(creditInvoice({ path: { id }, body })),
  );
}

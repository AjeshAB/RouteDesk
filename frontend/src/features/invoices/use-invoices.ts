import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listInvoices, type ListInvoicesData } from "@/lib/api/generated";

/** Search text, filters and page of the invoice list. */
export type InvoiceQuery = NonNullable<ListInvoicesData["query"]>;

/** One page of invoices and credit notes. */
export function useInvoices(query: InvoiceQuery) {
  return useQuery({
    queryKey: ["invoices", "list", query],
    queryFn: () => unwrap(listInvoices({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
  });
}

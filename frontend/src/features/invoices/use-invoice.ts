import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getInvoice } from "@/lib/api/generated";

/** One invoice with its lines and payments. */
export function useInvoice(id: string) {
  return useQuery({
    queryKey: ["invoices", id],
    queryFn: () => unwrap(getInvoice({ path: { id } })),
  });
}

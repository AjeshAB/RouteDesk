import { unwrap } from "@/lib/api/client";
import { orderTicketRules } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Puts the rules in a new order. */
export function useOrderTicketRules() {
  return useChange((ids: string[]) =>
    unwrap(orderTicketRules({ body: { ids } })),
  );
}

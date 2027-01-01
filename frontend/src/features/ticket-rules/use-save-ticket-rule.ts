import { unwrap } from "@/lib/api/client";
import {
  createTicketRule,
  updateTicketRule,
  type TicketRuleInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a rule, or changes the one with this id. */
export function useSaveTicketRule(id?: string) {
  return useChange((body: TicketRuleInput) =>
    unwrap(
      id
        ? updateTicketRule({ path: { id }, body })
        : createTicketRule({ body }),
    ),
  );
}

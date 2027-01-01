import { unwrap } from "@/lib/api/client";
import {
  createTicketView,
  type TicketViewInput,
  updateTicketView,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Saves a new view, or changes the one with this id. */
export function useSaveTicketView(id?: string) {
  return useChange((body: TicketViewInput) =>
    unwrap(
      id
        ? updateTicketView({ path: { id }, body })
        : createTicketView({ body }),
    ),
  );
}

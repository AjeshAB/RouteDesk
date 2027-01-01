import { unwrap } from "@/lib/api/client";
import {
  createCustomerTicket,
  type CustomerTicketInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Raises a ticket as a customer. */
export function useCreateCustomerTicket() {
  return useChange((body: CustomerTicketInput) =>
    unwrap(createCustomerTicket({ body })),
  );
}

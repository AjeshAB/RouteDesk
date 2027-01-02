import { unwrap } from "@/lib/api/client";
import { deletePayment } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a payment that was entered by mistake. */
export function useDeletePayment(id: string) {
  return useChange(() => unwrap(deletePayment({ path: { id } })), "delete");
}

import { unwrap } from "@/lib/api/client";
import { addPayment, type PaymentInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Records a payment for an invoice. */
export function useAddPayment(invoiceId: string) {
  return useChange((body: PaymentInput) =>
    unwrap(addPayment({ path: { id: invoiceId }, body })),
  );
}

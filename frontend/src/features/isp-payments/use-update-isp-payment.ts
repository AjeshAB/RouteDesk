import { unwrap } from "@/lib/api/client";
import { updateIspPayment, type IspPaymentInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Corrects a payment. */
export function useUpdateIspPayment(id: string) {
  return useChange((body: IspPaymentInput) =>
    unwrap(updateIspPayment({ path: { id }, body })),
  );
}

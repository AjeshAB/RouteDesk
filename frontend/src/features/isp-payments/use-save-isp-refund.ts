import { unwrap } from "@/lib/api/client";
import {
  createIspRefund,
  updateIspRefund,
  type IspRefundInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

interface SavedRefund {
  /** The line of the payment that the money is asked back for. */
  lineId: string;
  refund: IspRefundInput;
}

/** Adds a refund to a payment, or changes the one with this id. */
export function useSaveIspRefund(paymentId: string, id?: string) {
  return useChange(({ lineId, refund }: SavedRefund) =>
    unwrap(
      id
        ? updateIspRefund({ path: { id }, body: refund })
        : createIspRefund({
            path: { id: paymentId },
            body: { line_id: lineId, refund },
          }),
    ),
  );
}

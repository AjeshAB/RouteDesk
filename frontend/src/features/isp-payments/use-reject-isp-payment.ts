import { unwrap } from "@/lib/api/client";
import { rejectIspPayment } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Notes that a payment does not count, so that what it was for is due again. */
export function useRejectIspPayment(id: string) {
  return useChange((reason: string) =>
    unwrap(rejectIspPayment({ path: { id }, body: { reason } })),
  );
}

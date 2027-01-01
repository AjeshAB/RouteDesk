import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getIspPayment } from "@/lib/api/generated";

/** One payment with what it was for and its refunds. */
export function useIspPayment(id: string) {
  return useQuery({
    queryKey: ["isp-payments", id],
    queryFn: () => unwrap(getIspPayment({ path: { id } })),
  });
}

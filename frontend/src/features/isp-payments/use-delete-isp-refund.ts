import { unwrap } from "@/lib/api/client";
import { deleteIspRefund } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a refund that was entered by mistake. */
export function useDeleteIspRefund(id: string) {
  return useChange(() => unwrap(deleteIspRefund({ path: { id } })), "delete");
}

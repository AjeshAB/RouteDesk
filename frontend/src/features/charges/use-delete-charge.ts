import { unwrap } from "@/lib/api/client";
import { deleteCharge } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a charge. */
export function useDeleteCharge(id: string) {
  return useChange(() => unwrap(deleteCharge({ path: { id } })), "delete");
}

import { unwrap } from "@/lib/api/client";
import { deleteSeller } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes one of our companies. */
export function useDeleteSeller(id: string) {
  return useChange(() => unwrap(deleteSeller({ path: { id } })), "delete");
}

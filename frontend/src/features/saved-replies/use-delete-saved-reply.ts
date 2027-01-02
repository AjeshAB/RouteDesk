import { unwrap } from "@/lib/api/client";
import { deleteSavedReply } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a saved reply. */
export function useDeleteSavedReply(id: string) {
  return useChange(() => unwrap(deleteSavedReply({ path: { id } })), "delete");
}

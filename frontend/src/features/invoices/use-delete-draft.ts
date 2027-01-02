import { unwrap } from "@/lib/api/client";
import { deleteDraft } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Throws a draft away. */
export function useDeleteDraft(id: string) {
  return useChange(() => unwrap(deleteDraft({ path: { id } })), "delete");
}

import { unwrap } from "@/lib/api/client";
import { deleteLink } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a link. */
export function useDeleteLink(id: string) {
  return useChange(() => unwrap(deleteLink({ path: { id } })), "delete");
}

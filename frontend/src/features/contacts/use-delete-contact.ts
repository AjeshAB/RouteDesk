import { unwrap } from "@/lib/api/client";
import { deleteContact } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a contact. */
export function useDeleteContact(id: string) {
  return useChange(() => unwrap(deleteContact({ path: { id } })), "delete");
}

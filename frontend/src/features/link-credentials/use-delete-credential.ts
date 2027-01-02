import { unwrap } from "@/lib/api/client";
import { deleteCredential } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a login and its password. */
export function useDeleteCredential(id: string) {
  return useChange(() => unwrap(deleteCredential({ path: { id } })), "delete");
}

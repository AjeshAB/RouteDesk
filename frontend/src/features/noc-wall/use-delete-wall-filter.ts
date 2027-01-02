import { unwrap } from "@/lib/api/client";
import { deleteWallFilter } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a saved filter of the wall. */
export function useDeleteWallFilter(id: string) {
  return useChange(() => unwrap(deleteWallFilter({ path: { id } })), "delete");
}

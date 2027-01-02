import { unwrap } from "@/lib/api/client";
import { deleteIsp } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes an ISP. */
export function useDeleteIsp(id: string) {
  return useChange(() => unwrap(deleteIsp({ path: { id } })), "delete");
}

import { unwrap } from "@/lib/api/client";
import { deleteFile } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a file. */
export function useDeleteFile(id: string) {
  return useChange(() => unwrap(deleteFile({ path: { id } })), "delete");
}

import { unwrap } from "@/lib/api/client";
import { deleteLocation } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a location. */
export function useDeleteLocation(id: string) {
  return useChange(() => unwrap(deleteLocation({ path: { id } })), "delete");
}

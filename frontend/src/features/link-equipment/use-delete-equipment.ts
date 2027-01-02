import { unwrap } from "@/lib/api/client";
import { deleteEquipment } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Removes a device. */
export function useDeleteEquipment(id: string) {
  return useChange(() => unwrap(deleteEquipment({ path: { id } })), "delete");
}

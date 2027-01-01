import { unwrap } from "@/lib/api/client";
import {
  createEquipment,
  updateEquipment,
  type EquipmentInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Adds a device to a link, or changes the one with this id. */
export function useSaveEquipment(linkId: string, id?: string) {
  return useChange((body: EquipmentInput) =>
    unwrap(
      id
        ? updateEquipment({ path: { id }, body })
        : createEquipment({ path: { id: linkId }, body }),
    ),
  );
}

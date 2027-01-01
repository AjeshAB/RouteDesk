import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listEquipment } from "@/lib/api/generated";

/** The devices of a link. */
export function useEquipment(linkId: string) {
  return useQuery({
    queryKey: ["equipment", linkId],
    queryFn: () => unwrap(listEquipment({ path: { id: linkId } })),
  });
}

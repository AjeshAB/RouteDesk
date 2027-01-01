import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listCharges, type ChargeOwner } from "@/lib/api/generated";

/** What a project, location or link costs the customer and us. */
export function useCharges(owner: ChargeOwner) {
  return useQuery({
    queryKey: ["charges", owner],
    queryFn: () =>
      unwrap(
        listCharges({ query: { owner_kind: owner.kind, owner_id: owner.id } }),
      ),
  });
}

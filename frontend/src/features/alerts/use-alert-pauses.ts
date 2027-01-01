import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listAlertPauses, type AlertOwner } from "@/lib/api/generated";

import { ownerQuery } from "./owner-query";

/** The running pauses of a record and of what is above it. */
export function useAlertPauses(owner: AlertOwner) {
  return useQuery({
    queryKey: ["alert-pauses", owner.kind, owner.id],
    queryFn: () => unwrap(listAlertPauses({ query: ownerQuery(owner) })),
  });
}

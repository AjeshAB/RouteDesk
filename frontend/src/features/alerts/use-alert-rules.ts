import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listAlertRules, type AlertOwner } from "@/lib/api/generated";

import { ownerQuery } from "./owner-query";

/** The rule that counts for each event, and where it was set. */
export function useAlertRules(owner: AlertOwner) {
  return useQuery({
    queryKey: ["alert-rules", owner.kind, owner.id],
    queryFn: () => unwrap(listAlertRules({ query: ownerQuery(owner) })),
  });
}

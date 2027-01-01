import { unwrap } from "@/lib/api/client";
import {
  resetAlertRule,
  type AlertEvent,
  type AlertOwner,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

import { ownerQuery } from "./owner-query";

/** Goes back to the rule further up. */
export function useResetAlertRule(owner: AlertOwner, event: AlertEvent) {
  return useChange(() =>
    unwrap(resetAlertRule({ path: { event }, query: ownerQuery(owner) })),
  );
}

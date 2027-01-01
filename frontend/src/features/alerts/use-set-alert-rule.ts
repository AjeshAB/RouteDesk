import { unwrap } from "@/lib/api/client";
import {
  setAlertRule,
  type AlertEvent,
  type AlertOwner,
  type AlertRuleInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

import { ownerQuery } from "./owner-query";

/** Gives a record its own rule for an event. */
export function useSetAlertRule(owner: AlertOwner, event: AlertEvent) {
  return useChange((rule: AlertRuleInput) =>
    unwrap(
      setAlertRule({ path: { event }, query: ownerQuery(owner), body: rule }),
    ),
  );
}

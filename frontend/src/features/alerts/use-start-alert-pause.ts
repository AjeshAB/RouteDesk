import { unwrap } from "@/lib/api/client";
import {
  startAlertPause,
  type AlertOwner,
  type AlertPauseInput,
} from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

import { ownerQuery } from "./owner-query";

/** Keeps alerts about a record quiet for a while. */
export function useStartAlertPause(owner: AlertOwner) {
  return useChange((pause: AlertPauseInput) =>
    unwrap(startAlertPause({ query: ownerQuery(owner), body: pause })),
  );
}

import { unwrap } from "@/lib/api/client";
import { endAlertPause } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Ends a pause now. */
export function useEndAlertPause(id: string) {
  return useChange(() => unwrap(endAlertPause({ path: { id } })));
}

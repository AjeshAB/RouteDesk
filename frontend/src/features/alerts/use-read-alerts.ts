import { unwrap } from "@/lib/api/client";
import { readAlerts } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Marks all of your alerts as seen. */
export function useReadAlerts() {
  return useChange(() => unwrap(readAlerts()), "status");
}

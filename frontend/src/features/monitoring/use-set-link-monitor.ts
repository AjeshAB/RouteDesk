import { unwrap } from "@/lib/api/client";
import { setLinkMonitor, type MonitorInput } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Changes how a link is monitored. */
export function useSetLinkMonitor(linkId: string) {
  return useChange((body: MonitorInput) =>
    unwrap(setLinkMonitor({ path: { id: linkId }, body })),
  );
}

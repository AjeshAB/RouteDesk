import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getLinkMonitoring } from "@/lib/api/generated";

import { REFRESH_EVERY } from "./refresh";

/** How a link is monitored, and where it stands. */
export function useLinkMonitoring(linkId: string) {
  return useQuery({
    queryKey: ["monitoring", "link", linkId],
    queryFn: () => unwrap(getLinkMonitoring({ path: { id: linkId } })),
    refetchInterval: REFRESH_EVERY,
  });
}

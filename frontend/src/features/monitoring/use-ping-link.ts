import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { pingLink } from "@/lib/api/generated";

/** Pings a link once when shown, and again with `refetch`. Keeps no result. */
export function usePingLink(linkId: string) {
  return useQuery({
    queryKey: ["monitoring", "ping", linkId],
    queryFn: () => unwrap(pingLink({ path: { id: linkId } })),
    gcTime: 0,
    refetchOnWindowFocus: false,
    refetchOnReconnect: false,
    retry: false,
  });
}

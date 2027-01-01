import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getPerformance } from "@/lib/api/generated";

/** How the customer's links did, which changes slowly and takes longer to load. */
export function usePerformance() {
  return useQuery({
    queryKey: ["dashboard", "performance"],
    queryFn: () => unwrap(getPerformance()),
    refetchInterval: 5 * 60_000,
  });
}

import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getMonitorFilters } from "@/lib/api/generated";

/**
 * What links can be filtered by: only what at least one of them has. Pass
 * `isEnabled` false where the choices come from somewhere else.
 */
export function useMonitorFilters(isEnabled = true) {
  return useQuery({
    queryKey: ["monitoring", "filters"],
    queryFn: () => unwrap(getMonitorFilters()),
    enabled: isEnabled,
  });
}

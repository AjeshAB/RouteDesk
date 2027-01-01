import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getDashboard } from "@/lib/api/generated";

/** The customer's sites and links as they are now. */
export function useDashboard() {
  return useQuery({
    queryKey: ["dashboard", "live"],
    queryFn: () => unwrap(getDashboard()),
    refetchInterval: 10_000,
  });
}

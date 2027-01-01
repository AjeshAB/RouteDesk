import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listIsps } from "@/lib/api/generated";

/** Every ISP, by name. */
export function useIsps(isEnabled = true) {
  return useQuery({
    queryKey: ["isps", "list"],
    queryFn: () => unwrap(listIsps()),
    enabled: isEnabled,
  });
}

import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listModules } from "@/lib/api/generated";

/** The modules and permissions a role can be built from. */
export function useModules() {
  return useQuery({
    queryKey: ["modules"],
    queryFn: () => unwrap(listModules()),
    // Only changes when a new version of the backend is released.
    staleTime: Infinity,
  });
}

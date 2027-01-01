import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listWallFilters } from "@/lib/api/generated";

/** The shared filters of the wall and one's own. */
export function useWallFilters() {
  return useQuery({
    queryKey: ["noc-wall", "filters"],
    queryFn: () => unwrap(listWallFilters()),
  });
}

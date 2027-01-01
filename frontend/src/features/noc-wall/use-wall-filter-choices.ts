import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getWallFilterChoices } from "@/lib/api/generated";

/** What the wall can be filtered by, from every project. */
export function useWallFilterChoices() {
  return useQuery({
    queryKey: ["noc-wall", "filter-choices"],
    queryFn: () => unwrap(getWallFilterChoices()),
  });
}

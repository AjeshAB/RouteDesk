import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listLocations, type ListLocationsData } from "@/lib/api/generated";

/** Search text, filters and page of the location list. */
export type LocationQuery = NonNullable<ListLocationsData["query"]>;

/** One page of locations. */
export function useLocations(query: LocationQuery, isEnabled = true) {
  return useQuery({
    queryKey: ["locations", "list", query],
    queryFn: () => unwrap(listLocations({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
    enabled: isEnabled,
  });
}

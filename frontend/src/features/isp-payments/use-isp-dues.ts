import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listIspDues, type ListIspDuesData } from "@/lib/api/generated";

/** One page of what ISPs have to be paid, the earliest first. */
export function useIspDues(query: NonNullable<ListIspDuesData["query"]>) {
  return useQuery({
    queryKey: ["isp-dues", query],
    queryFn: () => unwrap(listIspDues({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
  });
}

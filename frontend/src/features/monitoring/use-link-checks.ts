import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listLinkChecks } from "@/lib/api/generated";

import { REFRESH_EVERY } from "./refresh";

/** One page of the ping log of a link. */
export function useLinkChecks(
  linkId: string,
  onlyLosses: boolean,
  page: number,
) {
  return useQuery({
    queryKey: ["monitoring", "checks", linkId, onlyLosses, page],
    queryFn: () =>
      unwrap(
        listLinkChecks({
          path: { id: linkId },
          query: { only_losses: onlyLosses, page },
        }),
      ),
    placeholderData: keepPreviousData,
    // Later pages would move while somebody reads them.
    refetchInterval: page === 1 ? REFRESH_EVERY : false,
  });
}

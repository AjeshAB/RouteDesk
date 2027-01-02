import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { WALL_REFRESH_EVERY } from "@/features/noc-wall/use-noc-wall";
import { unwrap } from "@/lib/api/client";
import { getNocWall, type WallStatus } from "@/lib/api/generated";

import { MIN_SEARCH_LENGTH } from "./use-search";

/**
 * Links that are down or weak, found by the words of the search, as the NOC
 * wall shows them. Only for those who may see the wall, so pass `isWanted`
 * false for the others.
 */
export function useWatchedLinks(
  text: string,
  status: WallStatus | null,
  isWanted: boolean,
) {
  const query = {
    search: text.length >= MIN_SEARCH_LENGTH ? text : undefined,
    status: status ?? undefined,
  };
  return useQuery({
    // The same key as the wall, so both share what was loaded.
    queryKey: ["noc-wall", query],
    queryFn: () => unwrap(getNocWall({ query })),
    placeholderData: keepPreviousData,
    refetchInterval: WALL_REFRESH_EVERY,
    enabled: isWanted && status !== null,
  });
}

import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getNocWall, type GetNocWallData } from "@/lib/api/generated";

/**
 * How often the wall looks for news, in milliseconds. More often than the live
 * view, because nobody presses anything on a screen on the wall.
 */
export const WALL_REFRESH_EVERY = 15_000;

/** The links that are down or weak, with the counts above them. */
export function useNocWall(query: NonNullable<GetNocWallData["query"]>) {
  return useQuery({
    queryKey: ["noc-wall", query],
    queryFn: () => unwrap(getNocWall({ query })),
    placeholderData: keepPreviousData,
    refetchInterval: WALL_REFRESH_EVERY,
    // A wall screen is often not the window in focus.
    refetchIntervalInBackground: true,
  });
}

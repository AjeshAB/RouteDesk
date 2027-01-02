import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getNocWall, type GetNocWallData } from "@/lib/api/generated";

import { WALL_REFRESH_EVERY } from "./use-noc-wall";

/**
 * The whole wall, newest problem first. The toasts about links that went down
 * and the small wall beside the pages both read it, so they share one request.
 */
const LIVE_WALL_QUERY: NonNullable<GetNocWallData["query"]> = {
  sort: "newest",
};

/** Its place in the cache, for parts that follow each new answer. */
export const LIVE_WALL_KEY = ["noc-wall", LIVE_WALL_QUERY] as const;

/**
 * The links that are down or weak across all projects, on every page of the
 * operations portal. Only asks while the window is in view: the monitoring
 * program checks every minute anyway, and on coming back the first answer
 * brings whatever changed meanwhile.
 */
export function useLiveWall({ isEnabled }: { isEnabled: boolean }) {
  return useQuery({
    queryKey: LIVE_WALL_KEY,
    queryFn: () => unwrap(getNocWall({ query: LIVE_WALL_QUERY })),
    refetchInterval: WALL_REFRESH_EVERY,
    enabled: isEnabled,
  });
}

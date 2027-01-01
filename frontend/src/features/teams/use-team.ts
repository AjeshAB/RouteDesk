import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getTeam } from "@/lib/api/generated";

import { TEAMS_KEY } from "./use-teams";

/** One team. */
export function useTeam(id: string) {
  return useQuery({
    queryKey: [...TEAMS_KEY, id],
    queryFn: () => unwrap(getTeam({ path: { id } })),
  });
}

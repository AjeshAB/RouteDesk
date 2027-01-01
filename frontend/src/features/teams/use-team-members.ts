import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTeamMembers } from "@/lib/api/generated";

import { TEAMS_KEY } from "./use-teams";

/** The people in a team, leads first. */
export function useTeamMembers(teamId: string) {
  return useQuery({
    queryKey: [...TEAMS_KEY, teamId, "members"],
    queryFn: () => unwrap(listTeamMembers({ path: { id: teamId } })),
  });
}

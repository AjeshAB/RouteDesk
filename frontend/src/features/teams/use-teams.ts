import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listTeams } from "@/lib/api/generated";

/** Every query about teams starts with this key. */
export const TEAMS_KEY = ["teams"] as const;

/** All teams, those in use first. */
export function useTeams() {
  return useQuery({
    queryKey: [...TEAMS_KEY, "list"],
    queryFn: () => unwrap(listTeams()),
  });
}

import { useQueryClient } from "@tanstack/react-query";

import { ROLES_KEY } from "@/features/roles/use-roles";
import { USERS_KEY } from "@/features/users/use-users";

import { TEAMS_KEY } from "./use-teams";

/**
 * Reloads everything that shows who is in which team, and who has which role
 * because of it.
 */
export function useRefreshMembers() {
  const queryClient = useQueryClient();
  return () =>
    Promise.all(
      [TEAMS_KEY, USERS_KEY, ROLES_KEY, ["history", "team"]].map((queryKey) =>
        queryClient.invalidateQueries({ queryKey }),
      ),
    );
}

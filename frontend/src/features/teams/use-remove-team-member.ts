import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { removeTeamMember } from "@/lib/api/generated";

import { useRefreshMembers } from "./use-refresh-members";

/** Takes someone out of a team. */
export function useRemoveTeamMember(teamId: string) {
  const refresh = useRefreshMembers();
  return useMutation({
    mutationFn: (userId: string) =>
      unwrap(removeTeamMember({ path: { id: teamId, user_id: userId } })),
    meta: { sound: "delete" },
    onSuccess: refresh,
  });
}

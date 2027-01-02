import { useMutation } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { setTeamMember, type TeamPosition } from "@/lib/api/generated";

import { useRefreshMembers } from "./use-refresh-members";

/** Puts someone in a team, or changes what they are there. */
export function useSetTeamMember(teamId: string) {
  const refresh = useRefreshMembers();
  return useMutation({
    mutationFn: (member: { userId: string; position: TeamPosition }) =>
      unwrap(
        setTeamMember({
          path: { id: teamId, user_id: member.userId },
          body: { position: member.position },
        }),
      ),
    meta: { sound: "save" },
    onSuccess: refresh,
  });
}

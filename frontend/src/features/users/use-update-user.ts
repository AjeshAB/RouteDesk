import { useMutation } from "@tanstack/react-query";

import { useRefreshMembers } from "@/features/teams/use-refresh-members";
import { unwrap } from "@/lib/api/client";
import { updateUser, type UserRequest } from "@/lib/api/generated";

/** Changes a user's details, roles, teams or active status. */
export function useUpdateUser(id: string) {
  const refresh = useRefreshMembers();
  return useMutation({
    mutationFn: (body: UserRequest) =>
      unwrap(updateUser({ path: { id }, body })),
    meta: { sound: "save" },
    onSuccess: refresh,
  });
}

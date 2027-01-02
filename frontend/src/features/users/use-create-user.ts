import { useMutation } from "@tanstack/react-query";

import { useRefreshMembers } from "@/features/teams/use-refresh-members";
import { unwrap } from "@/lib/api/client";
import { createUser, type UserRequest } from "@/lib/api/generated";

/** Adds a user. The answer holds a temporary password that is shown once. */
export function useCreateUser() {
  const refresh = useRefreshMembers();
  return useMutation({
    mutationFn: (body: UserRequest) => unwrap(createUser({ body })),
    meta: { sound: "save" },
    onSuccess: refresh,
  });
}

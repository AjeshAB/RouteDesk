import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { updateUser, type UserRequest } from "@/lib/api/generated";

import { USERS_KEY } from "./use-users";

/** Changes a user's details, roles or active status. */
export function useUpdateUser(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: UserRequest) =>
      unwrap(updateUser({ path: { id }, body })),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: USERS_KEY }),
  });
}

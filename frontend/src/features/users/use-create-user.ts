import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { createUser, type UserRequest } from "@/lib/api/generated";

import { USERS_KEY } from "./use-users";

/** Adds a user. The answer holds a temporary password that is shown once. */
export function useCreateUser() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: UserRequest) => unwrap(createUser({ body })),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: USERS_KEY }),
  });
}

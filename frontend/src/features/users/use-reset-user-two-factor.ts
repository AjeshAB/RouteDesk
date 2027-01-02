import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { resetUserTwoFactor } from "@/lib/api/generated";

import { USERS_KEY } from "./use-users";

/** Removes a user's two-step sign-in, such as after a lost phone. */
export function useResetUserTwoFactor(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => unwrap(resetUserTwoFactor({ path: { id } })),
    meta: { sound: "delete" },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: USERS_KEY }),
  });
}

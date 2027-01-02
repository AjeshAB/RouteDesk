import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { requireTwoFactor } from "@/lib/api/generated";

import { ROLES_KEY } from "./use-roles";

/** Says whether people with a role must sign in with a code from an app. */
export function useRequireTwoFactor() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, isRequired }: { id: string; isRequired: boolean }) =>
      unwrap(
        requireTwoFactor({ path: { id }, body: { is_required: isRequired } }),
      ),
    meta: { sound: "save" },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ROLES_KEY }),
  });
}

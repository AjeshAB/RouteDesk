import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { deleteRoleSet } from "@/lib/api/generated";

import { ROLE_SETS_KEY } from "./use-role-sets";

/** Removes a role set. */
export function useDeleteRoleSet() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => unwrap(deleteRoleSet({ path: { id } })),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ROLE_SETS_KEY }),
  });
}

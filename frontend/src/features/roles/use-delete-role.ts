import { useMutation, useQueryClient } from "@tanstack/react-query";

import { ROLE_SETS_KEY } from "@/features/role-sets/use-role-sets";
import { unwrap } from "@/lib/api/client";
import { deleteRole } from "@/lib/api/generated";

import { ROLES_KEY } from "./use-roles";

/** Removes a role that nobody holds. */
export function useDeleteRole() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => unwrap(deleteRole({ path: { id } })),
    meta: { sound: "delete" },
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: ROLES_KEY }),
        // The role also disappears from the sets it was in.
        queryClient.invalidateQueries({ queryKey: ROLE_SETS_KEY }),
      ]),
  });
}

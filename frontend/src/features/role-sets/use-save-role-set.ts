import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  createRoleSet,
  updateRoleSet,
  type RoleSetRequest,
} from "@/lib/api/generated";

import { ROLE_SETS_KEY } from "./use-role-sets";

/** Creates a role set, or changes the one with the given id. */
export function useSaveRoleSet(id: string | undefined) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: RoleSetRequest) =>
      id === undefined
        ? unwrap(createRoleSet({ body }))
        : unwrap(updateRoleSet({ path: { id }, body })),
    meta: { sound: "save" },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ROLE_SETS_KEY }),
  });
}

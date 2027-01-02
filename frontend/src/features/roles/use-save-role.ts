import { useMutation, useQueryClient } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  createRole,
  updateRole,
  type CreateRoleRequest,
} from "@/lib/api/generated";

import { ROLES_KEY } from "./use-roles";

/** Creates a role, or changes the one with the given id. */
export function useSaveRole(id: string | undefined) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ portal, ...body }: CreateRoleRequest) =>
      id === undefined
        ? unwrap(createRole({ body: { ...body, portal } }))
        : unwrap(updateRole({ path: { id }, body })),
    meta: { sound: "save" },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ROLES_KEY }),
  });
}

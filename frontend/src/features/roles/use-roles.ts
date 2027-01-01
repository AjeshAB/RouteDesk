import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getRole, listRoles } from "@/lib/api/generated";

/** Every query about roles starts with this key, so one call refreshes them all. */
export const ROLES_KEY = ["roles"] as const;

/** All roles. */
export function useRoles() {
  return useQuery({
    queryKey: [...ROLES_KEY, "list"],
    queryFn: () => unwrap(listRoles()),
  });
}

/** One role. Does nothing without an id. */
export function useRole(id: string | undefined) {
  return useQuery({
    queryKey: [...ROLES_KEY, id],
    queryFn: () => unwrap(getRole({ path: { id: id ?? "" } })),
    enabled: id !== undefined,
    // A refresh in the background must not replace what someone is editing.
    refetchOnWindowFocus: false,
  });
}

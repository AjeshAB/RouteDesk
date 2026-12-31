import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listRoleSets } from "@/lib/api/generated";

/** Every query about role sets starts with this key. */
export const ROLE_SETS_KEY = ["role-sets"] as const;

/** All role sets with their roles. */
export function useRoleSets() {
  return useQuery({
    queryKey: ROLE_SETS_KEY,
    queryFn: () => unwrap(listRoleSets()),
  });
}

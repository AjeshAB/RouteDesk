import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getUser, listUsers, type ListUsersData } from "@/lib/api/generated";

/** Every query about users starts with this key. */
export const USERS_KEY = ["users"] as const;

/** Search text, filters and page of the user list. */
export type UserQuery = NonNullable<ListUsersData["query"]>;

/** One page of users. */
export function useUsers(query: UserQuery) {
  return useQuery({
    queryKey: [...USERS_KEY, "list", query],
    queryFn: () => unwrap(listUsers({ query })),
    // Keeps the old rows on screen while the next ones load.
    placeholderData: keepPreviousData,
  });
}

/** One user. */
export function useUser(id: string) {
  return useQuery({
    queryKey: [...USERS_KEY, id],
    queryFn: () => unwrap(getUser({ path: { id } })),
    // A refresh in the background must not replace what someone is editing.
    refetchOnWindowFocus: false,
  });
}

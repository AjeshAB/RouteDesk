import { unwrap } from "@/lib/api/client";
import { followTicket, unfollowTicket } from "@/lib/api/generated";
import { useChange } from "@/lib/api/use-change";

/** Starts or stops telling you what happens to a ticket. */
export function useFollowTicket(id: string) {
  return useChange((follows: boolean) =>
    unwrap(
      follows
        ? followTicket({ path: { id } })
        : unfollowTicket({ path: { id } }),
    ),
  );
}

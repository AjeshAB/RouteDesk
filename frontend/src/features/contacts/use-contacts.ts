import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listContacts, type ContactOwner } from "@/lib/api/generated";

/** The contacts of a project, location, ISP or link. */
export function useContacts(owner: ContactOwner) {
  return useQuery({
    queryKey: ["contacts", owner],
    queryFn: () =>
      unwrap(
        listContacts({ query: { owner_kind: owner.kind, owner_id: owner.id } }),
      ),
  });
}

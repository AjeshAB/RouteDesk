import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listCredentials } from "@/lib/api/generated";

/** The logins of a link. Passwords are not part of this. */
export function useCredentials(linkId: string) {
  return useQuery({
    queryKey: ["credentials", linkId],
    queryFn: () => unwrap(listCredentials({ path: { id: linkId } })),
  });
}

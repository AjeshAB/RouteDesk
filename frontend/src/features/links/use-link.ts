import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getLink } from "@/lib/api/generated";

/** One link. */
export function useLink(id: string) {
  return useQuery({
    queryKey: ["links", id],
    queryFn: () => unwrap(getLink({ path: { id } })),
  });
}

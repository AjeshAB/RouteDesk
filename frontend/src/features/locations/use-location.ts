import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getLocation } from "@/lib/api/generated";

/** One location. */
export function useLocation(id: string) {
  return useQuery({
    queryKey: ["locations", id],
    queryFn: () => unwrap(getLocation({ path: { id } })),
  });
}

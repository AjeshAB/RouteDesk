import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { getIsp } from "@/lib/api/generated";

/** One ISP. */
export function useIsp(id: string) {
  return useQuery({
    queryKey: ["isps", id],
    queryFn: () => unwrap(getIsp({ path: { id } })),
  });
}

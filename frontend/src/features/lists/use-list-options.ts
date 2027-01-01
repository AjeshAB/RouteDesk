import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import { listOptions } from "@/lib/api/generated";

/** The choices of every list, in order. */
export function useListOptions() {
  return useQuery({
    queryKey: ["list-options"],
    queryFn: () => unwrap(listOptions()),
  });
}
